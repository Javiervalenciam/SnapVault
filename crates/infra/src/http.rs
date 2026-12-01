use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use reqwest::header::{
    ACCEPT_RANGES, CONTENT_LENGTH, CONTENT_RANGE, HeaderMap, HeaderName, HeaderValue, RANGE,
    RETRY_AFTER, USER_AGENT,
};
use reqwest::{Client, StatusCode};
use snapvault_core::{ErrorCode, Result, SnapError};
use tokio::fs::OpenOptions;
use tokio::io::{AsyncWriteExt, BufWriter};
use tokio_util::sync::CancellationToken;

use crate::paths::AppPaths;

/// Tamaño fijo de búfer de escritura en disco (128 KB): mantiene el consumo de RAM constante.
pub const STREAM_BUFFER_SIZE: usize = 128 * 1024;

pub type DownloadProgressCallback = Box<dyn FnMut(u64, Option<u64>, u64) + Send>;

/// Inicialización perezosa del pool TLS (`rustls` + almacén raíz de Windows): evita cargar ~25 MB
/// de tablas X.509 durante el arranque en frío en reposo hasta que exista tráfico real.
#[derive(Clone, Default)]
pub struct HttpRangeDownloader {
    client: Arc<OnceLock<Client>>,
}

impl HttpRangeDownloader {
    pub fn new() -> Result<Self> {
        Ok(Self {
            client: Arc::new(OnceLock::new()),
        })
    }

    pub fn client(&self) -> &Client {
        self.client.get_or_init(|| {
            Client::builder()
                .use_rustls_tls()
                .http2_adaptive_window(true)
                .pool_max_idle_per_host(2)
                .pool_idle_timeout(Duration::from_secs(20))
                .connect_timeout(Duration::from_secs(15))
                .read_timeout(Duration::from_secs(45))
                .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36")
                .build()
                .unwrap_or_else(|_| Client::new())
        })
    }

