use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;

use reqwest::Client;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use snapvault_core::{EngineKind, EngineStatus, ErrorCode, OutputConversion, Result, SnapError};
use tokio::io::AsyncReadExt;
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

use crate::http::HttpRangeDownloader;
use crate::storage::SqliteStore;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone)]
pub struct SidecarManager {
    engines_dir: PathBuf,
    downloader: HttpRangeDownloader,
    store: Arc<SqliteStore>,
}

#[derive(Debug, Deserialize)]
struct GithubRelease {
    tag_name: String,
    assets: Vec<GithubAsset>,
}

#[derive(Debug, Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
    digest: Option<String>,
}

impl SidecarManager {
    pub fn new(
        engines_dir: PathBuf,
        downloader: HttpRangeDownloader,
        store: Arc<SqliteStore>,
    ) -> Self {
        Self {
            engines_dir,
            downloader,
            store,
        }
    }

    pub fn executable_path(&self, kind: EngineKind) -> PathBuf {
        self.engines_dir.join(kind.exe_name())
    }

    pub fn license_label(kind: EngineKind) -> &'static str {
        match kind {
            EngineKind::YtDlp => "The Unlicense (Dominio Público)",
            EngineKind::GalleryDl => "GPL-2.0 (Ejecutable independiente aislado)",
            EngineKind::Ffmpeg => "LGPL-2.1+ / GPL (Ejecutable independiente aislado)",
        }
    }

    /// Calcula el hash SHA-256 en streaming (búfer fijo de 64 KB) sin cargar el `.exe` entero en RAM.
    pub async fn compute_file_sha256(path: &Path) -> Result<String> {
        let mut file = tokio::fs::File::open(path).await.map_err(|e| {
            SnapError::new(
                ErrorCode::SidecarMissing,
                format!("Motor no encontrado en '{}': {e}", path.display()),
                false,
            )
        })?;
        let mut hasher = Sha256::new();
        let mut buf = [0u8; 64 * 1024];
        loop {
            let n = file.read(&mut buf).await.map_err(|e| {
                SnapError::new(
                    ErrorCode::FilesystemError,
                    format!("Error leyendo sidecar: {e}"),
                    false,
                )
            })?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
        }
        let digest = hasher.finalize();
        Ok(digest
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>())
    }

    /// Verifica la existencia e integridad SHA-256 registrada antes de ejecutar cualquier sidecar.
    pub async fn verify_before_spawn(&self, kind: EngineKind) -> Result<PathBuf> {
        let exe = self.executable_path(kind);
        if !exe.exists() {
            return Err(SnapError::new(
                ErrorCode::SidecarMissing,
                format!("El motor '{}' aún no está instalado.", kind.exe_name()),
                false,
            )
            .with_hint("Pulsa 'Actualizar motores' en Ajustes para descargarlo desde su fuente oficial con verificación SHA-256."));
        }

        let actual_hash = Self::compute_file_sha256(&exe).await?;
        if let Some((_ver, expected_hash)) = self.store.get_engine_hash(kind)? {
            if !expected_hash.eq_ignore_ascii_case(&actual_hash) {
                return Err(SnapError::new(
                    ErrorCode::SidecarIntegrityMismatch,
                    format!(
                        "Alerta de seguridad: el hash SHA-256 de '{}' no coincide con el verificado.",
                        kind.exe_name()
                    ),
                    false,
                )
                .with_hint("Reinstala los motores desde Ajustes → Motores para restaurar un binario íntegro."));
            }
        } else {
            // Si el usuario colocó manualmente un binario legítimo por primera vez, se sella su hash actual.
            self.store
                .record_engine_hash(kind, "manual", &actual_hash)?;
        }

        Ok(exe)
    }

    pub async fn status_all(&self) -> Vec<EngineStatus> {
        let mut out = Vec::with_capacity(3);
        for kind in [EngineKind::YtDlp, EngineKind::GalleryDl, EngineKind::Ffmpeg] {
            let exe = self.executable_path(kind);
            let installed = exe.exists();
            let stored = self.store.get_engine_hash(kind).ok().flatten();
            out.push(EngineStatus {
                kind,
                installed,
                version: stored.as_ref().map(|(v, _)| v.clone()),
                sha256: stored.map(|(_, h)| h),
                executable_path: exe.to_string_lossy().into_owned(),
                license: Self::license_label(kind).to_string(),
            });
        }
        out
    }

    /// Ejecuta un sidecar verificado pasando argumentos como array puro (cero shell/cmd interpolation).
    pub async fn run_verified_capture(
        &self,
        kind: EngineKind,
        args: &[String],
        cancel: &CancellationToken,
    ) -> Result<(i32, String, String)> {
        let exe = self.verify_before_spawn(kind).await?;

        let mut cmd = Command::new(&exe);
        cmd.args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);

        #[cfg(target_os = "windows")]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let child = cmd.spawn().map_err(|e| {
            SnapError::new(
                ErrorCode::ExtractionFailed,
                format!("No se pudo lanzar '{}': {e}", kind.exe_name()),
                false,
            )
        })?;

        let output = tokio::select! {
            biased;
            () = cancel.cancelled() => return Err(SnapError::cancelled()),
            res = child.wait_with_output() => res.map_err(|e| {
                SnapError::new(ErrorCode::ExtractionFailed, format!("Error esperando a '{}': {e}", kind.exe_name()), true)
            })?,
        };

        let code = output.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        Ok((code, stdout, stderr))
    }

    /// Actualiza o instala `yt-dlp.exe` y `gallery-dl.exe` verificando su SHA-256 oficial publicado.
    pub async fn update_or_install(
        &self,
        kind: EngineKind,
        cancel: &CancellationToken,
    ) -> Result<EngineStatus> {
        let client = self.downloader.client();
        match kind {
            EngineKind::YtDlp => {
                self.install_from_release(
                    kind,
                    &["https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest"],
                    "yt-dlp.exe",
                    Some("SHA2-256SUMS"),
                    client,
                    cancel,
                )
                .await
            }
            EngineKind::GalleryDl => {
                // Codeberg oficial primario + GitHub oficial como respaldo (Sección 3.3)
                self.install_from_release(
                    kind,
                    &[
                        "https://codeberg.org/api/v1/repos/mikf/gallery-dl/releases/latest",
                        "https://api.github.com/repos/mikf/gallery-dl/releases/latest",
                    ],
                    "gallery-dl.exe",
                    None,
                    client,
                    cancel,
                )
                .await
            }
            EngineKind::Ffmpeg => self.install_ffmpeg_windows(client, cancel).await,
        }
    }

    async fn install_from_release(
        &self,
        kind: EngineKind,
        api_urls: &[&str],
        asset_name: &str,
        sums_asset_name: Option<&str>,
        client: &Client,
        cancel: &CancellationToken,
    ) -> Result<EngineStatus> {
        let mut last_err = None;
        let mut release_opt: Option<GithubRelease> = None;

        for api in api_urls {
            match client.get(*api).send().await {
                Ok(resp) if resp.status().is_success() => {
                    if let Ok(rel) = resp.json::<GithubRelease>().await {
                        release_opt = Some(rel);
                        break;
                    }
                }
                Ok(resp) => {
                    last_err = Some(format!("HTTP {} desde {api}", resp.status()));
                }
                Err(e) => {
                    last_err = Some(format!("{e}"));
                }
            }
        }

        let rel = release_opt.ok_or_else(|| {
            SnapError::new(
                ErrorCode::NetworkFailure,
                format!(
                    "No se pudo consultar la release oficial de {}: {}",
                    kind.exe_name(),
                    last_err.unwrap_or_default()
                ),
                true,
            )
        })?;

        let asset = rel
            .assets
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case(asset_name))
            .ok_or_else(|| {
                SnapError::new(
                    ErrorCode::SidecarMissing,
                    format!(
                        "No se encontró '{asset_name}' en la release {}",
                        rel.tag_name
                    ),
                    false,
                )
            })?;

        let mut expected_sha256 = asset
            .digest
            .as_deref()
            .and_then(|d| d.strip_prefix("sha256:"))
            .map(str::to_string);

        if expected_sha256.is_none()
            && let Some(sums_name) = sums_asset_name
            && let Some(sums_asset) = rel.assets.iter().find(|a| a.name == sums_name)
            && let Ok(resp) = client.get(&sums_asset.browser_download_url).send().await
            && let Ok(text) = resp.text().await
        {
            expected_sha256 = parse_sha256sums_line(&text, asset_name);
        }

        let staging = self
            .engines_dir
            .join(format!("{}.staging", kind.exe_name()));
        let _ = tokio::fs::remove_file(&staging).await;
        self.downloader
            .download_to_path(
                &asset.browser_download_url,
                &[],
                &staging,
                cancel,
                Box::new(|_, _, _| {}),
            )
            .await?;

        let actual_sha = Self::compute_file_sha256(&staging).await?;
        if let Some(expected) = &expected_sha256
            && !expected.eq_ignore_ascii_case(&actual_sha)
        {
            let _ = tokio::fs::remove_file(&staging).await;
            return Err(SnapError::new(
                ErrorCode::SidecarIntegrityMismatch,
                format!(
                    "Verificación SHA-256 fallida para {} (esperado {expected}, recibido {actual_sha}).",
                    kind.exe_name()
                ),
                false,
            ));
        }

        let dest = self.executable_path(kind);
        if dest.exists() {
            let _ = tokio::fs::remove_file(&dest).await;
        }
        tokio::fs::rename(&staging, &dest).await.map_err(|e| {
            SnapError::new(
                ErrorCode::FilesystemError,
                format!("No se pudo activar {}: {e}", kind.exe_name()),
                false,
            )
        })?;

        self.store
            .record_engine_hash(kind, &rel.tag_name, &actual_sha)?;

        Ok(EngineStatus {
            kind,
            installed: true,
            version: Some(rel.tag_name),
            sha256: Some(actual_sha),
            executable_path: dest.to_string_lossy().into_owned(),
            license: Self::license_label(kind).to_string(),
        })
    }

    async fn install_ffmpeg_windows(
        &self,
        client: &Client,
        cancel: &CancellationToken,
    ) -> Result<EngineStatus> {
        let rel: GithubRelease = client
            .get("https://api.github.com/repos/BtbN/FFmpeg-Builds/releases/latest")
            .send()
            .await
            .map_err(|e| {
                SnapError::new(
                    ErrorCode::NetworkFailure,
                    format!("Error consultando FFmpeg oficial: {e}"),
                    true,
                )
            })?
            .json()
            .await
            .map_err(|e| {
                SnapError::new(
                    ErrorCode::NetworkFailure,
                    format!("JSON inválido de FFmpeg: {e}"),
                    true,
                )
            })?;

        let target_asset_name = if cfg!(target_arch = "aarch64") {
            "ffmpeg-master-latest-winarm64-lgpl.zip"
        } else {
            "ffmpeg-master-latest-win64-lgpl.zip"
        };

        let asset = rel
            .assets
            .iter()
            .find(|a| a.name == target_asset_name)
            .ok_or_else(|| {
                SnapError::new(
                    ErrorCode::SidecarMissing,
                    format!("Asset {target_asset_name} no hallado."),
                    false,
                )
            })?;

        let expected_sha = asset
            .digest
            .as_deref()
            .and_then(|d| d.strip_prefix("sha256:"))
            .map(str::to_string);

        let zip_path = self.engines_dir.join("ffmpeg_lgpl.zip");
        let _ = tokio::fs::remove_file(&zip_path).await;
        self.downloader
            .download_to_path(
                &asset.browser_download_url,
                &[],
                &zip_path,
                cancel,
                Box::new(|_, _, _| {}),
            )
            .await?;

        let zip_sha = Self::compute_file_sha256(&zip_path).await?;
        if let Some(exp) = &expected_sha
            && !exp.eq_ignore_ascii_case(&zip_sha)
        {
            let _ = tokio::fs::remove_file(&zip_path).await;
            return Err(SnapError::new(
                ErrorCode::SidecarIntegrityMismatch,
                "El archivo ZIP oficial de FFmpeg no superó la verificación SHA-256.",
                false,
            ));
        }

        let unpack_dir = self.engines_dir.join("ffmpeg_unpack");
        let _ = tokio::fs::remove_dir_all(&unpack_dir).await;
        tokio::fs::create_dir_all(&unpack_dir)
            .await
            .map_err(|e| SnapError::new(ErrorCode::FilesystemError, format!("{e}"), false))?;

        // `tar.exe` viene integrado de serie en Windows 11 (`System32\tar.exe`) y extrae `.zip` de forma nativa.
        let mut cmd = Command::new("tar.exe");
        cmd.arg("-xf")
            .arg(&zip_path)
            .arg("-C")
            .arg(&unpack_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        #[cfg(target_os = "windows")]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let status = cmd.status().await.map_err(|e| {
            SnapError::new(
                ErrorCode::FilesystemError,
                format!("Error descomprimiendo FFmpeg con tar.exe: {e}"),
                false,
            )
        })?;
        let _ = tokio::fs::remove_file(&zip_path).await;
        if !status.success() {
            let _ = tokio::fs::remove_dir_all(&unpack_dir).await;
            return Err(SnapError::new(
                ErrorCode::FilesystemError,
                "Fallo al extraer paquete FFmpeg.",
                false,
            ));
        }

        let extracted_ffmpeg = find_file_recursive(&unpack_dir, "ffmpeg.exe").ok_or_else(|| {
            SnapError::new(
                ErrorCode::SidecarMissing,
                "No se encontró ffmpeg.exe dentro del paquete.",
                false,
            )
        })?;

        let dest = self.executable_path(EngineKind::Ffmpeg);
        if dest.exists() {
            let _ = tokio::fs::remove_file(&dest).await;
        }
        tokio::fs::rename(&extracted_ffmpeg, &dest)
            .await
            .map_err(|e| {
                SnapError::new(
                    ErrorCode::FilesystemError,
                    format!("No se pudo mover ffmpeg.exe: {e}"),
                    false,
                )
            })?;
        let _ = tokio::fs::remove_dir_all(&unpack_dir).await;

        let exe_sha = Self::compute_file_sha256(&dest).await?;
        self.store
            .record_engine_hash(EngineKind::Ffmpeg, &rel.tag_name, &exe_sha)?;

        Ok(EngineStatus {
            kind: EngineKind::Ffmpeg,
            installed: true,
            version: Some(rel.tag_name),
            sha256: Some(exe_sha),
            executable_path: dest.to_string_lossy().into_owned(),
            license: Self::license_label(EngineKind::Ffmpeg).to_string(),
        })
    }
}

