<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/logo-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/brand/logo-light.svg" />
  <img src="assets/brand/logo.svg" width="112" height="112" alt="SnapVault — Native Rust Media Downloader for Windows 11" />
</picture>

# SnapVault

### Descargador Multimedia Nativo en **Rust** para Windows 11 — X (Twitter), Instagram, Facebook y TikTok

**Ultra-fast, open-source Rust + Tauri v2 + Svelte 5 desktop media downloader with zero telemetry, zero ads, and sub-15 MiB Rust idle RAM.**

<p>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Built_with-Rust_2024-000000?style=for-the-badge&logo=rust&logoColor=F74C00" alt="Built with Rust 2024" /></a>
  <a href="https://v2.tauri.app/"><img src="https://img.shields.io/badge/Tauri-v2-24C8D8?style=for-the-badge&logo=tauri&logoColor=white" alt="Tauri v2" /></a>
  <a href="https://svelte.dev/"><img src="https://img.shields.io/badge/Svelte-5_Runes-FF3E00?style=for-the-badge&logo=svelte&logoColor=white" alt="Svelte 5 Runes" /></a>
  <a href="https://github.com/Javiervalenciam/SnapVault/releases"><img src="https://img.shields.io/badge/Windows_11-x64_%7C_ARM64-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows 11 x64 and ARM64" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-10B981?style=for-the-badge" alt="MIT License" /></a>
</p>

<p>
  <img src="https://img.shields.io/badge/Cold_Start-391.75_ms-10B981?style=flat-square" alt="Cold Start 391.75 ms" />
  <img src="https://img.shields.io/badge/Rust_RAM_Idle-14.89_MiB-10B981?style=flat-square" alt="Rust RAM Idle 14.89 MiB" />
  <img src="https://img.shields.io/badge/Rust_CPU_Idle-0.00%25-10B981?style=flat-square" alt="Rust CPU Idle 0.00%" />
  <img src="https://img.shields.io/badge/Installer_NSIS-%3C_4_MB-06B6D4?style=flat-square" alt="Installer NSIS under 4 MB" />
  <img src="https://img.shields.io/badge/Frontend_Gzip-35.25_KB_JS-06B6D4?style=flat-square" alt="Frontend Gzip 35.25 KB JS" />
  <img src="https://img.shields.io/badge/Telemetry-Zero-6366F1?style=flat-square" alt="Zero Telemetry" />
</p>

<p>
  <a href="#-por-qu%C3%A9-rust">Por qué Rust</a> &nbsp;·&nbsp;
  <a href="#-plataformas-y-formatos-soportados">Plataformas</a> &nbsp;·&nbsp;
  <a href="#-benchmarks-reales-en-windows-11">Benchmarks</a> &nbsp;·&nbsp;
  <a href="#-arquitectura-hexagonal-en-rust">Arquitectura</a> &nbsp;·&nbsp;
  <a href="#-seguridad-y-privacidad-por-dise%C3%B1o">Seguridad</a> &nbsp;·&nbsp;
  <a href="#-instalaci%C3%B3n-y-compilaci%C3%B3n">Instalación</a> &nbsp;·&nbsp;
  <a href="#-preguntas-frecuentes-faq">FAQ</a>
</p>

</div>

---

## ¿Qué es SnapVault?

**SnapVault** es una aplicación de escritorio nativa y de código abierto (*open source*) para **Windows 11**, escrita en **Rust (Edition 2024)**, **Tauri v2** y **Svelte 5 (Runes)**. Está diseñada para descargar **vídeos en alta definición, imágenes, carruseles, Reels, Shorts, GIFs optimizados, slideshows e historias** desde **X (Twitter), Instagram, Facebook y TikTok** directamente a tu equipo — sin anuncios, sin rastreadores, sin límites artificiales y sin subir tus enlaces ni tus cookies a servidores de terceros.

> **En una línea:** Si buscas un **descargador de vídeos e imágenes en Rust para Windows 11** que reemplace páginas web llenas de pop-ups y aplicaciones pesadas en Electron, **SnapVault** arranca en **391 ms**, consume **14.89 MiB de RAM en su proceso Rust** y cifra tus sesiones localmente con **Windows DPAPI**.

---

## 🦀 Por qué Rust

