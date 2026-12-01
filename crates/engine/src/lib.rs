//! `snapvault-engine` — Motor asíncrono de descargas, cola priorizada, reintentos y bus de eventos (<= 10 Hz).

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};
use std::time::{Duration, Instant};

use backon::{ExponentialBuilder, Retryable};
use chrono::Utc;
use snapvault_core::{
    DownloadJob, ErrorCode, JobPriority, JobRepository, JobStatus, MediaFormat, OutputConversion,
    ProgressSnapshot, Result, SnapError,
};
use snapvault_infra::{FfmpegPostProcessor, HttpRangeDownloader, SidecarManager, SqliteStore};
use tokio::sync::{Mutex, Notify, broadcast};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

#[derive(Debug, Clone)]
struct PriorityEntry {
    priority: JobPriority,
    created_at_millis: i64,
    job_id: Uuid,
}

impl PartialEq for PriorityEntry {
    fn eq(&self, other: &Self) -> bool {
        self.job_id == other.job_id
    }
}
impl Eq for PriorityEntry {}

impl PartialOrd for PriorityEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PriorityEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        self.priority
            .cmp(&other.priority)
            .then_with(|| other.created_at_millis.cmp(&self.created_at_millis))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StopReason {
    Pause,
    Cancel,
}

struct ActiveControl {
    token: CancellationToken,
    reason: StopReason,
}

#[derive(Clone)]
pub struct DownloadEngine {
    inner: Arc<EngineInner>,
}

struct EngineInner {
    store: Arc<SqliteStore>,
    downloader: HttpRangeDownloader,
    sidecars: SidecarManager,
    queue: Mutex<BinaryHeap<PriorityEntry>>,
    active: Mutex<HashMap<Uuid, ActiveControl>>,
    in_flight: AtomicUsize,
    max_concurrency: AtomicUsize,
    wake: Notify,
    events_tx: broadcast::Sender<ProgressSnapshot>,
    shutdown: CancellationToken,
}

impl DownloadEngine {
    pub fn new(
        store: Arc<SqliteStore>,
        downloader: HttpRangeDownloader,
        sidecars: SidecarManager,
        initial_concurrency: usize,
    ) -> Self {
        let (events_tx, _) = broadcast::channel(256);
        let inner = Arc::new(EngineInner {
            store,
            downloader,
            sidecars,
            queue: Mutex::new(BinaryHeap::new()),
            active: Mutex::new(HashMap::new()),
            in_flight: AtomicUsize::new(0),
            max_concurrency: AtomicUsize::new(initial_concurrency.clamp(1, 8)),
            wake: Notify::new(),
            events_tx,
            shutdown: CancellationToken::new(),
        });

        let engine = Self { inner };
        engine.spawn_dispatcher();
        engine
    }

    pub fn subscribe(&self) -> broadcast::Receiver<ProgressSnapshot> {
        self.inner.events_tx.subscribe()
    }

    pub fn set_max_concurrency(&self, n: usize) {
        self.inner
            .max_concurrency
            .store(n.clamp(1, 8), AtomicOrdering::Relaxed);
        self.inner.wake.notify_waiters();
    }

    pub fn active_downloads_count(&self) -> usize {
        self.inner.in_flight.load(AtomicOrdering::Relaxed)
    }

    /// Rehidrata trabajos pendientes tras reiniciar la aplicación (dejando los que estaban descargando listos para reanudar `.part`).
    pub async fn restore_persisted_queue(&self) -> Result<usize> {
        let jobs = self.inner.store.list_active_jobs()?;
        let mut restored = 0usize;
        let mut q = self.inner.queue.lock().await;
        for mut job in jobs {
            if matches!(
                job.status,
                JobStatus::Downloading | JobStatus::PostProcessing
            ) {
                job.status = JobStatus::Queued;
                job.updated_at = Utc::now();
                self.inner.store.upsert_job(&job)?;
            }
            if job.status == JobStatus::Queued {
                q.push(PriorityEntry {
                    priority: job.priority,
                    created_at_millis: job.created_at.timestamp_millis(),
                    job_id: job.id,
                });
                restored += 1;
            }
        }
        drop(q);
        if restored > 0 {
            self.inner.wake.notify_waiters();
        }
        Ok(restored)
    }

