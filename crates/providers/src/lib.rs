//! `snapvault-providers` — Adaptadores `MediaProvider` para X, Instagram, Facebook y TikTok.

pub mod parser;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use snapvault_core::ports::{BoxFuture, ExtractRequest};
use snapvault_core::{
    BrowserSource, EngineKind, ErrorCode, MediaItem, MediaProvider, Platform, Result,
    RouteDecision, SnapError, UrlRouter,
};
use snapvault_infra::{DpapiCookieVault, SidecarManager, ThumbnailCache};
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

pub use parser::{parse_gallerydl_json, parse_ytdlp_json};

#[derive(Clone)]
pub struct ProviderContext {
    pub sidecars: SidecarManager,
    pub cookies: DpapiCookieVault,
    pub thumbnails: ThumbnailCache,
    pub temp_dir: PathBuf,
    pub rate_limiter: Arc<DomainRateLimiter>,
}

/// Limitador de frecuencia con pausa base + pseudo-jitter determinista para prevenir bloqueos (HTTP 429).
pub struct DomainRateLimiter {
    last_hit: Mutex<HashMap<Platform, Instant>>,
    min_delay_ms: std::sync::atomic::AtomicU64,
}

impl DomainRateLimiter {
    pub fn new(default_delay_ms: u64) -> Self {
        Self {
            last_hit: Mutex::new(HashMap::new()),
            min_delay_ms: std::sync::atomic::AtomicU64::new(default_delay_ms),
        }
    }

    pub fn set_delay_ms(&self, ms: u64) {
        self.min_delay_ms
            .store(ms.min(10_000), std::sync::atomic::Ordering::Relaxed);
    }

    pub async fn acquire(&self, platform: Platform) {
        let base_ms = self.min_delay_ms.load(std::sync::atomic::Ordering::Relaxed);
        if base_ms == 0 {
            return;
        }
        let sleep_dur = {
            let mut guard = self.last_hit.lock().await;
            let now = Instant::now();
            let jitter_ms = u64::from(now.elapsed().subsec_nanos() % 180);
            let target_gap = Duration::from_millis(base_ms + jitter_ms);
            let wait = match guard.get(&platform) {
                Some(&prev) if now.duration_since(prev) < target_gap => {
                    Some(target_gap.saturating_sub(now.duration_since(prev)))
                }
                _ => None,
            };
            guard.insert(platform, now + wait.unwrap_or(Duration::ZERO));
            wait
        };
        if let Some(d) = sleep_dur {
            tokio::time::sleep(d).await;
        }
    }
}

async fn run_engine_extraction(
    ctx: &ProviderContext,
    engine: EngineKind,
    route: &RouteDecision,
    req: &ExtractRequest,
) -> Result<Vec<MediaItem>> {
    let cancel = CancellationToken::new();
    let ephemeral_cookie =
        if req.cookie_source == BrowserSource::CookiesFile && req.cookies_file_path.is_none() {
            ctx.cookies.materialize_ephemeral(&ctx.temp_dir)?
        } else {
            None
        };

    let cookie_file = req.cookies_file_path.clone().or_else(|| {
        ephemeral_cookie
            .as_ref()
            .map(|f| f.path().to_string_lossy().into_owned())
    });

    let mut args = Vec::new();
    match engine {
        EngineKind::YtDlp => {
            args.extend([
                "--dump-single-json".to_string(),
                "--no-warnings".to_string(),
                "--no-progress".to_string(),
                "--socket-timeout".to_string(),
                "20".to_string(),
            ]);
            append_cookie_args(&mut args, req.cookie_source, cookie_file.as_deref(), true);
            args.push("--".to_string());
            args.push(route.normalized_url.clone());

            let (code, stdout, stderr) = ctx
                .sidecars
                .run_verified_capture(EngineKind::YtDlp, &args, &cancel)
                .await?;
            if code != 0 && stdout.trim().is_empty() {
                return Err(classify_extractor_stderr(&stderr, route.platform));
            }
            parse_ytdlp_json(
                &stdout,
                &route.normalized_url,
                route.platform,
                route.post_kind,
            )
        }
        EngineKind::GalleryDl => {
            args.push("-j".to_string());
            append_cookie_args(&mut args, req.cookie_source, cookie_file.as_deref(), false);
            args.push("--".to_string());
            args.push(route.normalized_url.clone());

            let (code, stdout, stderr) = ctx
                .sidecars
                .run_verified_capture(EngineKind::GalleryDl, &args, &cancel)
                .await?;
            if code != 0 && stdout.trim().is_empty() {
                return Err(classify_extractor_stderr(&stderr, route.platform));
            }
            parse_gallerydl_json(
                &stdout,
                &route.normalized_url,
                route.platform,
                route.post_kind,
            )
        }
        EngineKind::Ffmpeg => Err(SnapError::new(
            ErrorCode::InternalError,
            "FFmpeg no es un motor extractor de URLs.",
            false,
        )),
    }
}