La industria del software de escritorio está migrando masivamente hacia **Rust** — el lenguaje de sistemas más admirado por los desarrolladores durante casi una década consecutiva — para eliminar la sobrecarga de memoria y latencia de los frameworks tradicionales. **SnapVault** lleva esta filosofía al extremo:

- **Seguridad de memoria en tiempo de compilación**: Todos los crates de librería aplican `#![deny(unsafe_code, clippy::unwrap_used, clippy::expect_used)]` (única excepción auditada: la llamada FFI a Windows DPAPI en `snapvault-infra::secrets`). Cero *data races*, cero *null pointers*, cero *panics* silenciosos.
- **Streaming HTTP/2 de memoria constante (`128 KB`)**: El motor asíncrono sobre `tokio` + `reqwest` (`rustls`) transfiere vídeos grandes en bloques fijos de `128 KB` directamente a disco, sin cargar nunca un archivo completo en RAM.
- **Reanudación atómica real (`HTTP 206 Partial Content`)**: Si se cae tu conexión a mitad de una descarga, SnapVault retoma automáticamente desde el último byte sobre archivos `.part` con renombrado atómico al finalizar.
- **Allocator `mimalloc` + SQLite WAL**: Combina el asignador de memoria de Microsoft (`mimalloc`) con persistencia local en SQLite modo *Write-Ahead Logging* (`rusqlite`) para colas instantáneas y cero bloqueos.
- **Cero *Electron bloat***: Frente a apps que empaquetan un navegador Chromium entero (~150 MB de instalador y >300 MB de RAM), el instalador NSIS de SnapVault pesa **menos de 4 MB** usando el WebView2 nativo de Windows 11.

### SnapVault (Rust + Tauri v2) vs. Alternativas Tradicionales

| Característica | **SnapVault (Rust + Tauri v2)** | Apps en Electron | Descargadores Web |
| :--- | :---: | :---: | :---: |
| **Motor nativo** | **Rust 2024 (`tokio` + `mimalloc`)** | Node.js + Chromium | Servidor remoto |
| **Arranque en frío** | **`391.75 ms`** | `1,500 – 3,500 ms` | Depende de red/anuncios |
| **RAM en reposo (core)** | **`14.89 MiB`** (`114.78 MiB` total) | `250 – 500+ MiB` | Pestaña navegador |
| **Tamaño del instalador** | **`< 4 MB` (NSIS)** | `90 – 180 MB` | N/A |
| **Privacidad de enlaces y cookies** | **100% local + cifrado Windows DPAPI** | Variable | Pasa por terceros |
| **Anuncios, pop-ups y telemetría** | **Cero** | Frecuente | Invasivos |
| **Reanudación HTTP Range (`206`)** | **Sí, automática y atómica** | Parcial | No |
| **Integridad criptográfica SHA-256** | **Verificada antes de cada ejecución** | Rara vez | N/A |

---

## ⚡ Plataformas y Formatos Soportados

Flujo diseñado para velocidad pura (**`Pegar → Analizar → Descargar`**) con barra multi-enlace, soporte *Drag & Drop*, atajo global `Ctrl+V` y monitor de portapapeles opcional no intrusivo.

| Plataforma | Contenido Soportado | Extras Nativos de SnapVault |
| :--- | :--- | :--- |
| **X (Twitter)** | Vídeos HD, fotos, carruseles, hilos multimedia, GIFs | Conversión directa de "GIFs" de X (MP4) a **GIF optimizado por paleta** o **WebP animado** |
| **Instagram** | Posts simples, carruseles, Reels, Historias y Destacadas | Soporte de sesión legítima cifrada en bóveda **Windows DPAPI** |
| **Facebook** | Vídeos HD, enlaces cortos `fb.watch`, Reels, álbumes e historias | Extracción directa de metadatos, resoluciones y pistas de audio |
| **TikTok** | Vídeos (`vm.tiktok.com` / `vt.tiktok.com`) y **slideshows de fotos** | Descarga limpia en lote con nombres sanitizados automáticamente |

---

## 📊 Benchmarks Reales en Windows 11

Todos los presupuestos de rendimiento se miden y verifican contra binarios de producción (consulta la metodología y resultados completos en [`docs/performance.md`](docs/performance.md)):