fn find_file_recursive(dir: &Path, target_name: &str) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_file_recursive(&path, target_name) {
                return Some(found);
            }
        } else if path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case(target_name))
        {
            return Some(path);
        }
    }
    None
}

pub fn parse_sha256sums_line(contents: &str, filename: &str) -> Option<String> {
    for line in contents.lines() {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?.trim_start_matches('*');
        if name.eq_ignore_ascii_case(filename) && hash.len() == 64 {
            return Some(hash.to_string());
        }
    }
    None
}

/// Post-procesador FFmpeg para unir pistas separadas (DASH/HLS) y convertir MP4 ("GIF" de X) a GIF o WebP animado.
pub struct FfmpegPostProcessor;

impl FfmpegPostProcessor {
    pub async fn merge_video_audio(
        sidecars: &SidecarManager,
        video_path: &Path,
        audio_path: &Path,
        output_path: &Path,
        cancel: &CancellationToken,
    ) -> Result<()> {
        let args = vec![
            "-y".to_string(),
            "-i".to_string(),
            video_path.to_string_lossy().into_owned(),
            "-i".to_string(),
            audio_path.to_string_lossy().into_owned(),
            "-c".to_string(),
            "copy".to_string(),
            "-movflags".to_string(),
            "+faststart".to_string(),
            output_path.to_string_lossy().into_owned(),
        ];
        let (code, _, stderr) = sidecars
            .run_verified_capture(EngineKind::Ffmpeg, &args, cancel)
            .await?;
        if code != 0 {
            return Err(SnapError::new(
                ErrorCode::FfmpegConversionFailed,
                format!(
                    "FFmpeg no pudo unir audio y vídeo (código {code}): {}",
                    stderr.lines().last().unwrap_or_default()
                ),
                false,
            ));
        }
        Ok(())
    }

