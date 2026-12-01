use std::path::Path;
use std::sync::Mutex;

use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, params};
use snapvault_core::{
    AppSettings, CookieConfig, DownloadJob, EngineKind, ErrorCode, JobRepository, JobStatus,
    Platform, Result, SettingsRepository, SnapError,
};
use uuid::Uuid;

pub struct SqliteStore {
    conn: Mutex<Connection>,
    default_downloads_dir: String,
}

impl SqliteStore {
    pub fn open(db_path: &Path, default_downloads_dir: &Path) -> Result<Self> {
        let conn = Connection::open(db_path).map_err(|e| {
            SnapError::new(
                ErrorCode::StorageError,
                format!("No se pudo abrir la base de datos SQLite: {e}"),
                false,
            )
        })?;

        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;
             PRAGMA temp_store = MEMORY;
             PRAGMA cache_size = -512;
             PRAGMA busy_timeout = 5000;

             CREATE TABLE IF NOT EXISTS jobs (
                 id TEXT PRIMARY KEY,
                 platform TEXT NOT NULL,
                 status TEXT NOT NULL,
                 priority INTEGER NOT NULL,
                 title TEXT NOT NULL,
                 author TEXT NOT NULL,
                 source_url TEXT NOT NULL,
                 updated_at TEXT NOT NULL,
                 payload_json TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_jobs_status ON jobs(status, priority DESC, updated_at DESC);
             CREATE INDEX IF NOT EXISTS idx_jobs_platform ON jobs(platform, updated_at DESC);

             CREATE TABLE IF NOT EXISTS settings (
                 id INTEGER PRIMARY KEY CHECK (id = 1),
                 payload_json TEXT NOT NULL
             );

             CREATE TABLE IF NOT EXISTS engine_hashes (
                 kind TEXT PRIMARY KEY,
                 version TEXT NOT NULL,
                 sha256 TEXT NOT NULL,
                 updated_at TEXT NOT NULL
             );",
        )
        .map_err(|e| {
            SnapError::new(
                ErrorCode::StorageError,
                format!("Fallo al inicializar esquema SQLite WAL: {e}"),
                false,
            )
        })?;

        Ok(Self {
            conn: Mutex::new(conn),
            default_downloads_dir: default_downloads_dir.to_string_lossy().into_owned(),
        })
    }

