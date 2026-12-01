use regex::Regex;
use std::sync::LazyLock;

use crate::error::Result;
use crate::model::{EngineKind, Platform, PostKind};
use crate::sanitize::validate_public_https_url;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteDecision {
    pub normalized_url: String,
    pub platform: Platform,
    pub post_kind: PostKind,
    pub primary_engine: EngineKind,
    pub fallback_engine: EngineKind,
    pub likely_requires_auth: bool,
}

#[allow(clippy::unwrap_used)]
static RE_URL_FINDER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"https?://[^\s<>"'`]+"#).unwrap_or_else(|_| unreachable!()));

#[allow(clippy::unwrap_used)]
static RE_X_STATUS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^/(?:i/web/status|[^/]+/status)/(\d+)(?:/(photo|video)/\d+)?")
        .unwrap_or_else(|_| unreachable!())
});

#[allow(clippy::unwrap_used)]
static RE_IG_PATH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^/(?:[^/]+/)?(p|reel|reels|tv|stories)/([^/?#]+)")
        .unwrap_or_else(|_| unreachable!())
});

#[allow(clippy::unwrap_used)]
static RE_TT_PATH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^/@[^/]+/(video|photo)/(\d+)").unwrap_or_else(|_| unreachable!())
});

pub struct UrlRouter;

impl UrlRouter {
    /// Extrae todas las URLs compatibles desde un bloque pegado (una o múltiples líneas / texto libre).
    pub fn extract_supported_urls(text: &str) -> Vec<RouteDecision> {
        let mut results = Vec::new();
        for mat in RE_URL_FINDER.find_iter(text) {
            let candidate = mat.as_str().trim_end_matches([',', '.', ';', ')', ']']);
            if let Ok(route) = Self::classify(candidate)
                && !results
                    .iter()
                    .any(|r: &RouteDecision| r.normalized_url == route.normalized_url)
            {
                results.push(route);
            }
        }
        results
    }

