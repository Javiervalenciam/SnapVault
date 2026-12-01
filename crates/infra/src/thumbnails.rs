use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use snapvault_core::{ErrorCode, Result, SnapError};
use tokio::io::AsyncWriteExt;

use crate::http::HttpRangeDownloader;

/// Caché en disco para miniaturas remotas, evitando recargas y liberando memoria en WebView2.
#[derive(Clone)]
pub struct ThumbnailCache {
    cache_dir: PathBuf,
    downloader: HttpRangeDownloader,
}

impl ThumbnailCache {
    pub fn new(cache_dir: PathBuf, downloader: HttpRangeDownloader) -> Self {
        Self {
            cache_dir,
            downloader,
        }
    }

    pub fn cached_path_for(&self, thumbnail_url: &str) -> PathBuf {
        let mut hasher = Sha256::new();
        hasher.update(thumbnail_url.as_bytes());
        let digest = hasher.finalize();
        let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        let ext = if thumbnail_url.contains(".webp") {
            "webp"
        } else if thumbnail_url.contains(".png") {
            "png"
        } else {
            "jpg"
        };
        self.cache_dir.join(format!("{}.{}", &hex[..24], ext))
    }

    pub async fn fetch_or_get(&self, thumbnail_url: &str) -> Result<PathBuf> {
        let dest = self.cached_path_for(thumbnail_url);
        if dest.exists() {
            return Ok(dest);
        }

        let resp = self
            .downloader
            .client()
            .get(thumbnail_url)
            .send()
            .await
            .map_err(|e| {
                SnapError::new(
                    ErrorCode::NetworkFailure,
                    format!("No se pudo descargar miniatura: {e}"),
                    true,
                )
            })?;

        if !resp.status().is_success() {
            return Err(SnapError::new(
                ErrorCode::NetworkFailure,
                format!("Estado HTTP {} al obtener miniatura", resp.status()),
                true,
            ));
        }

        let tmp = dest.with_extension("part");
        let mut file = tokio::fs::File::create(&tmp).await.map_err(|e| {
            SnapError::new(
                ErrorCode::FilesystemError,
                format!("No se pudo crear archivo de caché: {e}"),
                false,
            )
        })?;

        let mut resp = resp;
        let mut written: usize = 0;
        const MAX_THUMB_BYTES: usize = 10 * 1024 * 1024;

        while let Some(chunk) = resp.chunk().await.map_err(|e| {
            SnapError::new(
                ErrorCode::NetworkFailure,
                format!("Error leyendo miniatura: {e}"),
                true,
            )
        })? {
            written = written.saturating_add(chunk.len());
            if written > MAX_THUMB_BYTES {
                let _ = tokio::fs::remove_file(&tmp).await;
                return Err(SnapError::new(
                    ErrorCode::NetworkFailure,
                    "Miniatura excede el límite de seguridad de 10 MB.",
                    false,
                ));
            }
            file.write_all(&chunk).await.map_err(|e| {
                SnapError::new(
                    ErrorCode::FilesystemError,
                    format!("Error escribiendo caché: {e}"),
                    false,
                )
            })?;
        }
        file.flush().await.map_err(|e| {
            SnapError::new(
                ErrorCode::FilesystemError,
                format!("Error vaciando caché: {e}"),
                false,
            )
        })?;
        drop(file);

        tokio::fs::rename(&tmp, &dest).await.map_err(|e| {
            SnapError::new(
                ErrorCode::FilesystemError,
                format!("Error moviendo miniatura: {e}"),
                false,
            )
        })?;

        Ok(dest)
    }

    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }
}