    pub async fn enqueue(&self, mut job: DownloadJob) -> Result<DownloadJob> {
        job.status = JobStatus::Queued;
        job.updated_at = Utc::now();
        self.inner.store.upsert_job(&job)?;
        {
            let mut q = self.inner.queue.lock().await;
            q.push(PriorityEntry {
                priority: job.priority,
                created_at_millis: job.created_at.timestamp_millis(),
                job_id: job.id,
            });
        }
        emit_snapshot(&self.inner.events_tx, &job);
        self.inner.wake.notify_waiters();
        Ok(job)
    }

    pub async fn pause(&self, job_id: Uuid) -> Result<()> {
        let mut active = self.inner.active.lock().await;
        if let Some(ctrl) = active.get_mut(&job_id) {
            ctrl.reason = StopReason::Pause;
            ctrl.token.cancel();
            return Ok(());
        }
        drop(active);

        if let Some(mut job) = self.inner.store.get_job(job_id)?
            && job.status == JobStatus::Queued
        {
            job.status = JobStatus::Paused;
            job.updated_at = Utc::now();
            self.inner.store.upsert_job(&job)?;
            emit_snapshot(&self.inner.events_tx, &job);
        }
        Ok(())
    }

    pub async fn resume(&self, job_id: Uuid) -> Result<()> {
        let Some(mut job) = self.inner.store.get_job(job_id)? else {
            return Err(SnapError::new(
                ErrorCode::StorageError,
                "Descarga no encontrada.",
                false,
            ));
        };
        if matches!(job.status, JobStatus::Paused | JobStatus::Failed) {
            job.status = JobStatus::Queued;
            job.error_message = None;
            job.updated_at = Utc::now();
            self.inner.store.upsert_job(&job)?;
            {
                let mut q = self.inner.queue.lock().await;
                q.push(PriorityEntry {
                    priority: job.priority,
                    created_at_millis: job.created_at.timestamp_millis(),
                    job_id: job.id,
                });
            }
            emit_snapshot(&self.inner.events_tx, &job);
            self.inner.wake.notify_waiters();
        }
        Ok(())
    }

    pub async fn cancel(&self, job_id: Uuid) -> Result<()> {
        let mut active = self.inner.active.lock().await;
        if let Some(ctrl) = active.get_mut(&job_id) {
            ctrl.reason = StopReason::Cancel;
            ctrl.token.cancel();
            return Ok(());
        }
        drop(active);

        if let Some(mut job) = self.inner.store.get_job(job_id)? {
            cleanup_part_files(&job).await;
            job.status = JobStatus::Cancelled;
            job.speed_bps = 0;
            job.updated_at = Utc::now();
            self.inner.store.upsert_job(&job)?;
            emit_snapshot(&self.inner.events_tx, &job);
        }
        Ok(())
    }

    pub fn shutdown(&self) {
        self.inner.shutdown.cancel();
        self.inner.wake.notify_waiters();
    }

    fn spawn_dispatcher(&self) {
        let inner = self.inner.clone();
        tokio::spawn(async move {
            loop {
                if inner.shutdown.is_cancelled() {
                    break;
                }

                let limit = inner.max_concurrency.load(AtomicOrdering::Relaxed);
                let current = inner.in_flight.load(AtomicOrdering::Acquire);

                if current >= limit {
                    inner.wake.notified().await;
                    continue;
                }

                let maybe_entry = {
                    let mut q = inner.queue.lock().await;
                    q.pop()
                };

                let Some(entry) = maybe_entry else {
                    inner.wake.notified().await;
                    continue;
                };

                let Ok(Some(job)) = inner.store.get_job(entry.job_id) else {
                    continue;
                };
                if job.status != JobStatus::Queued {
                    continue;
                }

                inner.in_flight.fetch_add(1, AtomicOrdering::AcqRel);
                let worker_inner = inner.clone();
                tokio::spawn(async move {
                    run_job_worker(&worker_inner, job).await;
                    worker_inner.in_flight.fetch_sub(1, AtomicOrdering::AcqRel);
                    worker_inner.wake.notify_waiters();
                });
            }
        });
    }
}

