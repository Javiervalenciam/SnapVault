use std::path::PathBuf;
use std::sync::Arc;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use snapvault_core::ports::ExtractRequest;
use snapvault_core::{
    AppSettings, BrowserSource, CookieVault, DownloadJob, EngineKind, EngineStatus, ErrorCode,
    JobPriority, JobRepository, JobStatus, MediaFormat, MediaItem, OutputConversion, Platform,
    PostKind, Result, SettingsRepository, SnapError, ThemeMode, UrlRouter,
    expand_filename_template,
};
use snapvault_engine::DownloadEngine;
use snapvault_infra::{DpapiCookieVault, SidecarManager, SqliteStore};
use snapvault_providers::ProviderRegistry;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt as AutostartExt;
use tauri_plugin_opener::OpenerExt;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

pub struct AppState {
    pub store: Arc<SqliteStore>,
    pub vault: DpapiCookieVault,
    pub sidecars: SidecarManager,
    pub providers: Arc<ProviderRegistry>,
    pub engine: DownloadEngine,
}

#[derive(Debug, Serialize)]
pub struct DetectedRouteDto {
    pub normalized_url: String,
    pub platform: Platform,
    pub post_kind: PostKind,
    pub likely_requires_auth: bool,
}

#[derive(Debug, Deserialize)]
pub struct EnqueueItemDto {
    pub source_url: String,
    pub direct_url: String,
    pub audio_url: Option<String>,
    pub http_headers: Vec<(String, String)>,
    pub platform: Platform,
    pub post_kind: PostKind,
    pub remote_id: String,
    pub title: String,
    pub author: String,
    pub thumbnail_path: Option<String>,
    pub format: MediaFormat,
    pub conversion: OutputConversion,
    pub item_index: Option<usize>,
    pub priority: Option<JobPriority>,
    pub filesize_approx: Option<u64>,
}

#[tauri::command]
pub fn detect_supported_urls(text: String) -> Vec<DetectedRouteDto> {
    UrlRouter::extract_supported_urls(&text)
        .into_iter()
        .map(|r| DetectedRouteDto {
            normalized_url: r.normalized_url,
            platform: r.platform,
            post_kind: r.post_kind,
            likely_requires_auth: r.likely_requires_auth,
        })
        .collect()
}

#[tauri::command]
pub async fn analyze_urls(state: State<'_, AppState>, text: String) -> Result<Vec<MediaItem>> {
    let routes = UrlRouter::extract_supported_urls(&text);
    if routes.is_empty() {
        // Si el usuario pegó una única cadena inválida, devolver el diagnóstico específico
        let _ = UrlRouter::classify(text.trim())?;
        return Err(SnapError::invalid_url(
            "No se detectó ningún enlace compatible.",
        ));
    }

    let settings = state.store.load_settings()?;
    let mut all_items = Vec::new();
    let mut last_error: Option<SnapError> = None;

    for route in routes {
        let req = ExtractRequest {
            url: route.normalized_url,
            cookie_source: settings.cookies.source,
            cookies_file_path: None,
        };
        match state.providers.extract_url(req).await {
            Ok(mut media_list) => all_items.append(&mut media_list),
            Err(e) => last_error = Some(e),
        }
    }

    if all_items.is_empty() {
        return Err(last_error.unwrap_or_else(|| {
            SnapError::new(
                ErrorCode::ExtractionFailed,
                "No se encontraron elementos multimedia descargables.",
                false,
            )
        }));
    }

    Ok(all_items)
}