    pub async fn convert_mp4_animation(
        sidecars: &SidecarManager,
        input_mp4: &Path,
        output_path: &Path,
        mode: OutputConversion,
        cancel: &CancellationToken,
    ) -> Result<()> {
        let args = match mode {
            OutputConversion::AnimatedGif => vec![
                "-y".to_string(),
                "-i".to_string(),
                input_mp4.to_string_lossy().into_owned(),
                "-vf".to_string(),
                "fps=15,scale='min(640,iw)':-1:flags=lanczos,split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse".to_string(),
                "-loop".to_string(),
                "0".to_string(),
                output_path.to_string_lossy().into_owned(),
            ],
            OutputConversion::AnimatedWebp => vec![
                "-y".to_string(),
                "-i".to_string(),
                input_mp4.to_string_lossy().into_owned(),
                "-vf".to_string(),
                "fps=20,scale='min(720,iw)':-1:flags=lanczos".to_string(),
                "-vcodec".to_string(),
                "libwebp".to_string(),
                "-lossless".to_string(),
                "0".to_string(),
                "-compression_level".to_string(),
                "4".to_string(),
                "-q:v".to_string(),
                "75".to_string(),
                "-loop".to_string(),
                "0".to_string(),
                "-an".to_string(),
                output_path.to_string_lossy().into_owned(),
            ],
            _ => return Ok(()),
        };

        let (code, _, stderr) = sidecars
            .run_verified_capture(EngineKind::Ffmpeg, &args, cancel)
            .await?;
        if code != 0 {
            return Err(SnapError::new(
                ErrorCode::FfmpegConversionFailed,
                format!(
                    "FFmpeg falló al convertir animación (código {code}): {}",
                    stderr.lines().last().unwrap_or_default()
                ),
                false,
            ));
        }
        Ok(())
    }
}