| Métrica | Presupuesto | Medición Real | Estado |
| :--- | :---: | :---: | :---: |
| **Arranque en frío hasta UI interactiva** | `< 400 ms` | **`391.75 ms`** | ✅ Cumplido |
| **RAM Privada del proceso Rust (reposo)** | `< 25 MB` | **`14.89 MiB`** | ✅ Cumplido |
| **RAM Privada Total (Rust + WebView2)** | `< 120 MB` | **`114.78 MiB`** | ✅ Cumplido |
| **Uso de CPU en reposo** | `~0 %` | **`0.00 %` Rust** (`0.208 %` total) | ✅ Cumplido |
| **Bundle Frontend Producción (Gzip)** | `< 60 KB JS` / `< 15 KB CSS` | **`35.25 KB JS` / `6.66 KB CSS`** | ✅ Cumplido |
| **Instalador NSIS (Windows 11)** | `< 10 MB` | **`< 4 MB`** | ✅ Cumplido |

> **Diseño nativo Fluent 2 Studio Glass**: Interfaz sobre material **Mica** nativo de Windows 11 (`window-vibrancy`), 4 paletas perceptuales en `oklch()` (*Cyber Indigo*, *Emerald Pulse*, *Sunset Coral*, *Obsidian Cyan*), eventos IPC limitados a `≤ 10 Hz` (cero polling) e importación individual de iconos `@lucide/svelte`.

---

## 🏛️ Arquitectura Hexagonal en Rust

SnapVault está estructurado como un **Cargo Workspace** modular con separación estricta entre dominio puro, infraestructura de sistema operativo, proveedores multimedia y motor concurrente:

```mermaid
flowchart LR
    UI["ui/ · Svelte 5 (Runes)<br/>Tailwind v4 · Fluent 2 Mica"] <-->|IPC <= 10 Hz| TAURI["src-tauri<br/>Shell Windows 11 & Comandos"]
    TAURI --> ENGINE["crates/engine<br/>Cola Tokio · Streaming 128 KB<br/>HTTP 206 Range · Backoff"]
    ENGINE --> PROVIDERS["crates/providers<br/>Router X · IG · FB · TikTok<br/>Sidecars SHA-256"]
    ENGINE --> INFRA["crates/infra<br/>SQLite WAL · Windows DPAPI<br/>Gestor de Motores"]
    PROVIDERS --> CORE["crates/core<br/>Dominio Puro · Puertos<br/>Sin dependencias de IO"]
    INFRA --> CORE
    ENGINE --> CORE
```

- **[`crates/core`](crates/core)**: Entidades de dominio, errores tipados (`thiserror`), validadores de URL y traits de puertos (`MediaProvider`, `DownloadStore`, `SecretVault`).
- **[`crates/infra`](crates/infra)**: Persistencia SQLite WAL (`rusqlite`), bóveda de secretos cifrada con **Windows DPAPI** (`windows-sys`), telemetría local con `tracing` y verificador SHA-256 de motores.
- **[`crates/providers`](crates/providers)**: Enrutador inteligente por plataforma con integración desacoplada para `yt-dlp`, `gallery-dl` y `FFmpeg`.
- **[`crates/engine`](crates/engine)**: Planificador de descargas concurrentes, control de tasa anti-bloqueo (`429 Too Many Requests`), reintentos con *backoff* exponencial (`backon`) y streaming atómico.
- **[`src-tauri`](src-tauri)** + **[`ui`](ui)**: Capa de escritorio Tauri v2, bandeja del sistema, autoinicio opcional, notificaciones nativas y frontend reactivo compilado con Svelte 5 Runes.

---

## 🔒 Seguridad y Privacidad por Diseño

- **Bóveda de Cookies cifrada con Windows DPAPI**: Cuando importas `cookies.txt` para acceder a historias o contenido con sesión legítima, SnapVault cifra el secreto con `CryptProtectData` vinculado exclusivamente a tu cuenta de Windows. Las credenciales nunca salen de tu equipo.
- **Verificación Criptográfica SHA-256**: El gestor integrado descarga las versiones oficiales de `yt-dlp`, `gallery-dl` y `FFmpeg` y valida su firma **SHA-256** tanto al instalar como antes de cada ejecución.
- **Content Security Policy (CSP) estricta y binarios endurecidos**: Compilación MSVC con `/DYNAMICBASE`, `/HIGHENTROPYVA` y `/NXCOMPAT`, `LTO = "fat"`, `panic = "abort"`, cero fuentes remotas y cero telemetría.
- **Sin elusión de DRM**: Herramienta pensada para archivo personal, respaldo de contenido propio y descargas autorizadas.

