//! `snapvault-core` — Dominio puro de SnapVault.
//!
//! No depende de UI, red ni base de datos. Define:
//! - Modelos canónicos (`Platform`, `PostKind`, `MediaItem`, `DownloadJob`, `AppSettings`).
//! - Enrutador de URLs (`router`) con detección de plataforma, tipo de publicación y motor óptimo.
//! - Sanitizador de nombres de archivo y rutas para Windows 11 (`sanitize`).
//! - Errores de dominio tipados (`error::SnapError`) con claves traducibles (`es` / `en`).
//! - Traits / puertos hexagonales (`ports`) para proveedores, almacenamiento y secretos.

pub mod error;
pub mod model;
pub mod ports;
pub mod router;
pub mod sanitize;

pub use error::{ErrorCode, Result, SnapError};
pub use model::{
    AccentTheme, AppSettings, BrowserSource, CookieConfig, DownloadJob, EngineKind, EngineStatus,
    JobPriority, JobStatus, Locale, MediaFormat, MediaItem, MediaVariant, OutputConversion,
    Platform, PostKind, ProgressSnapshot, ThemeMode,
};
pub use ports::{CookieVault, JobRepository, MediaProvider, SettingsRepository};
pub use router::{RouteDecision, UrlRouter};
pub use sanitize::{
    expand_filename_template, sanitize_windows_filename, validate_public_https_url,
};
