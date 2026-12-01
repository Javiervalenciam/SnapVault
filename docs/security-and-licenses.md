# Seguridad, Modelo de Amenazas y Cumplimiento Legal — SnapVault

## 1. Controles de Seguridad Implementados (Sección 3.9)

| Vector / Superficie | Mitigación en Producción | Ubicación en Código |
|---|---|---|
| **Inyección XSS / Carga remota en UI** | CSP estricta sin `'unsafe-eval'`, `object-src 'none'`, `frame-ancestors 'none'`, `withGlobalTauri: false`. | `src-tauri/tauri.conf.json` |
| **Escalada de permisos IPC** | Capabilities de mínimo privilegio limitadas a la ventana `main` sin acceso arbitrario a shell desde JS. | `src-tauri/capabilities/default.json` |
| **SSRF y esquemas peligrosos (`file://`, IPs privadas)** | Validación estricta de esquema `https://` y bloqueo de loopback (`127.0.0.0/8`, `::1`), RFC1918 y link-local en producción. | `crates/core/src/sanitize.rs` |
| **Path Traversal y nombres prohibidos Windows** | Filtrado de `<>:"/\|?*`, controles ASCII, recorte de puntos/espacios finales y prefijado de nombres reservados (`CON`, `PRN`, `AUX`, `NUL`, `COM1..9`, `LPT1..9`). Soporte `\\?\` para rutas largas. | `crates/core/src/sanitize.rs`, `crates/infra/src/paths.rs` |
| **Ejecución de sidecars manipulados** | Descarga HTTPS desde fuentes oficiales y verificación **SHA-256 en streaming** tanto en la instalación como **antes de cada ejecución** (`verify_before_spawn`). | `crates/infra/src/sidecar.rs` |
| **Inyección de comandos shell** | Ejecución directa de ejecutables con `tokio::process::Command::new(exe).args(&slice)` y separador `--` antes de la URL; jamás se invoca `cmd.exe /c` ni `powershell`. | `crates/infra/src/sidecar.rs`, `crates/providers/src/lib.rs` |
| **Exposición de cookies de sesión** | Cifrado local con **Windows DPAPI** (`CryptProtectData` con `CRYPTPROTECT_UI_FORBIDDEN`), ligado criptográficamente a la cuenta Windows del usuario. Materialización efímera con borrado seguro RAII (`Drop` sobrescribe con ceros). | `crates/infra/src/secrets.rs` |
| **Pánicos en producción (`unwrap`)** | `#![deny(clippy::unwrap_used, clippy::expect_used, unsafe_code)]` aplicado a nivel de Workspace Cargo. | `Cargo.toml` |

---

## 2. Revisión de Licencias y Distribución de Motores Auxiliares

SnapVault se distribuye bajo licencia **MIT**. Para cumplir escrupulosamente con las licencias de los motores auxiliares y mantener el instalador `< 10 MB`:

| Componente | Versión Referencia (17/11/2026) | Licencia | Modo de Integración y Cumplimiento |
|---|---|---|---|
| **SnapVault** (`core`, `infra`, `providers`, `engine`, `app`, `ui`) | `0.1.0` | MIT | Binario principal firmado; dependencias auditadas con `cargo-deny` (`deny.toml`). |
| **yt-dlp** (`yt-dlp.exe`) | `2026.10.26` | The Unlicense | Ejecutable independiente descargado desde `github.com/yt-dlp/yt-dlp`. |
| **gallery-dl** (`gallery-dl.exe`) | `v1.32.20` | GPL-2.0 | Ejecutable externo separado descargado desde `codeberg.org/mikf/gallery-dl` / GitHub; comunicación exclusiva por CLI y `stdout` JSON (*aggregate* bajo GPL FAQ, sin enlace estático ni dinámico). |
| **FFmpeg** (`ffmpeg.exe`) | `9.0.2` / `win64-lgpl` | LGPL-2.1+ / GPL | Ejecutable externo separado invocado por CLI para remuxing y conversión GIF/WebP. |

Todos los avisos de licencia están visibles para el usuario final en **Ajustes → Acerca de SnapVault y Avisos de Licencia**.

---

## 3. Aviso Legal y Uso Responsable

En el primer arranque (`!settings.legal_notice_accepted`), la interfaz bloquea el uso detrás de un diálogo modal accesible que informa expresamente de que:
1. SnapVault es únicamente para uso personal, respaldo de contenido propio o descargas con permiso del titular.
2. El usuario es responsable de respetar los derechos de autor y los Términos de Servicio de X, Instagram, Facebook y TikTok.
3. SnapVault **no elude sistemas DRM** ni accede a cuentas privadas sin la sesión legítima configurada por el propio usuario.