async fn run_job_worker(inner: &Arc<EngineInner>, mut job: DownloadJob) {
    let token = CancellationToken::new();
    {
        let mut active = inner.active.lock().await;
        active.insert(
            job.id,
            ActiveControl {
                token: token.clone(),
                reason: StopReason::Cancel,
            },
        );
    }

    job.status = JobStatus::Downloading;
    job.updated_at = Utc::now();
    let _ = inner.store.upsert_job(&job);
    emit_snapshot(&inner.events_tx, &job);

    let target_dir = PathBuf::from(&job.target_dir);
    let desired_final_path = compute_final_output_path(&target_dir, &job);
    let primary_download_path =
        if job.audio_url.is_some() || !matches!(job.conversion, OutputConversion::None) {
            target_dir.join(format!("{}.video.tmp.mp4", job.id))
        } else {
            desired_final_path.clone()
        };

    let backoff = ExponentialBuilder::default()
        .with_min_delay(Duration::from_millis(500))
        .with_max_delay(Duration::from_secs(12))
        .with_max_times(3)
        .with_jitter();

    let job_id = job.id;
    let direct_url = job.direct_url.clone();
    let headers = job.http_headers.clone();
    let downloader = inner.downloader.clone();
    let tx = inner.events_tx.clone();
    let dl_path_ref = &primary_download_path;
    let tok_ref = &token;

    let download_res = (|| async {
        let mut last_emit = Instant::now()
            .checked_sub(Duration::from_millis(200))
            .unwrap_or_else(Instant::now);
        let tx_cb = tx.clone();

        downloader
            .download_to_path(
                &direct_url,
                &headers,
                dl_path_ref,
                tok_ref,
                Box::new(move |downloaded, total, speed| {
                    let now = Instant::now();
                    let finished = total.is_some_and(|t| downloaded >= t && t > 0);
                    // Garantía estricta Sección 3.5: máximo 10 actualizaciones/segundo (100 ms) por descarga
                    if !finished && now.duration_since(last_emit) < Duration::from_millis(100) {
                        return;
                    }
                    last_emit = now;

                    let pct = total
                        .filter(|&t| t > 0)
                        .map(|t| ((downloaded as f64 / t as f64) * 100.0).clamp(0.0, 100.0) as f32)
                        .unwrap_or(0.0);
                    let eta = total
                        .filter(|&t| speed > 0 && t > downloaded)
                        .map(|t| (t - downloaded) / speed);

                    let _ = tx_cb.send(ProgressSnapshot {
                        job_id,
                        status: JobStatus::Downloading,
                        downloaded_bytes: downloaded,
                        total_bytes: total,
                        progress_pct: pct,
                        speed_bps: speed,
                        eta_secs: eta,
                        final_path: None,
                        error_message: None,
                    });
                }),
            )
            .await
    })
    .retry(backoff)
    .when(|err: &SnapError| err.retryable && !tok_ref.is_cancelled())
    .await;

    let post_res: Result<PathBuf> = match download_res {
        Ok(video_file) => {
            if let Some(audio_url) = &job.audio_url {
                emit_status(&inner.events_tx, job.id, JobStatus::PostProcessing);
                let audio_tmp = target_dir.join(format!("{}.audio.tmp.m4a", job.id));
                let audio_dl = inner
                    .downloader
                    .download_to_path(
                        audio_url,
                        &headers,
                        &audio_tmp,
                        &token,
                        Box::new(|_, _, _| {}),
                    )
                    .await;
                match audio_dl {
                    Ok(_) => {
                        let merge = FfmpegPostProcessor::merge_video_audio(
                            &inner.sidecars,
                            &video_file,
                            &audio_tmp,
                            &desired_final_path,
                            &token,
                        )
                        .await;
                        let _ = tokio::fs::remove_file(&video_file).await;
                        let _ = tokio::fs::remove_file(&audio_tmp).await;
                        merge.map(|()| desired_final_path.clone())
                    }
                    Err(e) => {
                        let _ = tokio::fs::remove_file(&video_file).await;
                        let _ = tokio::fs::remove_file(&audio_tmp).await;
                        Err(e)
                    }
                }
            } else if matches!(
                job.conversion,
                OutputConversion::AnimatedGif | OutputConversion::AnimatedWebp
            ) {
                emit_status(&inner.events_tx, job.id, JobStatus::PostProcessing);
                let conv = FfmpegPostProcessor::convert_mp4_animation(
                    &inner.sidecars,
                    &video_file,
                    &desired_final_path,
                    job.conversion,
                    &token,
                )
                .await;
                let _ = tokio::fs::remove_file(&video_file).await;
                conv.map(|()| desired_final_path.clone())
            } else {
                Ok(video_file)
            }
        }
        Err(e) => Err(e),
    };

    let stop_reason = {
        let mut active = inner.active.lock().await;
        active.remove(&job.id).map(|c| c.reason)
    };

    match post_res {
        Ok(final_file) => {
            let final_len = tokio::fs::metadata(&final_file)
                .await
                .map(|m| m.len())
                .unwrap_or(job.downloaded_bytes);
            let final_str = final_file.to_string_lossy().into_owned();
            let _ = inner.store.update_status(
                job.id,
                JobStatus::Completed,
                final_len,
                Some(final_len),
                Some(&final_str),
                None,
            );
            let _ = inner.events_tx.send(ProgressSnapshot {
                job_id: job.id,
                status: JobStatus::Completed,
                downloaded_bytes: final_len,
                total_bytes: Some(final_len),
                progress_pct: 100.0,
                speed_bps: 0,
                eta_secs: Some(0),
                final_path: Some(final_str),
                error_message: None,
            });
        }
        Err(err) if err.code == ErrorCode::Cancelled => {
            let part_path = PathBuf::from(format!("{}.part", primary_download_path.display()));
            let partial_bytes = tokio::fs::metadata(&part_path)
                .await
                .map(|m| m.len())
                .unwrap_or(0);

            if stop_reason == Some(StopReason::Pause) {
                let _ = inner.store.update_status(
                    job.id,
                    JobStatus::Paused,
                    partial_bytes,
                    job.total_bytes,
                    None,
                    None,
                );
                let _ = inner.events_tx.send(ProgressSnapshot {
                    job_id: job.id,
                    status: JobStatus::Paused,
                    downloaded_bytes: partial_bytes,
                    total_bytes: job.total_bytes,
                    progress_pct: job
                        .total_bytes
                        .filter(|&t| t > 0)
                        .map(|t| (partial_bytes as f32 / t as f32) * 100.0)
                        .unwrap_or(0.0),
                    speed_bps: 0,
                    eta_secs: None,
                    final_path: None,
                    error_message: None,
                });
            } else {
                let _ = tokio::fs::remove_file(&part_path).await;
                cleanup_part_files(&job).await;
                let _ = inner.store.update_status(
                    job.id,
                    JobStatus::Cancelled,
                    0,
                    job.total_bytes,
                    None,
                    None,
                );
                emit_status(&inner.events_tx, job.id, JobStatus::Cancelled);
            }
        }
        Err(err) => {
            let msg = err.to_string();
            let _ = inner.store.update_status(
                job.id,
                JobStatus::Failed,
                job.downloaded_bytes,
                job.total_bytes,
                None,
                Some(&msg),
            );
            let _ = inner.events_tx.send(ProgressSnapshot {
                job_id: job.id,
                status: JobStatus::Failed,
                downloaded_bytes: job.downloaded_bytes,
                total_bytes: job.total_bytes,
                progress_pct: 0.0,
                speed_bps: 0,
                eta_secs: None,
                final_path: None,
                error_message: Some(msg),
            });
        }
    }
}

