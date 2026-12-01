# ADR-0004: Motores Sidecar Aislados, Enrutador con Fallback y Cookies Cifradas con DPAPI

- **Estado**: Aceptado
- **Fecha**: 2026-11-17

## Contexto
Las plataformas **X (Twitter), Instagram, Facebook y TikTok** cambian con frecuencia sus endpoints internos. Mantener scrapers propios en Rust puro degradaría la fiabilidad en cuestión de días, mientras que empaquetar motores dentro del instalador superaría el límite de `< 10 MB`.

## Decisión
1. **Gestor de Motores Sidecar Externos (bajo demanda)**:
   - Se descargan y actualizan bajo demanda en `%LOCALAPPDATA%\SnapVault\engines\` (o carpeta local en modo portable):
     - `yt-dlp.exe` (`2026.10.26`, fuente oficial GitHub `yt-dlp/yt-dlp`, licencia **Unlicense**).
     - `gallery-dl.exe` (`v1.32.20`, fuente oficial primaria **Codeberg** `codeberg.org/mikf/gallery-dl` y respaldo GitHub `mikf/gallery-dl`, licencia **GPL-2.0**).
     - `ffmpeg.exe` (`9.0.2`, builds oficiales Windows `GyanD/codexffmpeg` / `BtbN/FFmpeg-Builds`, licencia **LGPL/GPL**).
   - **Aislamiento de licencias**: Los tres motores son ejecutables independientes invocados mediante interfaz de línea de comandos (`tokio::process::Command`) y comunicación por pipes JSON (`--dump-json` / `-j`), sin enlace estático ni dinámico con el binario de SnapVault.
   - **Verificación de integridad**: Se valida el hash **SHA-256** del binario al descargarlo y antes de cada ejecución en producción.
2. **Enrutador de URLs + Fallback Automático**:
   - Expresiones regulares precompiladas (`LazyLock<Regex>`) detectan plataforma y `PostKind`:
     - Vídeo único / Reel / Short / GIF MP4 de X → motor primario `yt-dlp`, fallback `gallery-dl`.
     - Imagen / Carrusel / Slideshow de TikTok / Historias / Hilos de X → motor primario `gallery-dl`, fallback `yt-dlp`.
   - Conversión post-descarga con `FFmpeg`: unión de pistas DASH/HLS de vídeo+audio sin recodificar (`-c copy`) y conversión opcional de MP4 ("GIF" de X) a **GIF optimizado con paleta** o **WebP animado** sin pérdidas perceptibles.
3. **Autenticación Legítima y DPAPI**:
   - Soporte opcional para `--cookies-from-browser` (`edge`, `chrome`, `firefox`) o importación de `cookies.txt`.
   - El contenido de `cookies.txt` se guarda cifrado en SQLite/disco mediante **Windows DPAPI** (`CryptProtectData` con `CRYPTPROTECT_UI_FORBIDDEN`), descifrándose únicamente en memoria/pipe temporal efímero durante la extracción autenticada.
4. **Protección Anti-Bloqueo**:
   - Rate-limiter por dominio con pausa base + jitter configurable entre extracciones consecutivas.
