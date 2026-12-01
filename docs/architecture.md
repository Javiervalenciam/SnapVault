# Arquitectura de Solución — SnapVault (Windows 11)

> **Fecha de referencia**: 17/11/2026 | **Plataforma**: Windows 11 (`x86_64-pc-windows-msvc` y `aarch64-pc-windows-msvc`) | **Idioma base**: Español (`es`) + Inglés (`en`)

## 1. Visión y Principios Arquitectónicos

**SnapVault** es un descargador multimedia nativo, ultraligero y libre de fricción para Windows 11 que soporta **X (Twitter), Instagram, Facebook y TikTok** (publicaciones simples, carruseles, Reels/Shorts, historias/destacadas con sesión legítima, GIFs convertibles a GIF/WebP, slideshows e hilos).

La solución sigue una **Arquitectura Hexagonal (Puertos y Adaptadores)** combinada con el diseño de **módulos profundos** (*deep modules*):
- **Núcleo puro (`snapvault-core`)**: Modelos de dominio inmutables, validación de URLs/rutas Windows, enrutador declarativo y puertos (`MediaProvider`, `QueueStore`, `SecretStore`) con cero dependencias de UI, red o base de datos.
- **Infraestructura aislada (`snapvault-infra`)**: Cliente HTTP/2 en streaming por rangos (`reqwest 0.13.5` + `rustls`), persistencia SQLite en modo WAL (`rusqlite 0.43.0`), cifrado local de cookies con Windows DPAPI (`windows-sys 0.61.2`), caché en disco de miniaturas y gestor de motores sidecar con verificación criptográfica SHA-256 (`sha2 0.11.1`).
- **Proveedores (`snapvault-providers`)**: Adaptadores por plataforma sobre `yt-dlp 2026.10.26` y `gallery-dl v1.32.20` con fallback cruzado automático y conversión/unión mediante `FFmpeg 9.0.2`.
- **Motor de orquestación (`snapvault-engine`)**: Cola priorizada, semáforo dinámico de `1..=8` descargas concurrentes (por defecto `3`), pausa/reanudación, cancelación cooperativa (`CancellationToken`), reintentos con backoff exponencial y jitter (`backon 1.6.0`), y emisor de eventos con *throttling* a máximo **10 Hz por tarea**.
- **Shell nativo (`snapvault-app` / `src-tauri`) + UI (`ui/`)**: Tauri `2.12.6` con efecto Mica nativo (`window-vibrancy 0.8.1`), bandeja del sistema, instancia única y frontend reactivo en **Svelte `5.57.3` (Runes) + Tailwind CSS `4.3.5` + TypeScript `7.0.2`**.

---

## 2. Diagrama de Capas y Dependencias del Workspace

```mermaid
flowchart TD
    UI["ui (Svelte 5.57.3 + Tailwind 4.3.5 + TS 7.0.2)"]
    APP["snapvault-app (src-tauri / Tauri 2.12.6 + Mica + Tray)"]
    ENG["snapvault-engine (Cola priorizada, Concurrencia 1..8, Backoff, 10Hz Events)"]
    PROV["snapvault-providers (Adaptadores X, Instagram, Facebook, TikTok + Fallback)"]
    INFRA["snapvault-infra (HTTP Range Streaming, SQLite WAL, DPAPI, Sidecars SHA-256)"]
    CORE["snapvault-core (Dominio: MediaItem, DownloadJob, Platform, PostKind, URL Router)"]
    SIDECARS["Motores Externos (.exe aislados: yt-dlp, gallery-dl, ffmpeg)"]

    UI -->|"IPC Commands / Events (<= 10 Hz)"| APP
    APP --> ENG
    APP --> PROV
    APP --> INFRA
    APP --> CORE
    ENG --> PROV
    ENG --> INFRA
    ENG --> CORE
    PROV --> INFRA
    PROV --> CORE
    INFRA --> CORE
    PROV -.->|"JSON stdout / CLI args seguros"| SIDECARS
```

---

## 3. Flujo Principal de Extracción y Descarga