fn append_cookie_args(
    args: &mut Vec<String>,
    source: BrowserSource,
    cookie_file: Option<&str>,
    is_ytdlp: bool,
) {
    match source {
        BrowserSource::Edge => {
            args.push("--cookies-from-browser".to_string());
            args.push("edge".to_string());
        }
        BrowserSource::Chrome => {
            args.push("--cookies-from-browser".to_string());
            args.push("chrome".to_string());
        }
        BrowserSource::Firefox => {
            args.push("--cookies-from-browser".to_string());
            args.push("firefox".to_string());
        }
        BrowserSource::CookiesFile => {
            if let Some(path) = cookie_file {
                args.push(if is_ytdlp { "--cookies" } else { "-C" }.to_string());
                args.push(path.to_string());
            }
        }
        BrowserSource::None => {}
    }
}

fn classify_extractor_stderr(stderr: &str, platform: Platform) -> SnapError {
    let lower = stderr.to_ascii_lowercase();
    if lower.contains("login")
        || lower.contains("cookie")
        || lower.contains("sign in")
        || lower.contains("authentication")
        || lower.contains("nsfw")
        || lower.contains("private")
    {
        return SnapError::auth_required(platform.display_name());
    }
    if lower.contains("429") || lower.contains("rate limit") || lower.contains("too many requests")
    {
        return SnapError::rate_limited(None);
    }
    let clean_msg = stderr
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("Error desconocido del extractor")
        .chars()
        .take(220)
        .collect::<String>();

    SnapError::new(
        ErrorCode::ExtractionFailed,
        format!(
            "No se pudo extraer contenido de {}: {clean_msg}",
            platform.display_name()
        ),
        true,
    )
    .with_hint("Verifica que el enlace sea público o configura tus cookies en Ajustes.")
}

async fn extract_with_fallback(
    ctx: &ProviderContext,
    req: ExtractRequest,
) -> Result<Vec<MediaItem>> {
    let route = UrlRouter::classify(&req.url)?;
    ctx.rate_limiter.acquire(route.platform).await;

    let mut items = match run_engine_extraction(ctx, route.primary_engine, &route, &req).await {
        Ok(list) if !list.is_empty() => list,
        Ok(_) | Err(_) => {
            tracing::warn!(
                platform = route.platform.as_str(),
                primary = route.primary_engine.exe_name(),
                fallback = route.fallback_engine.exe_name(),
                "Motor primario falló o no devolvió medios; probando motor secundario"
            );
            run_engine_extraction(ctx, route.fallback_engine, &route, &req).await?
        }
    };

    // Pre-cachear miniaturas en disco de forma no bloqueante ante errores individuales
    for item in &mut items {
        if let Some(thumb_url) = &item.thumbnail_url
            && let Ok(local_path) = ctx.thumbnails.fetch_or_get(thumb_url).await
        {
            item.cached_thumbnail_path = Some(local_path.to_string_lossy().into_owned());
        }
    }

    Ok(items)
}

