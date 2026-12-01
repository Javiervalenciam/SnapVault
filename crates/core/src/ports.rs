use std::future::Future;
use std::pin::Pin;
use uuid::Uuid;

use crate::error::Result;
use crate::model::{AppSettings, BrowserSource, DownloadJob, JobStatus, MediaItem, Platform};

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

#[derive(Debug, Clone)]
pub struct ExtractRequest {
    pub url: String,
    pub cookie_source: BrowserSource,
    pub cookies_file_path: Option<String>,
}

/// Puerto primario hexagonal para adaptadores de plataformas multimedia (X, Instagram, Facebook, TikTok).
pub trait MediaProvider: Send + Sync {
    fn platform(&self) -> Platform;
    fn supports_url(&self, url: &str) -> bool;
    fn extract<'a>(&'a self, req: ExtractRequest) -> BoxFuture<'a, Result<Vec<MediaItem>>>;
}

/// Puerto de persistencia para la cola e historial de descargas (SQLite WAL).
pub trait JobRepository: Send + Sync {
    fn upsert_job(&self, job: &DownloadJob) -> Result<()>;
    fn update_status(
        &self,
        job_id: Uuid,
        status: JobStatus,
        downloaded_bytes: u64,
        total_bytes: Option<u64>,
        final_path: Option<&str>,
        error_message: Option<&str>,
    ) -> Result<()>;
    fn get_job(&self, job_id: Uuid) -> Result<Option<DownloadJob>>;
    fn list_active_jobs(&self) -> Result<Vec<DownloadJob>>;
    fn search_history(
        &self,
        query: Option<&str>,
        platform: Option<Platform>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<DownloadJob>>;
    fn delete_job(&self, job_id: Uuid) -> Result<()>;
    fn clear_completed_history(&self) -> Result<usize>;
}

/// Puerto de persistencia de configuración de usuario.
pub trait SettingsRepository: Send + Sync {
    fn load_settings(&self) -> Result<AppSettings>;
    fn save_settings(&self, settings: &AppSettings) -> Result<()>;
}

/// Puerto para cifrado local de cookies sensibles (Windows DPAPI).
pub trait CookieVault: Send + Sync {
    fn store_cookies(&self, plaintext_cookies_txt: &[u8]) -> Result<()>;
    fn load_cookies(&self) -> Result<Option<Vec<u8>>>;
    fn clear_cookies(&self) -> Result<()>;
    fn has_stored_cookies(&self) -> bool;
}