```mermaid
sequenceDiagram
    autonumber
    participant U as "Usuario"
    participant UI as "Frontend (Svelte 5 Runes)"
    participant App as "snapvault-app (Tauri IPC)"
    participant R as "UrlRouter (snapvault-core)"
    participant P as "MediaProvider (snapvault-providers)"
    participant E as "DownloadEngine (snapvault-engine)"
    participant I as "HttpStreamer + SQLite WAL (snapvault-infra)"

    U->>UI: Pega URL(s) (Ctrl+V o Drag & Drop)
    UI->>App: invoke("analyze_urls", urls)
    App->>R: classify_url(url)
    R-->>App: RouteMatch (Platform, PostKind, PrimaryEngine, FallbackEngine)
    App->>P: extract(url, AuthSession)
    P->>I: verify_sidecar_sha256() + spawn(primary_engine, "--dump-json")
    alt Motor primario falla
        P->>I: spawn(fallback_engine, "-j")
    end
    P-->>UI: MediaExtractionResult (Miniatura cacheada, Calidades, Elementos)
    U->>UI: Elige formato/calidad y pulsa Descargar (Ctrl+Enter)
    UI->>App: invoke("enqueue_downloads", request)
    App->>E: submit_job(DownloadJob)
    E->>I: INSERT job en SQLite (WAL)
    E->>I: stream_range_to_part(url, ".part", buf=128KB)
    loop Máximo 10 eventos/s por descarga
        E-->>UI: emit("download://progress", ProgressSnapshot)
    end
    opt Requiere mux AV o conversión GIF/WebP
        E->>I: run_ffmpeg_postprocess()
    end
    I->>I: atomic_rename(".part" -> archivo final sanitizado)
    E->>I: UPDATE historial SQLite (Completed)
    E-->>UI: emit("download://completed", JobSummary)
```

---

## 4. Modelo de Dominio (`snapvault-core`)

```mermaid
classDiagram
    class Platform {
        <<enumeration>>
        X
        Instagram
        Facebook
        TikTok
    }

    class PostKind {
        <<enumeration>>
        Single
        Carousel
        ReelShort
        Story
        StoryHighlight
        Gif
        Slideshow
        Thread
    }

    class MediaItem {
        +Uuid id
        +String remote_id
        +Platform platform
        +PostKind post_kind
        +String title
        +String author
        +Option~String~ thumbnail_url
        +Vec~MediaVariant~ variants
        +Option~f64~ duration_secs
    }

    class DownloadJob {
        +Uuid id
        +String source_url
        +Platform platform
        +PostKind post_kind
        +String title
        +JobStatus status
        +u8 priority
        +u64 downloaded_bytes
        +Option~u64~ total_bytes
        +String target_path
        +u32 retry_count
    }

    class MediaProvider {
        <<trait>>
        +platform() Platform
        +supports(url: Url) bool
        +extract(req: ExtractRequest) Result~Vec~MediaItem~~
    }

    DownloadJob --> Platform
    DownloadJob --> PostKind
    MediaItem --> Platform
    MediaItem --> PostKind
    MediaProvider ..> MediaItem : "produce"
```

---

## 5. Estructura del Repositorio

```text
snapvault/
├─ crates/
│  ├─ core/          # snapvault-core: dominio puro, router regex, sanitizador Windows, traits
│  ├─ infra/         # snapvault-infra: HTTP Range streaming, SQLite WAL, DPAPI, sidecar SHA-256
│  ├─ providers/     # snapvault-providers: X, Instagram, Facebook, TikTok + fallback yt-dlp/gallery-dl
│  └─ engine/        # snapvault-engine: cola priorizada, concurrencia 1..8, backon, eventos 10 Hz
├─ src-tauri/        # snapvault-app: comandos Tauri 2.12.6, Mica, bandeja, CSP, capabilities, iconos
├─ ui/               # Svelte 5.57.3 (Runes) + TS 7.0.2 + Vite 8.3.8 + Tailwind CSS 4.3.5
├─ assets/brand/     # logo.svg, variantes claro/oscuro/mono, icon-1024.png y guía de marca
├─ docs/             # adr/, architecture.md, design-system.md, performance.md, security-and-licenses.md, qa-matrix.md
├─ .agents/          # AGENTS.md con reglas y skills locales integradas
└─ .github/workflows/# CI (clippy, fmt, test, audit, deny) y Release firmada x64 + ARM64
```

---

## 6. Seguridad, Licencias y Gobernanza de Subagentes

- **Cifrado local de sesión**: Las cookies importadas o extraídas de Edge/Chrome/Firefox se cifran en reposo con `CryptProtectData` (**Windows DPAPI**, ligadas al usuario de Windows actual) y jamás abandonan el equipo.
- **Integridad de sidecars**: `yt-dlp.exe` (Unlicense), `gallery-dl.exe` (GPL-2.0, invocado estrictamente como proceso CLI externo separado) y `ffmpeg.exe` (LGPL/GPL externo) se validan por hash **SHA-256** al descargar y antes de cada ejecución.
- **Saneamiento Windows**: Bloqueo de caracteres ilegales (`<>:"/\|?*`), controles ASCII, nombres reservados (`CON`, `PRN`, `AUX`, `NUL`, `COM1..9`, `LPT1..9`), puntos finales y *path traversal*.
- **Subagentes coordinados**: `3.1` Arquitecto, `3.2` Backend Rust, `3.3` Extractores, `3.4` Diseño UI/UX, `3.5` Frontend, `3.6` Marca, `3.7` Windows/DevOps, `3.8` Rendimiento, `3.9` Seguridad y `3.10` QA.
