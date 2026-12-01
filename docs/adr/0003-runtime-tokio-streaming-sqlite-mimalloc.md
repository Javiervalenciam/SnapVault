# ADR-0003: Runtime Tokio de 2 Workers, Streaming HTTP por Rangos, SQLite WAL y Mimalloc

- **Estado**: Aceptado
- **Fecha**: 2026-11-17

## Contexto
El proceso nativo Rust debe mantenerse por debajo de `25 MB` de RAM en reposo y `~0 %` de CPU cuando no hay actividad, soportando hasta `8` descargas simultáneas sin cargar archivos completos en memoria.

## Decisiones Técnicas
1. **Runtime `tokio 1.54.1` (`rt-multi-thread` con `worker_threads = 2`)**:
   - Frente a `current_thread`, 2 workers evitan cualquier micro-bloqueo entre el bucle IPC de Tauri y la escritura intensiva de chunks de red, consumiendo solo ~2 pilas de hilo en lugar de las 6–16 por defecto (ahorro de ~12–24 MB de reserva de pila).
2. **Cliente HTTP `reqwest 0.13.5` en streaming puro**:
   - Compilado con `default-features = false` y `rustls`, `http2`, `stream`, `gzip`, `brotli`, `zstd`, `json` (sin OpenSSL).
   - Búfer fijo reutilizable de `128 KB` (`131_072 bytes`): 8 descargas simultáneas consumen exactamente `1 MB` de búferes de transferencia.
   - Soporte de `Range: bytes=<offset>-` (HTTP `206 Partial Content`) sobre archivos temporales `<destino>.part` con `flush` y renombrado atómico al completar. Si el servidor responde `200 OK` ignorando el rango, se trunca `.part` de forma segura desde el byte 0.
3. **Reintentos con `backon 1.6.0`**:
   - Backoff exponencial con jitter aleatorio para errores transitorios de red, `5xx` y `429 Too Many Requests` (respetando cabecera `Retry-After`).
4. **Persistencia `rusqlite 0.43.0` (`bundled`) en modo WAL**:
   - Configuración: `PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA temp_store = MEMORY; PRAGMA cache_size = -2000;` (~2 MB máx. de caché de páginas SQLite).
5. **Allocator global `mimalloc 0.1.52`**:
   - Reduce la fragmentación de heap tras ráfagas de deserialización JSON (`serde_json 1.0.154`) de extractores multimedia y devuelve páginas al SO de forma agresiva.