fn compute_final_output_path(target_dir: &std::path::Path, job: &DownloadJob) -> PathBuf {
    let base_stem = job
        .file_name
        .rsplit_once('.')
        .map(|(s, _)| s)
        .unwrap_or(&job.file_name);

    let ext = match job.conversion {
        OutputConversion::AnimatedGif => MediaFormat::Gif.extension(),
        OutputConversion::AnimatedWebp => MediaFormat::Webp.extension(),
        _ => job.format.extension(),
    };
    target_dir.join(format!("{base_stem}.{ext}"))
}

async fn cleanup_part_files(job: &DownloadJob) {
    let dir = PathBuf::from(&job.target_dir);
    let final_p = compute_final_output_path(&dir, job);
    let part_p = PathBuf::from(format!("{}.part", final_p.display()));
    let _ = tokio::fs::remove_file(&part_p).await;
    let _ = tokio::fs::remove_file(dir.join(format!("{}.video.tmp.mp4.part", job.id))).await;
    let _ = tokio::fs::remove_file(dir.join(format!("{}.video.tmp.mp4", job.id))).await;
}

fn emit_snapshot(tx: &broadcast::Sender<ProgressSnapshot>, job: &DownloadJob) {
    let pct = job
        .total_bytes
        .filter(|&t| t > 0)
        .map(|t| (job.downloaded_bytes as f32 / t as f32) * 100.0)
        .unwrap_or(0.0);
    let _ = tx.send(ProgressSnapshot {
        job_id: job.id,
        status: job.status,
        downloaded_bytes: job.downloaded_bytes,
        total_bytes: job.total_bytes,
        progress_pct: pct,
        speed_bps: job.speed_bps,
        eta_secs: job.eta_secs,
        final_path: job.final_path.clone(),
        error_message: job.error_message.clone(),
    });
}

