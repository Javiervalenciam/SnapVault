use std::path::Path;

use tracing_appender::non_blocking::{NonBlockingBuilder, WorkerGuard};
use tracing_subscriber::EnvFilter;

/// Inicializa `tracing` con rotación diaria en `logs/snapvault.log`, nivel `INFO` por defecto
/// y búfer acotado a 256 líneas (~6 KB en lugar de los 128.000 slots por defecto) para mínimo uso de RAM.
pub fn init_logging(logs_dir: &Path) -> WorkerGuard {
    let file_appender = tracing_appender::rolling::daily(logs_dir, "snapvault.log");
    let (non_blocking, guard) = NonBlockingBuilder::default()
        .buffered_lines_limit(256)
        .lossy(true)
        .finish(file_appender);

    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,snapvault=info"));

    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(non_blocking)
        .with_ansi(false)
        .with_target(true)
        .try_init();

    guard
}