macro_rules! impl_platform_provider {
    ($struct_name:ident, $platform_variant:expr) => {
        pub struct $struct_name {
            ctx: ProviderContext,
        }

        impl $struct_name {
            pub fn new(ctx: ProviderContext) -> Self {
                Self { ctx }
            }
        }

        impl MediaProvider for $struct_name {
            fn platform(&self) -> Platform {
                $platform_variant
            }

            fn supports_url(&self, url: &str) -> bool {
                UrlRouter::classify(url).is_ok_and(|r| r.platform == $platform_variant)
            }

            fn extract<'a>(&'a self, req: ExtractRequest) -> BoxFuture<'a, Result<Vec<MediaItem>>> {
                Box::pin(async move { extract_with_fallback(&self.ctx, req).await })
            }
        }
    };
}

impl_platform_provider!(XProvider, Platform::X);
impl_platform_provider!(InstagramProvider, Platform::Instagram);
impl_platform_provider!(FacebookProvider, Platform::Facebook);
impl_platform_provider!(TikTokProvider, Platform::TikTok);

pub struct ProviderRegistry {
    providers: Vec<Box<dyn MediaProvider>>,
    rate_limiter: Arc<DomainRateLimiter>,
}

impl ProviderRegistry {
    pub fn new(ctx: ProviderContext) -> Self {
        let rate_limiter = ctx.rate_limiter.clone();
        let providers: Vec<Box<dyn MediaProvider>> = vec![
            Box::new(XProvider::new(ctx.clone())),
            Box::new(InstagramProvider::new(ctx.clone())),
            Box::new(FacebookProvider::new(ctx.clone())),
            Box::new(TikTokProvider::new(ctx)),
        ];
        Self {
            providers,
            rate_limiter,
        }
    }

    pub fn set_request_delay_ms(&self, delay_ms: u64) {
        self.rate_limiter.set_delay_ms(delay_ms);
    }

    pub async fn extract_url(&self, req: ExtractRequest) -> Result<Vec<MediaItem>> {
        let route = UrlRouter::classify(&req.url)?;
        for provider in &self.providers {
            if provider.platform() == route.platform {
                return provider.extract(req).await;
            }
        }
        Err(SnapError::unsupported_platform(route.platform.as_str()))
    }
}

/// Batería canónica de URLs de prueba por plataforma y tipo de publicación (Sección 3.3 / 3.10).
pub const CANONICAL_TEST_URLS: &[(&str, Platform)] = &[
    (
        "https://x.com/rustlang/status/1858001234567890",
        Platform::X,
    ),
    (
        "https://twitter.com/user/status/1858001234567890/photo/1",
        Platform::X,
    ),
    (
        "https://fxtwitter.com/user/status/1858001234567890",
        Platform::X,
    ),
    (
        "https://www.instagram.com/p/DC3xYzAbCdE/",
        Platform::Instagram,
    ),
    (
        "https://www.instagram.com/reel/DC3xYzAbCdE/",
        Platform::Instagram,
    ),
    (
        "https://www.instagram.com/stories/creator/3501234567890/",
        Platform::Instagram,
    ),
    (
        "https://www.instagram.com/stories/highlights/1799887766/",
        Platform::Instagram,
    ),
    ("https://fb.watch/vQp9LmN2xZ/", Platform::Facebook),
    (
        "https://www.facebook.com/reel/112233445566",
        Platform::Facebook,
    ),
    (
        "https://www.facebook.com/share/p/AbCdEf123/",
        Platform::Facebook,
    ),
    (
        "https://www.tiktok.com/@creator/video/7438001122334455",
        Platform::TikTok,
    ),
    (
        "https://www.tiktok.com/@creator/photo/7438001122334455",
        Platform::TikTok,
    ),
    ("https://vm.tiktok.com/ZMh987654/", Platform::TikTok),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_url_battery_routes_every_platform_without_error() {
        for (url, expected_platform) in CANONICAL_TEST_URLS {
            let route = UrlRouter::classify(url).unwrap_or_else(|e| panic!("Fallo en {url}: {e}"));
            assert_eq!(route.platform, *expected_platform);
        }
    }
}