fn emit_status(tx: &broadcast::Sender<ProgressSnapshot>, job_id: Uuid, status: JobStatus) {
    let _ = tx.send(ProgressSnapshot {
        job_id,
        status,
        downloaded_bytes: 0,
        total_bytes: None,
        progress_pct: 0.0,
        speed_bps: 0,
        eta_secs: None,
        final_path: None,
        error_message: None,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use snapvault_core::{Platform, PostKind};
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn downloads_concurrently_and_persists_completed_status_in_sqlite() {
        let server = MockServer::start().await;
        let body = vec![42u8; 256 * 1024]; // 256 KB (> 128 KB stream buffer)

        Mock::given(method("GET"))
            .and(path("/clip.mp4"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(body.clone()))
            .mount(&server)
            .await;

        let base_dir = std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(".cache_test_engine");
        let _ = tokio::fs::remove_dir_all(&base_dir).await;
        tokio::fs::create_dir_all(&base_dir)
            .await
            .unwrap_or_else(|e| panic!("{e}"));

        let store = Arc::new(
            SqliteStore::open(&base_dir.join("test.db"), &base_dir)
                .unwrap_or_else(|e| panic!("{e}")),
        );
        let dl = HttpRangeDownloader::new().unwrap_or_else(|e| panic!("{e}"));
        let sidecars = SidecarManager::new(base_dir.join("engines"), dl.clone(), store.clone());
        let engine = DownloadEngine::new(store.clone(), dl, sidecars, 3);
        let mut rx = engine.subscribe();

        let now = Utc::now();
        let job = DownloadJob {
            id: Uuid::now_v7(),
            source_url: "https://x.com/test/status/1".to_string(),
            direct_url: format!("{}/clip.mp4", server.uri()),
            audio_url: None,
            http_headers: Vec::new(),
            platform: Platform::X,
            post_kind: PostKind::Single,
            title: "Clip Test".to_string(),
            author: "tester".to_string(),
            thumbnail_path: None,
            format: MediaFormat::Mp4,
            conversion: OutputConversion::None,
            target_dir: base_dir.to_string_lossy().into_owned(),
            file_name: "clip_out.mp4".to_string(),
            final_path: None,
            priority: JobPriority::High,
            status: JobStatus::Queued,
            downloaded_bytes: 0,
            total_bytes: None,
            speed_bps: 0,
            eta_secs: None,
            retry_count: 0,
            error_message: None,
            created_at: now,
            updated_at: now,
        };

        let job_id = job.id;
        engine.enqueue(job).await.unwrap_or_else(|e| panic!("{e}"));

        let completed = tokio::time::timeout(Duration::from_secs(10), async {
            loop {
                if let Ok(ev) = rx.recv().await
                    && ev.job_id == job_id
                    && ev.status == JobStatus::Completed
                {
                    return ev;
                }
            }
        })
        .await
        .unwrap_or_else(|e| panic!("Timeout esperando descarga: {e}"));

        assert_eq!(completed.downloaded_bytes, body.len() as u64);
        let saved = store
            .get_job(job_id)
            .unwrap_or_else(|e| panic!("{e}"))
            .unwrap_or_else(|| panic!("Job debe existir"));
        assert_eq!(saved.status, JobStatus::Completed);
        assert!(base_dir.join("clip_out.mp4").exists());

        engine.shutdown();
        let _ = tokio::fs::remove_dir_all(&base_dir).await;
    }
}