    /// Descarga en streaming hacia `<final_path>.part` con soporte de reanudación HTTP `Range`
    /// y renombrado atómico al finalizar. Nunca carga el archivo completo en RAM.
    pub async fn download_to_path(
        &self,
        url: &str,
        extra_headers: &[(String, String)],
        final_path: &Path,
        cancel_token: &CancellationToken,
        mut on_progress: DownloadProgressCallback,
    ) -> Result<PathBuf> {
        if cancel_token.is_cancelled() {
            return Err(SnapError::cancelled());
        }

        let safe_final = AppPaths::to_long_path_safe(final_path);
        if let Some(parent) = safe_final.parent() {
            tokio::fs::create_dir_all(parent).await.map_err(|e| {
                SnapError::new(
                    ErrorCode::FilesystemError,
                    format!("No se pudo crear directorio destino: {e}"),
                    false,
                )
            })?;
        }

        let part_path = PathBuf::from(format!("{}.part", safe_final.display()));
        let existing_len = tokio::fs::metadata(&part_path)
            .await
            .map(|m| m.len())
            .unwrap_or(0);

        let mut headers = HeaderMap::new();
        for (k, v) in extra_headers {
            if let (Ok(name), Ok(val)) = (
                HeaderName::from_bytes(k.as_bytes()),
                HeaderValue::from_str(v),
            ) && name != USER_AGENT
            {
                headers.insert(name, val);
            }
        }
        if existing_len > 0
            && let Ok(range_val) = HeaderValue::from_str(&format!("bytes={existing_len}-"))
        {
            headers.insert(RANGE, range_val);
        }

        let resp = tokio::select! {
            biased;
            () = cancel_token.cancelled() => return Err(SnapError::cancelled()),
            res = self.client().get(url).headers(headers).send() => res.map_err(|e| {
                SnapError::new(
                    ErrorCode::NetworkFailure,
                    format!("Fallo de conexión durante la descarga: {e}"),
                    true,
                )
            })?,
        };

        let status = resp.status();
        if status == StatusCode::TOO_MANY_REQUESTS {
            let retry_after = resp
                .headers()
                .get(RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse::<u64>().ok());
            return Err(SnapError::rate_limited(retry_after));
        }
        if status == StatusCode::FORBIDDEN || status == StatusCode::UNAUTHORIZED {
            return Err(SnapError::new(
                ErrorCode::HttpForbidden,
                format!("Acceso denegado por el servidor multimedia ({status})."),
                false,
            )
            .with_hint("El enlace puede haber expirado o requerir cookies de sesión en Ajustes."));
        }
        if status == StatusCode::NOT_FOUND {
            return Err(SnapError::new(
                ErrorCode::HttpNotFound,
                "El recurso multimedia ya no existe (HTTP 404).",
                false,
            ));
        }
        if status == StatusCode::RANGE_NOT_SATISFIABLE && existing_len > 0 {
            // El archivo .part ya estaba completo o desincronizado: reiniciar limpiamente
            let _ = tokio::fs::remove_file(&part_path).await;
            return Err(SnapError::new(
                ErrorCode::NetworkFailure,
                "Rango previo inválido; reintentando descarga limpia.",
                true,
            ));
        }
        if !status.is_success() {
            return Err(SnapError::new(
                ErrorCode::NetworkFailure,
                format!("Respuesta HTTP inesperada: {status}"),
                status.is_server_error(),
            ));
        }

        let resumed = status == StatusCode::PARTIAL_CONTENT && existing_len > 0;
        let total_bytes = parse_total_bytes(resp.headers(), existing_len, resumed);

        let raw_file = if resumed {
            OpenOptions::new()
                .create(true)
                .append(true)
                .open(&part_path)
                .await
        } else {
            OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(&part_path)
                .await
        }
        .map_err(|e| {
            SnapError::new(
                ErrorCode::FilesystemError,
                format!("No se pudo abrir archivo temporal .part: {e}"),
                false,
            )
        })?;

        let mut writer = BufWriter::with_capacity(STREAM_BUFFER_SIZE, raw_file);
        let mut downloaded = if resumed { existing_len } else { 0 };
        let started = Instant::now();
        let mut window_start = Instant::now();
        let mut window_bytes: u64 = 0;
        let mut speed_bps: u64 = 0;

        on_progress(downloaded, total_bytes, 0);

        let mut resp = resp;
        loop {
            let maybe_chunk = tokio::select! {
                biased;
                () = cancel_token.cancelled() => {
                    let _ = writer.flush().await;
                    return Err(SnapError::cancelled());
                }
                chunk_res = resp.chunk() => chunk_res.map_err(|e| {
                    SnapError::new(
                        ErrorCode::NetworkFailure,
                        format!("Corte de red durante el streaming: {e}"),
                        true,
                    )
                })?,
            };

            let Some(chunk) = maybe_chunk else {
                break;
            };

            writer.write_all(&chunk).await.map_err(|e| {
                SnapError::new(
                    ErrorCode::FilesystemError,
                    format!("Error de escritura en disco: {e}"),
                    false,
                )
            })?;

            let n = chunk.len() as u64;
            downloaded = downloaded.saturating_add(n);
            window_bytes = window_bytes.saturating_add(n);

            let elapsed_window = window_start.elapsed();
            if elapsed_window >= Duration::from_millis(100) {
                let secs = elapsed_window.as_secs_f64().max(0.001);
                speed_bps = (window_bytes as f64 / secs) as u64;
                on_progress(downloaded, total_bytes, speed_bps);
                window_start = Instant::now();
                window_bytes = 0;
            }
        }

        writer.flush().await.map_err(|e| {
            SnapError::new(
                ErrorCode::FilesystemError,
                format!("Error al vaciar búfer en disco: {e}"),
                false,
            )
        })?;
        drop(writer);

        let total_secs = started.elapsed().as_secs_f64().max(0.001);
        let final_speed = if speed_bps > 0 {
            speed_bps
        } else {
            (downloaded.saturating_sub(existing_len) as f64 / total_secs) as u64
        };
        on_progress(downloaded, total_bytes.or(Some(downloaded)), final_speed);

        if safe_final.exists() {
            let _ = tokio::fs::remove_file(&safe_final).await;
        }
        tokio::fs::rename(&part_path, &safe_final)
            .await
            .map_err(|e| {
                SnapError::new(
                    ErrorCode::FilesystemError,
                    format!("Error en renombrado atómico final: {e}"),
                    false,
                )
            })?;

        Ok(final_path.to_path_buf())
    }
}