    fn lock_conn(&self) -> Result<std::sync::MutexGuard<'_, Connection>> {
        self.conn.lock().map_err(|_| {
            SnapError::new(
                ErrorCode::StorageError,
                "Mutex de conexión SQLite envenenado.",
                false,
            )
        })
    }

    pub fn record_engine_hash(&self, kind: EngineKind, version: &str, sha256: &str) -> Result<()> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO engine_hashes (kind, version, sha256, updated_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(kind) DO UPDATE SET version = excluded.version, sha256 = excluded.sha256, updated_at = excluded.updated_at",
            params![kind.exe_name(), version, sha256, Utc::now().to_rfc3339()],
        )
        .map_err(|e| SnapError::new(ErrorCode::StorageError, format!("Error guardando hash sidecar: {e}"), false))?;
        Ok(())
    }

    pub fn get_engine_hash(&self, kind: EngineKind) -> Result<Option<(String, String)>> {
        let conn = self.lock_conn()?;
        conn.query_row(
            "SELECT version, sha256 FROM engine_hashes WHERE kind = ?1",
            params![kind.exe_name()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(|e| {
            SnapError::new(
                ErrorCode::StorageError,
                format!("Error leyendo hash sidecar: {e}"),
                false,
            )
        })
    }

    pub fn default_settings(&self) -> AppSettings {
        AppSettings {
            download_dir: self.default_downloads_dir.clone(),
            filename_template: "{platform}_{author}_{date}_{title}_{id}".to_string(),
            max_concurrent_downloads: 3,
            request_delay_ms: 600,
            clipboard_watcher_enabled: false,
            minimize_to_tray: true,
            start_with_windows: false,
            legal_notice_accepted: false,
            locale: Default::default(),
            theme_mode: Default::default(),
            accent_theme: Default::default(),
            cookies: CookieConfig::default(),
        }
    }
}

impl JobRepository for SqliteStore {
    fn upsert_job(&self, job: &DownloadJob) -> Result<()> {
        let json = serde_json::to_string(job).map_err(|e| {
            SnapError::new(
                ErrorCode::StorageError,
                format!("Error serializando job: {e}"),
                false,
            )
        })?;
        let status_str = serde_json::to_string(&job.status)
            .unwrap_or_else(|_| "\"queued\"".to_string())
            .trim_matches('"')
            .to_string();

        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO jobs (id, platform, status, priority, title, author, source_url, updated_at, payload_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(id) DO UPDATE SET
               status = excluded.status,
               priority = excluded.priority,
               title = excluded.title,
               updated_at = excluded.updated_at,
               payload_json = excluded.payload_json",
            params![
                job.id.to_string(),
                job.platform.as_str(),
                status_str,
                job.priority as i32,
                job.title,
                job.author,
                job.source_url,
                job.updated_at.to_rfc3339(),
                json,
            ],
        )
        .map_err(|e| SnapError::new(ErrorCode::StorageError, format!("Error en upsert_job: {e}"), false))?;
        Ok(())
    }

    fn update_status(
        &self,
        job_id: Uuid,
        status: JobStatus,
        downloaded_bytes: u64,
        total_bytes: Option<u64>,
        final_path: Option<&str>,
        error_message: Option<&str>,
    ) -> Result<()> {
        let Some(mut job) = self.get_job(job_id)? else {
            return Ok(());
        };
        job.status = status;
        job.downloaded_bytes = downloaded_bytes;
        if total_bytes.is_some() {
            job.total_bytes = total_bytes;
        }
        if let Some(fp) = final_path {
            job.final_path = Some(fp.to_string());
        }
        job.error_message = error_message.map(str::to_string);
        job.updated_at = Utc::now();
        self.upsert_job(&job)
    }

    fn get_job(&self, job_id: Uuid) -> Result<Option<DownloadJob>> {
        let conn = self.lock_conn()?;
        let raw: Option<String> = conn
            .query_row(
                "SELECT payload_json FROM jobs WHERE id = ?1",
                params![job_id.to_string()],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| {
                SnapError::new(
                    ErrorCode::StorageError,
                    format!("Error leyendo job: {e}"),
                    false,
                )
            })?;

        match raw {
            Some(s) => serde_json::from_str(&s).map(Some).map_err(|e| {
                SnapError::new(
                    ErrorCode::StorageError,
                    format!("JSON corrupto en job: {e}"),
                    false,
                )
            }),
            None => Ok(None),
        }
    }

    fn list_active_jobs(&self) -> Result<Vec<DownloadJob>> {
        let conn = self.lock_conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT payload_json FROM jobs
                 WHERE status IN ('queued', 'downloading', 'post_processing', 'paused')
                 ORDER BY priority DESC, updated_at ASC",
            )
            .map_err(|e| {
                SnapError::new(
                    ErrorCode::StorageError,
                    format!("Error preparando consulta: {e}"),
                    false,
                )
            })?;

        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| {
                SnapError::new(
                    ErrorCode::StorageError,
                    format!("Error listando cola: {e}"),
                    false,
                )
            })?;

        let mut out = Vec::new();
        for r in rows {
            let s =
                r.map_err(|e| SnapError::new(ErrorCode::StorageError, format!("{e}"), false))?;
            if let Ok(job) = serde_json::from_str::<DownloadJob>(&s) {
                out.push(job);
            }
        }
        Ok(out)
    }

    fn search_history(
        &self,
        query: Option<&str>,
        platform: Option<Platform>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<DownloadJob>> {
        let conn = self.lock_conn()?;
        let q_like = query
            .filter(|q| !q.trim().is_empty())
            .map(|q| format!("%{}%", q.trim()));
        let plat_str = platform.map(Platform::as_str);

        let mut stmt = conn
            .prepare(
                "SELECT payload_json FROM jobs
                 WHERE (?1 IS NULL OR platform = ?1)
                   AND (?2 IS NULL OR title LIKE ?2 OR author LIKE ?2 OR source_url LIKE ?2)
                 ORDER BY updated_at DESC
                 LIMIT ?3 OFFSET ?4",
            )
            .map_err(|e| {
                SnapError::new(
                    ErrorCode::StorageError,
                    format!("Error en búsqueda historial: {e}"),
                    false,
                )
            })?;

        let rows = stmt
            .query_map(
                params![plat_str, q_like, limit as i64, offset as i64],
                |row| row.get::<_, String>(0),
            )
            .map_err(|e| {
                SnapError::new(
                    ErrorCode::StorageError,
                    format!("Error ejecutando historial: {e}"),
                    false,
                )
            })?;

        let mut out = Vec::new();
        for r in rows {
            let s =
                r.map_err(|e| SnapError::new(ErrorCode::StorageError, format!("{e}"), false))?;
            if let Ok(job) = serde_json::from_str::<DownloadJob>(&s) {
                out.push(job);
            }
        }
        Ok(out)
    }

    fn delete_job(&self, job_id: Uuid) -> Result<()> {
        let conn = self.lock_conn()?;
        conn.execute(
            "DELETE FROM jobs WHERE id = ?1",
            params![job_id.to_string()],
        )
        .map_err(|e| {
            SnapError::new(
                ErrorCode::StorageError,
                format!("Error eliminando job: {e}"),
                false,
            )
        })?;
        Ok(())
    }

    fn clear_completed_history(&self) -> Result<usize> {
        let conn = self.lock_conn()?;
        conn.execute(
            "DELETE FROM jobs WHERE status IN ('completed', 'cancelled', 'failed')",
            [],
        )
        .map_err(|e| {
            SnapError::new(
                ErrorCode::StorageError,
                format!("Error limpiando historial: {e}"),
                false,
            )
        })
    }
}

impl SettingsRepository for SqliteStore {
    fn load_settings(&self) -> Result<AppSettings> {
        let conn = self.lock_conn()?;
        let raw: Option<String> = conn
            .query_row("SELECT payload_json FROM settings WHERE id = 1", [], |r| {
                r.get(0)
            })
            .optional()
            .map_err(|e| {
                SnapError::new(
                    ErrorCode::StorageError,
                    format!("Error leyendo ajustes: {e}"),
                    false,
                )
            })?;

        match raw {
            Some(s) => serde_json::from_str(&s).map_err(|e| {
                SnapError::new(
                    ErrorCode::StorageError,
                    format!("Ajustes corruptos: {e}"),
                    false,
                )
            }),
            None => Ok(self.default_settings()),
        }
    }

    fn save_settings(&self, settings: &AppSettings) -> Result<()> {
        let json = serde_json::to_string(settings).map_err(|e| {
            SnapError::new(
                ErrorCode::StorageError,
                format!("Error serializando ajustes: {e}"),
                false,
            )
        })?;
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO settings (id, payload_json) VALUES (1, ?1)
             ON CONFLICT(id) DO UPDATE SET payload_json = excluded.payload_json",
            params![json],
        )
        .map_err(|e| {
            SnapError::new(
                ErrorCode::StorageError,
                format!("Error guardando ajustes: {e}"),
                false,
            )
        })?;
        Ok(())
    }
}