    /// Clasifica una URL individual, normaliza proxies comunes (`fxtwitter`, `vxtwitter`, `fixupx`)
    /// y selecciona el motor primario y el motor de respaldo.
    pub fn classify(raw_url: &str) -> Result<RouteDecision> {
        let mut parsed = validate_public_https_url(raw_url, false)?;
        parsed.set_fragment(None);

        let host_lower = parsed.host_str().unwrap_or_default().to_ascii_lowercase();
        let host = host_lower.strip_prefix("www.").unwrap_or(&host_lower);
        let host = host.strip_prefix("mobile.").unwrap_or(host);
        let host = host.strip_prefix("m.").unwrap_or(host);

        let path = parsed.path().to_string();

        // 1. X / Twitter (incluye dominios de vista previa habituales que el usuario pega)
        if matches!(
            host,
            "x.com" | "twitter.com" | "fxtwitter.com" | "vxtwitter.com" | "fixupx.com"
        ) {
            let _ = parsed.set_host(Some("x.com"));
            let post_kind = if let Some(caps) = RE_X_STATUS.captures(&path) {
                match caps
                    .get(2)
                    .map(|m| m.as_str().to_ascii_lowercase())
                    .as_deref()
                {
                    Some("photo") => PostKind::Carousel,
                    Some("video") => PostKind::Single,
                    _ => PostKind::Single,
                }
            } else if path.contains("/i/bookmarks") || path.contains("/status/") {
                PostKind::Thread
            } else {
                PostKind::Single
            };

            let (primary_engine, fallback_engine) = match post_kind {
                PostKind::Carousel | PostKind::Thread => (EngineKind::GalleryDl, EngineKind::YtDlp),
                _ => (EngineKind::YtDlp, EngineKind::GalleryDl),
            };

            return Ok(RouteDecision {
                normalized_url: parsed.to_string(),
                platform: Platform::X,
                post_kind,
                primary_engine,
                fallback_engine,
                likely_requires_auth: false,
            });
        }

        // 2. Instagram
        if matches!(host, "instagram.com" | "instagr.am" | "ddinstagram.com") {
            let _ = parsed.set_host(Some("www.instagram.com"));
            let (post_kind, primary_engine, fallback_engine, likely_requires_auth) = if path
                .to_ascii_lowercase()
                .starts_with("/stories/highlights/")
            {
                (
                    PostKind::StoryHighlight,
                    EngineKind::GalleryDl,
                    EngineKind::YtDlp,
                    true,
                )
            } else if let Some(caps) = RE_IG_PATH.captures(&path) {
                match caps
                    .get(1)
                    .map(|m| m.as_str().to_ascii_lowercase())
                    .as_deref()
                {
                    Some("reel" | "reels" | "tv") => (
                        PostKind::ReelShort,
                        EngineKind::YtDlp,
                        EngineKind::GalleryDl,
                        false,
                    ),
                    Some("stories") => (
                        PostKind::Story,
                        EngineKind::GalleryDl,
                        EngineKind::YtDlp,
                        true,
                    ),
                    Some("p") => (
                        PostKind::Carousel,
                        EngineKind::GalleryDl,
                        EngineKind::YtDlp,
                        false,
                    ),
                    _ => (
                        PostKind::Single,
                        EngineKind::YtDlp,
                        EngineKind::GalleryDl,
                        false,
                    ),
                }
            } else {
                (
                    PostKind::Single,
                    EngineKind::GalleryDl,
                    EngineKind::YtDlp,
                    false,
                )
            };

            return Ok(RouteDecision {
                normalized_url: parsed.to_string(),
                platform: Platform::Instagram,
                post_kind,
                primary_engine,
                fallback_engine,
                likely_requires_auth,
            });
        }

        // 3. TikTok
        if matches!(
            host,
            "tiktok.com" | "vm.tiktok.com" | "vt.tiktok.com" | "vxtiktok.com"
        ) {
            if host == "vxtiktok.com" {
                let _ = parsed.set_host(Some("www.tiktok.com"));
            }
            let (post_kind, primary_engine, fallback_engine) =
                if let Some(caps) = RE_TT_PATH.captures(&path) {
                    if caps
                        .get(1)
                        .is_some_and(|m| m.as_str().eq_ignore_ascii_case("photo"))
                    {
                        (
                            PostKind::Slideshow,
                            EngineKind::GalleryDl,
                            EngineKind::YtDlp,
                        )
                    } else {
                        (
                            PostKind::ReelShort,
                            EngineKind::YtDlp,
                            EngineKind::GalleryDl,
                        )
                    }
                } else {
                    // Enlaces cortos vm.tiktok.com / vt.tiktok.com pueden resolver a vídeo o slideshow
                    (
                        PostKind::ReelShort,
                        EngineKind::YtDlp,
                        EngineKind::GalleryDl,
                    )
                };

            return Ok(RouteDecision {
                normalized_url: parsed.to_string(),
                platform: Platform::TikTok,
                post_kind,
                primary_engine,
                fallback_engine,
                likely_requires_auth: false,
            });
        }

        // 4. Facebook
        if matches!(
            host,
            "facebook.com" | "fb.watch" | "fb.com" | "web.facebook.com"
        ) {
            let lower_path = path.to_ascii_lowercase();
            let (post_kind, primary_engine, fallback_engine, likely_requires_auth) =
                if lower_path.starts_with("/reel/") || lower_path.starts_with("/share/r/") {
                    (
                        PostKind::ReelShort,
                        EngineKind::YtDlp,
                        EngineKind::GalleryDl,
                        false,
                    )
                } else if lower_path.starts_with("/stories/") {
                    (
                        PostKind::Story,
                        EngineKind::GalleryDl,
                        EngineKind::YtDlp,
                        true,
                    )
                } else if lower_path.contains("/photo") || lower_path.starts_with("/share/p/") {
                    (
                        PostKind::Carousel,
                        EngineKind::GalleryDl,
                        EngineKind::YtDlp,
                        false,
                    )
                } else {
                    (
                        PostKind::Single,
                        EngineKind::YtDlp,
                        EngineKind::GalleryDl,
                        false,
                    )
                };

            return Ok(RouteDecision {
                normalized_url: parsed.to_string(),
                platform: Platform::Facebook,
                post_kind,
                primary_engine,
                fallback_engine,
                likely_requires_auth,
            });
        }

        Err(crate::error::SnapError::unsupported_platform(host))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_x_and_twitter_variants() {
        let r1 = UrlRouter::classify("https://x.com/rustlang/status/1858001234567890")
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(r1.platform, Platform::X);
        assert_eq!(r1.primary_engine, EngineKind::YtDlp);

        let r2 = UrlRouter::classify("https://fxtwitter.com/dev/status/99887766/photo/1")
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(r2.platform, Platform::X);
        assert_eq!(r2.post_kind, PostKind::Carousel);
        assert_eq!(r2.primary_engine, EngineKind::GalleryDl);
        assert!(r2.normalized_url.starts_with("https://x.com/"));
    }

    #[test]
    fn routes_instagram_posts_reels_and_stories() {
        let reel = UrlRouter::classify("https://www.instagram.com/reel/DC3xYzAbCdE/")
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(reel.platform, Platform::Instagram);
        assert_eq!(reel.post_kind, PostKind::ReelShort);
        assert_eq!(reel.primary_engine, EngineKind::YtDlp);

        let story = UrlRouter::classify("https://instagram.com/stories/creator/3501234567890/")
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(story.post_kind, PostKind::Story);
        assert!(story.likely_requires_auth);
        assert_eq!(story.primary_engine, EngineKind::GalleryDl);

        let highlight =
            UrlRouter::classify("https://www.instagram.com/stories/highlights/1799887766/")
                .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(highlight.post_kind, PostKind::StoryHighlight);
        assert!(highlight.likely_requires_auth);
    }

    #[test]
    fn routes_tiktok_shortlinks_videos_and_slideshows() {
        let short = UrlRouter::classify("https://vm.tiktok.com/ZMh987654/")
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(short.platform, Platform::TikTok);
        assert_eq!(short.primary_engine, EngineKind::YtDlp);

        let slide = UrlRouter::classify("https://www.tiktok.com/@artist/photo/7438001122334455")
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(slide.post_kind, PostKind::Slideshow);
        assert_eq!(slide.primary_engine, EngineKind::GalleryDl);
    }

    #[test]
    fn routes_facebook_watch_reels_and_photos() {
        let watch =
            UrlRouter::classify("https://fb.watch/vQp9LmN2xZ/").unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(watch.platform, Platform::Facebook);
        assert_eq!(watch.primary_engine, EngineKind::YtDlp);

        let reel = UrlRouter::classify("https://www.facebook.com/reel/112233445566")
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(reel.post_kind, PostKind::ReelShort);
    }

    #[test]
    fn extracts_multiple_urls_from_pasted_text() {
        let input = "Mira estos enlaces:\nhttps://x.com/a/status/111\nhttps://example.org/nope\nhttps://vm.tiktok.com/ZM12345/, genial!";
        let found = UrlRouter::extract_supported_urls(input);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].platform, Platform::X);
        assert_eq!(found[1].platform, Platform::TikTok);
    }
}