fn parse_total_bytes(headers: &HeaderMap, existing_len: u64, resumed: bool) -> Option<u64> {
    if resumed
        && let Some(cr) = headers.get(CONTENT_RANGE).and_then(|v| v.to_str().ok())
        && let Some((_, total_str)) = cr.split_once('/')
        && let Ok(total) = total_str.trim().parse::<u64>()
    {
        return Some(total);
    }
    let _ = headers.get(ACCEPT_RANGES);
    headers
        .get(CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
        .map(|len| {
            if resumed {
                existing_len.saturating_add(len)
            } else {
                len
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn resumes_interrupted_part_download_and_renames_atomically() {
        let server = MockServer::start().await;
        let payload_part1 = b"HELLO_SNAPVAULT_";
        let payload_part2 = b"RESUMED_STREAM_OK!";
        let total_len = payload_part1.len() + payload_part2.len();

        let tmp_dir = std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(".cache_test_http");
        let _ = tokio::fs::create_dir_all(&tmp_dir).await;
        let final_file = tmp_dir.join("video_test.mp4");
        let part_file = tmp_dir.join("video_test.mp4.part");
        let _ = tokio::fs::remove_file(&final_file).await;

        // Simular corte previo dejando los primeros 16 bytes en .part
        tokio::fs::write(&part_file, payload_part1)
            .await
            .unwrap_or_else(|e| panic!("{e}"));

        Mock::given(method("GET"))
            .and(path("/media.mp4"))
            .and(header(
                "range",
                format!("bytes={}-", payload_part1.len()).as_str(),
            ))
            .respond_with(
                ResponseTemplate::new(206)
                    .insert_header(
                        "Content-Range",
                        format!(
                            "bytes {}-{}/{total_len}",
                            payload_part1.len(),
                            total_len - 1
                        )
                        .as_str(),
                    )
                    .set_body_bytes(payload_part2.as_slice()),
            )
            .mount(&server)
            .await;

        let dl = HttpRangeDownloader::new().unwrap_or_else(|e| panic!("{e}"));
        let token = CancellationToken::new();
        let url = format!("{}/media.mp4", server.uri());

        let out = dl
            .download_to_path(&url, &[], &final_file, &token, Box::new(|_, _, _| {}))
            .await
            .unwrap_or_else(|e| panic!("{e}"));

        assert_eq!(out, final_file);
        assert!(
            !part_file.exists(),
            "El archivo .part debe desaparecer tras el rename atómico"
        );
        let bytes = tokio::fs::read(&final_file)
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(bytes, b"HELLO_SNAPVAULT_RESUMED_STREAM_OK!");

        let _ = tokio::fs::remove_dir_all(&tmp_dir).await;
    }

    #[tokio::test]
    async fn handles_429_and_403_errors_properly() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/ratelimited.mp4"))
            .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "7"))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/forbidden.mp4"))
            .respond_with(ResponseTemplate::new(403))
            .mount(&server)
            .await;

        let tmp_dir = std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(".cache_test_http_err");
        let _ = tokio::fs::create_dir_all(&tmp_dir).await;
        let dl = HttpRangeDownloader::new().unwrap_or_else(|e| panic!("{e}"));
        let token = CancellationToken::new();

        let Ok(_) = dl
            .download_to_path(
                &format!("{}/ratelimited.mp4", server.uri()),
                &[],
                &tmp_dir.join("a.mp4"),
                &token,
                Box::new(|_, _, _| {}),
            )
            .await
        else {
            // Verificar rama de error 429
            let res429 = dl
                .download_to_path(
                    &format!("{}/ratelimited.mp4", server.uri()),
                    &[],
                    &tmp_dir.join("a2.mp4"),
                    &token,
                    Box::new(|_, _, _| {}),
                )
                .await;
            assert!(
                matches!(res429, Err(ref e) if e.code == ErrorCode::RateLimited && e.retryable)
            );

            let res403 = dl
                .download_to_path(
                    &format!("{}/forbidden.mp4", server.uri()),
                    &[],
                    &tmp_dir.join("b.mp4"),
                    &token,
                    Box::new(|_, _, _| {}),
                )
                .await;
            assert!(
                matches!(res403, Err(ref e) if e.code == ErrorCode::HttpForbidden && !e.retryable)
            );

            let _ = tokio::fs::remove_dir_all(&tmp_dir).await;
            return;
        };
        panic!("Debe fallar con 429");
    }
}
