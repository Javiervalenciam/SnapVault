//! `snapvault-infra` — Adaptadores de infraestructura de SnapVault.
//!
//! Contiene:
//! - `paths`: Directorios de datos de aplicación, descargas, sidecars, caché de miniaturas y logs.
//! - `secrets`: Cifrado en reposo de cookies con Windows DPAPI (`CryptProtectData` / `CryptUnprotectData`).
//! - `storage`: Persistencia SQLite en modo WAL (`rusqlite 0.43.0`) para cola, historial y ajustes.
//! - `http`: Descargas HTTP/2 en streaming con soporte `Range: bytes=<offset>-`, búfer fijo de 128 KB y `.part` atómico.
//! - `sidecar`: Gestor de `yt-dlp.exe`, `gallery-dl.exe` y `ffmpeg.exe` con verificación SHA-256 y post-procesado FFmpeg.
//! - `thumbnails`: Caché en disco de miniaturas para carga diferida en la UI.
//! - `logging`: Inicialización de `tracing` con rotación de archivos sin datos sensibles.

pub mod http;
pub mod logging;
pub mod paths;
pub mod secrets;
pub mod sidecar;
pub mod storage;
pub mod thumbnails;

pub use http::{DownloadProgressCallback, HttpRangeDownloader};
pub use logging::init_logging;
pub use paths::AppPaths;
pub use secrets::DpapiCookieVault;
pub use sidecar::{FfmpegPostProcessor, SidecarManager};
pub use storage::SqliteStore;
pub use thumbnails::ThumbnailCache;