---

## 🚀 Instalación y Compilación

### Opción 1 — Instalador Oficial para Windows 11 (`.exe` NSIS)

1. Descarga `SnapVault_0.1.0_x64-setup.exe` (o `arm64-setup.exe` en Windows 11 ARM) desde la sección de [Releases](https://github.com/Javiervalenciam/SnapVault/releases).
2. Ejecuta el instalador — **no requiere permisos de administrador** (se instala en `%LOCALAPPDATA%\Programs\SnapVault` y crea accesos directos en Escritorio y Menú Inicio).
3. Al abrir SnapVault por primera vez, entra en **Ajustes (`Ctrl+,`) → Motores Multimedia** y pulsa **"Actualizar motores"** para descargar y verificar con SHA-256 las últimas versiones de `yt-dlp.exe`, `gallery-dl.exe` y `ffmpeg.exe`.

### Opción 2 — Compilar desde el Código Fuente (Rust + Node.js)

**Requisitos:** Windows 11, [Rust 1.90+](https://rustup.rs/) (toolchain MSVC) y Node.js 22+.

```powershell
# 1. Clonar el repositorio
git clone https://github.com/Javiervalenciam/SnapVault.git
cd SnapVault

# 2. Instalar dependencias y compilar el frontend (Svelte 5 + Tailwind v4)
cd ui
npm install
npm run build
cd ..

# 3. Ejecutar la suite completa de tests en Rust
cargo test --workspace

# 4. Generar el instalador nativo NSIS para Windows 11
npx --prefix ui tauri build --bundles nsis
```

---

## ⌨️ Atajos de Teclado y Uso Rápido

| Atajo | Acción |
| :--- | :--- |
| `Ctrl + V` | Pega el enlace del portapapeles y lanza el análisis al instante |
| `Ctrl + Enter` | Inicia la descarga de todos los elementos listos en la vista previa |
| `Ctrl + ,` | Abre Ajustes, Gestor de Motores SHA-256 y Bóveda de Cookies DPAPI |

<details>
<summary><b>🍪 Cómo configurar cookies para Historias de Instagram o contenido con sesión</b></summary>

1. Abre **Ajustes (`Ctrl + ,`) → Autenticación y Bóveda de Cookies (Windows DPAPI)**.
2. Selecciona una de las dos opciones:
   - **Importar `cookies.txt` (Recomendado)**: Exporta tus cookies en formato Netscape `cookies.txt` y pulsa **Importar cookies.txt**. SnapVault las cifra de inmediato con Windows DPAPI.
   - **Usar cookies del navegador**: Elige *Microsoft Edge*, *Google Chrome* o *Mozilla Firefox* (en navegadores Chromium modernos puede ser necesario cerrarlo brevemente si bloquea el archivo SQLite de cookies).

</details>

<details>
<summary><b>🛠️ Solución de problemas frecuentes</b></summary>

- **"El motor `yt-dlp.exe` / `gallery-dl.exe` aún no está instalado"**: Entra en **Ajustes → Motores Multimedia** y pulsa **Actualizar motores** para descargar y validar los ejecutables con SHA-256.
- **Error HTTP `403 Forbidden` o contenido protegido**: El enlace requiere sesión activa o el token temporal expiró. Configura tus cookies locales en Ajustes y vuelve a pulsar **Analizar**.
- **Error HTTP `429 Too Many Requests`**: La plataforma aplicó límite de tasa. SnapVault reintenta automáticamente con *backoff* exponencial; puedes aumentar la *Pausa anti-bloqueo entre peticiones (ms)* en Ajustes (p. ej. `1500 ms`).

</details>

---

## ❓ Preguntas Frecuentes (FAQ)

<details open>
<summary><b>¿Por qué elegir un descargador multimedia hecho en Rust en lugar de una web o una app en Electron?</b></summary>

Rust compila directamente a código máquina nativo sin recolector de basura ni navegador duplicado. Eso permite que **SnapVault** arranque en `391 ms`, use apenas `14.89 MiB` de RAM en su motor y procese descargas en streaming de `128 KB` sin congelar tu PC ni exponerte a anuncios maliciosos de páginas web.

</details>

<details>
<summary><b>¿SnapVault envía mis enlaces, historial o cookies a algún servidor externo?</b></summary>

**No.** SnapVault funciona 100% en local sobre Windows 11. No tiene backend propio, no incluye telemetría ni analíticas, y las cookies importadas se cifran en tu disco con **Windows DPAPI** (`CryptProtectData`).

</details>

<details>
<summary><b>¿Qué plataformas y formatos puede descargar SnapVault?</b></summary>

Soporta **X (Twitter)** (vídeos HD, fotos, carruseles, hilos y conversión de GIFs a GIF optimizado o WebP animado), **Instagram** (posts, carruseles, Reels, Historias y Destacadas), **Facebook** (vídeos, `fb.watch`, Reels, álbumes e historias) y **TikTok** (vídeos y slideshows de fotos).

</details>

<details>
<summary><b>¿Funciona en Windows 11 ARM64 (Snapdragon X) además de x64?</b></summary>

Sí. El workspace de Rust y el pipeline de CI/Release en GitHub Actions compilan de forma nativa para `x86_64-pc-windows-msvc` (x64) y `aarch64-pc-windows-msvc` (ARM64).

</details>

---

## 📚 Documentación Técnica

| Documento | Contenido |
| :--- | :--- |
| [`docs/architecture.md`](docs/architecture.md) | Arquitectura Hexagonal, diagramas Mermaid y modelo de dominio |
| [`docs/adr/`](docs/adr/) | Registros de Decisiones de Arquitectura (`ADR-0001` a `ADR-0006`) |
| [`docs/design-system.md`](docs/design-system.md) | Sistema de Diseño *Fluent 2 Studio Glass*, paletas `oklch()` y tipografía |
| [`docs/performance.md`](docs/performance.md) | Mediciones reales de RAM, CPU, arranque en frío y tamaño de binarios |
| [`docs/security-and-licenses.md`](docs/security-and-licenses.md) | Modelo de amenazas, CSP, Windows DPAPI y licencias OSS |
| [`docs/qa-matrix.md`](docs/qa-matrix.md) | Matriz de pruebas unitarias, integración (`wiremock`) y E2E (`WebdriverIO`) |

---

## 📄 Licencia

Este proyecto se encuentra licenciado bajo los términos de la Licencia **MIT**. Consulta el archivo [`LICENSE`](LICENSE) para más detalles.

**© 2026 Javier Andrés Valencia Moreno.** Puedes usar, copiar, modificar y distribuir el software conforme a la licencia MIT, conservando este aviso de copyright y la atribución al autor.

> Los motores externos independientes mantienen sus respectivas licencias oficiales: `yt-dlp` (*The Unlicense*), `gallery-dl` (*GPL-2.0*) y `FFmpeg` (*LGPL-2.1+ / GPL*). SnapVault está destinado a uso personal, respaldo de contenido propio o descargas con autorización expresa del titular.

<div align="center">
  <sub>SnapVault • Nativo en Rust. Ultra ligero. Cero telemetría. • Hecho con dedicación en Colombia 🇨🇴</sub>
</div>

---

## Autor

<table>
  <tr>
    <td width="112" align="center" valign="middle">
      <img src="docs/readme/javier.png" width="96" height="96" alt="Javier Valencia">
    </td>
    <td valign="middle">
      <strong>Javier Valencia</strong><br>
      <sub>ADMINISTRADOR AMBIENTAL · DATA ANALYST · COLOMBIA</sub><br><br>
      <em>Descargador multimedia nativo en Rust para Windows 11 — rápido, privado y sin telemetría.</em>
    </td>
  </tr>
</table>

<p>
  <a href="https://javiervalencia.pro/"><img src="docs/readme/social/web.svg" width="44" height="44" alt="Sitio web"></a>&nbsp;&nbsp;<a href="https://github.com/Javiervalenciam"><img src="docs/readme/social/github.svg" width="44" height="44" alt="GitHub"></a>&nbsp;&nbsp;<a href="https://x.com/Javiervamo"><img src="docs/readme/social/x.svg" width="44" height="44" alt="X"></a>&nbsp;&nbsp;<a href="https://www.linkedin.com/in/javier-andres-valencia-moreno"><img src="docs/readme/social/linkedin.svg" width="44" height="44" alt="LinkedIn"></a>
</p>
