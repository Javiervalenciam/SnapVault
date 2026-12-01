use serde::{Deserialize, Serialize};
use thiserror::Error;

pub type Result<T> = std::result::Result<T, SnapError>;

/// Código estable y serializable para traducir mensajes accionables en la UI (`es` / `en`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidUrl,
    UnsupportedPlatform,
    UnsafeUrlScheme,
    AuthRequired,
    RateLimited,
    NetworkFailure,
    HttpForbidden,
    HttpNotFound,
    SidecarMissing,
    SidecarIntegrityMismatch,
    ExtractionFailed,
    FfmpegConversionFailed,
    FilesystemError,
    StorageError,
    EncryptionError,
    Cancelled,
    InternalError,
}

#[derive(Debug, Error, Clone, Serialize, Deserialize)]
pub struct SnapError {
    pub code: ErrorCode,
    pub message: String,
    pub actionable_hint: Option<String>,
    pub retryable: bool,
}

impl std::fmt::Display for SnapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.actionable_hint {
            Some(hint) => write!(f, "{} ({})", self.message, hint),
            None => write!(f, "{}", self.message),
        }
    }
}

impl SnapError {
    pub fn new(code: ErrorCode, message: impl Into<String>, retryable: bool) -> Self {
        Self {
            code,
            message: message.into(),
            actionable_hint: None,
            retryable,
        }
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.actionable_hint = Some(hint.into());
        self
    }

    pub fn invalid_url(msg: impl Into<String>) -> Self {
        Self::new(ErrorCode::InvalidUrl, msg, false)
            .with_hint("Verifica que el enlace empiece por https:// y pertenezca a X, Instagram, Facebook o TikTok.")
    }

    pub fn unsupported_platform(host: &str) -> Self {
        Self::new(
            ErrorCode::UnsupportedPlatform,
            format!("Plataforma no soportada: {host}"),
            false,
        )
        .with_hint("Pega un enlace de X (Twitter), Instagram, Facebook o TikTok.")
    }

    pub fn auth_required(platform: &str) -> Self {
        Self::new(
            ErrorCode::AuthRequired,
            format!("Este contenido de {platform} requiere iniciar sesión."),
            false,
        )
        .with_hint("Abre Ajustes → Cookies para usar tu navegador o importar cookies.txt.")
    }

    pub fn rate_limited(retry_after_secs: Option<u64>) -> Self {
        let detail = retry_after_secs
            .map(|s| format!("Límite temporal de peticiones alcanzado (reintento en {s}s)."))
            .unwrap_or_else(|| "Límite temporal de peticiones alcanzado.".to_string());
        Self::new(ErrorCode::RateLimited, detail, true)
            .with_hint("SnapVault aplicará pausa automática con backoff antes de reintentar.")
    }

    pub fn cancelled() -> Self {
        Self::new(
            ErrorCode::Cancelled,
            "Descarga cancelada por el usuario.",
            false,
        )
    }
}
