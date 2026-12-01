use std::path::{Path, PathBuf};

use directories::{ProjectDirs, UserDirs};
use snapvault_core::{ErrorCode, Result, SnapError};

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub data_dir: PathBuf,
    pub engines_dir: PathBuf,
    pub thumbnails_dir: PathBuf,
    pub logs_dir: PathBuf,
    pub secrets_dir: PathBuf,
    pub database_file: PathBuf,
    pub default_downloads_dir: PathBuf,
}

impl AppPaths {
    pub fn discover() -> Result<Self> {
        let proj = ProjectDirs::from("com", "SnapVault", "SnapVault").ok_or_else(|| {
            SnapError::new(
                ErrorCode::FilesystemError,
                "No se pudo resolver el directorio %LOCALAPPDATA% del usuario.",
                false,
            )
        })?;

        let data_dir = proj.data_local_dir().to_path_buf();
        let default_downloads_dir = UserDirs::new()
            .and_then(|u| u.download_dir().map(|d| d.join("SnapVault")))
            .unwrap_or_else(|| data_dir.join("Downloads"));

        Self::from_base_dirs(data_dir, default_downloads_dir)
    }

    pub fn from_base_dirs(data_dir: PathBuf, default_downloads_dir: PathBuf) -> Result<Self> {
        let engines_dir = data_dir.join("engines");
        let thumbnails_dir = data_dir.join("thumbnails");
        let logs_dir = data_dir.join("logs");
        let secrets_dir = data_dir.join("secrets");
        let database_file = data_dir.join("snapvault.db");

        for dir in [
            &data_dir,
            &engines_dir,
            &thumbnails_dir,
            &logs_dir,
            &secrets_dir,
            &default_downloads_dir,
        ] {
            std::fs::create_dir_all(dir).map_err(|e| {
                SnapError::new(
                    ErrorCode::FilesystemError,
                    format!("Error al crear carpeta '{}': {e}", dir.display()),
                    false,
                )
            })?;
        }

        Ok(Self {
            data_dir,
            engines_dir,
            thumbnails_dir,
            logs_dir,
            secrets_dir,
            database_file,
            default_downloads_dir,
        })
    }

    /// Normaliza rutas largas en Windows (`\\?\`) cuando superan el umbral clásico de `MAX_PATH` (240 chars).
    pub fn to_long_path_safe(path: &Path) -> PathBuf {
        let s = path.to_string_lossy();
        if cfg!(windows) && s.len() >= 240 && !s.starts_with(r"\\?\") && path.is_absolute() {
            PathBuf::from(format!(r"\\?\{s}"))
        } else {
            path.to_path_buf()
        }
    }
}