#[tauri::command]
pub async fn enqueue_downloads(
    state: State<'_, AppState>,
    items: Vec<EnqueueItemDto>,
) -> Result<Vec<DownloadJob>> {
    let settings = state.store.load_settings()?;
    let today = Utc::now().format("%Y-%m-%d").to_string();
    let mut queued = Vec::with_capacity(items.len());

    for item in items {
        let ext = match item.conversion {
            OutputConversion::AnimatedGif => MediaFormat::Gif.extension(),
            OutputConversion::AnimatedWebp => MediaFormat::Webp.extension(),
            _ => item.format.extension(),
        };

        let file_name = expand_filename_template(
            &settings.filename_template,
            item.platform.as_str(),
            &item.author,
            &today,
            &item.title,
            &item.remote_id,
            item.item_index,
            ext,
        );

        let now = Utc::now();
        let job = DownloadJob {
            id: Uuid::now_v7(),
            source_url: item.source_url,
            direct_url: item.direct_url,
            audio_url: item.audio_url,
            http_headers: item.http_headers,
            platform: item.platform,
            post_kind: item.post_kind,
            title: item.title,
            author: item.author,
            thumbnail_path: item.thumbnail_path,
            format: item.format,
            conversion: item.conversion,
            target_dir: settings.download_dir.clone(),
            file_name,
            final_path: None,
            priority: item.priority.unwrap_or_default(),
            status: JobStatus::Queued,
            downloaded_bytes: 0,
            total_bytes: item.filesize_approx,
            speed_bps: 0,
            eta_secs: None,
            retry_count: 0,
            error_message: None,
            created_at: now,
            updated_at: now,
        };

        let saved = state.engine.enqueue(job).await?;
        queued.push(saved);
    }

    Ok(queued)
}

#[tauri::command]
pub async fn pause_download(state: State<'_, AppState>, job_id: String) -> Result<()> {
    let id = parse_uuid(&job_id)?;
    state.engine.pause(id).await
}

#[tauri::command]
pub async fn resume_download(state: State<'_, AppState>, job_id: String) -> Result<()> {
    let id = parse_uuid(&job_id)?;
    state.engine.resume(id).await
}

#[tauri::command]
pub async fn cancel_download(state: State<'_, AppState>, job_id: String) -> Result<()> {
    let id = parse_uuid(&job_id)?;
    state.engine.cancel(id).await
}

#[tauri::command]
pub fn list_active_downloads(state: State<'_, AppState>) -> Result<Vec<DownloadJob>> {
    state.store.list_active_jobs()
}

#[tauri::command]
pub fn search_download_history(
    state: State<'_, AppState>,
    query: Option<String>,
    platform: Option<Platform>,
    limit: usize,
    offset: usize,
) -> Result<Vec<DownloadJob>> {
    state
        .store
        .search_history(query.as_deref(), platform, limit.clamp(1, 500), offset)
}

#[tauri::command]
pub fn delete_history_item(state: State<'_, AppState>, job_id: String) -> Result<()> {
    let id = parse_uuid(&job_id)?;
    state.store.delete_job(id)
}

#[tauri::command]
pub fn clear_history(state: State<'_, AppState>) -> Result<usize> {
    state.store.clear_completed_history()
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettings> {
    let mut s = state.store.load_settings()?;
    s.cookies.has_encrypted_cookies_txt = state.vault.has_stored_cookies();
    Ok(s)
}

#[tauri::command]
pub fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    mut settings: AppSettings,
) -> Result<AppSettings> {
    settings.max_concurrent_downloads = settings.max_concurrent_downloads.clamp(1, 8);
    settings.cookies.has_encrypted_cookies_txt = state.vault.has_stored_cookies();

    let target = PathBuf::from(&settings.download_dir);
    std::fs::create_dir_all(&target).map_err(|e| {
        SnapError::new(
            ErrorCode::FilesystemError,
            format!("La carpeta de descargas no es válida o accesible: {e}"),
            false,
        )
    })?;

    state
        .engine
        .set_max_concurrency(settings.clamped_concurrency());
    state
        .providers
        .set_request_delay_ms(settings.request_delay_ms);

    // Sincronizar inicio automático con Windows 11
    let autolaunch = app.autolaunch();
    if settings.start_with_windows {
        let _ = autolaunch.enable();
    } else {
        let _ = autolaunch.disable();
    }

    // Sincronizar modo Mica de la ventana principal
    #[cfg(target_os = "windows")]
    if let Some(win) = app.get_webview_window("main") {
        let dark_pref = match settings.theme_mode {
            ThemeMode::Dark => Some(true),
            ThemeMode::Light => Some(false),
            ThemeMode::System => None,
        };
        let _ = window_vibrancy::apply_mica(&win, dark_pref);
    }

    state.store.save_settings(&settings)?;
    Ok(settings)
}

#[tauri::command]
pub fn accept_legal_notice(state: State<'_, AppState>) -> Result<AppSettings> {
    let mut settings = state.store.load_settings()?;
    settings.legal_notice_accepted = true;
    state.store.save_settings(&settings)?;
    Ok(settings)
}

