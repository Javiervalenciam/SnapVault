# Matriz de Calidad y Testing (QA) — SnapVault

## 1. Cobertura Automatizada por Capa

| Suite | Herramienta | Alcance Verificado |
|---|---|---|
| **Router de URLs (`snapvault-core`)** | `cargo test` | X (`x.com`, `twitter.com`, `fxtwitter`, `vxtwitter`, fotos, vídeos, hilos), Instagram (`/p/`, `/reel/`, `/stories/`, `/stories/highlights/`), TikTok (`/@user/video/`, `/@user/photo/` slideshows, `vm.tiktok.com`), Facebook (`fb.watch`, `/reel/`, `/share/p/`) y extracción multi-línea. |
| **Sanitizador Windows + Anti-SSRF (`snapvault-core`)** | `cargo test` + `proptest 1.12.0` | Nombres reservados (`CON`, `PRN`, `AUX`, `NUL`, `COM1..9`, `LPT1..9`), caracteres prohibidos Win32, puntos/espacios finales, *path traversal*, bloqueo de `http://`, `file://`, `localhost` e IPs RFC1918. |
| **Parseadores de Extractores (`snapvault-providers`)** | `cargo test` | Salidas JSON de `yt-dlp --dump-single-json` (detección automática de GIFs MP4 de X sin pista de audio) y `gallery-dl -j` (carruseles y slideshows de TikTok). |
| **Motor Streaming HTTP Range y Cola (`snapvault-infra` / `snapvault-engine`)** | `cargo test` + `wiremock 0.6.5` | Escritura en `.part` con búfer de 128 KB, reanudación `206 Partial Content` tras corte de red, renombrado atómico, manejo de `429 Retry-After` y `403 Forbidden`, persistencia SQLite WAL y cifrado real con Windows DPAPI. |
| **Lógica y Formateadores UI (`ui/`)** | `vitest 5.1.0` + `svelte-check 4.7.8` | Tipado estricto TypeScript `6.0.3`, formateo tabular de velocidades/tamaños/ETA y etiquetas bilingües `es`/`en`. |
| **Flujo E2E de Escritorio (`ui/e2e/`)** | `WebdriverIO 10.2.0` + `tauri-driver` | Arranque de ventana nativa, aceptación de aviso legal, pegado de enlace, navegación a Historial y Ajustes, y cambio de paleta OKLCH / idioma. |

---

## 2. Matriz de Pruebas Funcionales por Plataforma y Tipo de Publicación

| Plataforma | Publicación Simple | Carrusel / Álbum | Reel / Short | Historia / Destacada | GIF (-> MP4 / GIF / WebP) | Slideshow Fotos | Hilo Multimedia |
|---|---|---|---|---|---|---|---|
| **X (Twitter)** | Soportado (`yt-dlp`) | Soportado (`gallery-dl` + fallback) | Vídeo vertical (`yt-dlp`) | N/A | Soportado + conversión FFmpeg | N/A | Soportado (`gallery-dl`) |
| **Instagram** | Soportado (`gallery-dl`/`yt-dlp`) | Soportado (`gallery-dl`) | Soportado (`yt-dlp`) | Soportado con cookies DPAPI | N/A | N/A | N/A |
| **Facebook** | Soportado (`yt-dlp` / `fb.watch`) | Soportado (`gallery-dl`) | Soportado (`yt-dlp`) | Soportado con cookies DPAPI | N/A | N/A | N/A |
| **TikTok** | Soportado (`yt-dlp`) | Soportado (`gallery-dl`) | Soportado (`yt-dlp` / `vm.tiktok.com`) | Soportado con cookies | N/A | Soportado (`gallery-dl` + fallback) | N/A |