#[tauri::command]
pub fn import_cookies_file(state: State<'_, AppState>, file_path: String) -> Result<AppSettings> {
    let bytes = std::fs::read(&file_path).map_err(|e| {
        SnapError::new(
            ErrorCode::FilesystemError,
            format!("No se pudo leer el archivo cookies.txt seleccionado: {e}"),
            false,
        )
    })?;
    if bytes.is_empty() || bytes.len() > 8 * 1024 * 1024 {
        return Err(SnapError::new(
            ErrorCode::EncryptionError,
            "El archivo cookies.txt está vacío o supera el tamaño máximo (8 MB).",
            false,
        ));
    }

    state.vault.store_cookies(&bytes)?;

    let mut settings = state.store.load_settings()?;
    settings.cookies.source = BrowserSource::CookiesFile;
    settings.cookies.has_encrypted_cookies_txt = true;
    settings.cookies.updated_at = Some(Utc::now());
    state.store.save_settings(&settings)?;
    Ok(settings)
}

#[tauri::command]
pub fn clear_stored_cookies(state: State<'_, AppState>) -> Result<AppSettings> {
    state.vault.clear_cookies()?;
    let mut settings = state.store.load_settings()?;
    if settings.cookies.source == BrowserSource::CookiesFile {
        settings.cookies.source = BrowserSource::None;
    }
    settings.cookies.has_encrypted_cookies_txt = false;
    settings.cookies.updated_at = Some(Utc::now());
    state.store.save_settings(&settings)?;
    Ok(settings)
}

#[tauri::command]
pub async fn get_engines_status(state: State<'_, AppState>) -> Result<Vec<EngineStatus>> {
    Ok(state.sidecars.status_all().await)
}

#[tauri::command]
pub async fn update_all_engines(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<EngineStatus>> {
    let cancel = CancellationToken::new();
    let mut updated = Vec::with_capacity(3);
    for kind in [EngineKind::YtDlp, EngineKind::GalleryDl, EngineKind::Ffmpeg] {
        let _ = app.emit("engines://updating", kind.exe_name());
        let st = state.sidecars.update_or_install(kind, &cancel).await?;
        updated.push(st);
    }
    let _ = app.emit("engines://updated", &updated);
    Ok(updated)
}

#[tauri::command]
pub fn reveal_in_folder(app: AppHandle, path: String) -> Result<()> {
    let p = PathBuf::from(&path);
    if p.is_file() {
        app.opener().reveal_item_in_dir(&p).map_err(|e| {
            SnapError::new(
                ErrorCode::FilesystemError,
                format!("Error abriendo carpeta: {e}"),
                false,
            )
        })
    } else {
        app.opener().open_path(&path, None::<&str>).map_err(|e| {
            SnapError::new(
                ErrorCode::FilesystemError,
                format!("Error abriendo ruta: {e}"),
                false,
            )
        })
    }
}

#[tauri::command]
pub fn open_downloaded_file(app: AppHandle, path: String) -> Result<()> {
    let p = PathBuf::from(&path);
    if !p.is_file() {
        return Err(SnapError::new(
            ErrorCode::FilesystemError,
            "El archivo ya no existe en la carpeta de destino.",
            false,
        ));
    }
    app.opener().open_path(&path, None::<&str>).map_err(|e| {
        SnapError::new(
            ErrorCode::FilesystemError,
            format!("No se pudo abrir el archivo: {e}"),
            false,
        )
    })
}

#[tauri::command]
pub fn open_external_url(app: AppHandle, url: String) -> Result<()> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") {
        return Err(SnapError::invalid_url(
            "Solo se permiten enlaces externos HTTPS.",
        ));
    }
    app.opener().open_url(trimmed, None::<&str>).map_err(|e| {
        SnapError::new(
            ErrorCode::FilesystemError,
            format!("No se pudo abrir el enlace externo: {e}"),
            false,
        )
    })
}

fn parse_uuid(s: &str) -> Result<Uuid> {
    Uuid::parse_str(s.trim()).map_err(|_| {
        SnapError::new(
            ErrorCode::InvalidUrl,
            "Identificador de tarea inválido.",
            false,
        )
    })
}
