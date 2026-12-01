# ADR-0002: Arquitectura Hexagonal en Workspace de Cargo y Política Cero-Unwrap

- **Estado**: Aceptado
- **Fecha**: 2026-11-17

## Contexto
Se requiere alta mantenibilidad, testabilidad del dominio (`>= 80 %` de cobertura en `core`) y aislamiento estricto entre reglas de negocio, motores externos, persistencia/red y el shell Tauri.

## Decisión
Estructurar el backend como un Workspace de Cargo con 5 crates desacoplados unidireccionalmente:
1. `crates/core` (`snapvault-core`): Modelos `MediaItem`, `DownloadJob`, `Platform`, `PostKind`, `UrlRouter` regex, sanitizador de rutas Windows y traits de puerto (`MediaProvider`, `JobRepository`, `CookieVault`). Cero dependencias de E/S o UI.
2. `crates/infra` (`snapvault-infra`): Adaptadores concretos para HTTP streaming (`reqwest 0.13.5`), SQLite WAL (`rusqlite 0.43.0`), cifrado DPAPI (`windows-sys 0.61.2`), caché de miniaturas y gestor de sidecars con SHA-256 (`sha2 0.11.1`).
3. `crates/providers` (`snapvault-providers`): Implementaciones de `MediaProvider` para X, Instagram, Facebook y TikTok orquestando `yt-dlp` y `gallery-dl` con fallback cruzado.
4. `crates/engine` (`snapvault-engine`): Cola priorizada, control de concurrencia `1..=8`, pausa/reanudación, `CancellationToken`, reintentos con `backon 1.6.0` y bus de eventos limitado a 10 Hz.
5. `src-tauri` (`snapvault-app`): Comandos IPC de Tauri, bandeja del sistema, Mica y configuración de seguridad.

## Reglas de Calidad Obligatorias
- En todos los crates: `#![deny(clippy::unwrap_used, clippy::expect_used)]` en código de producción y errores tipados con `thiserror 2.0.21`.
- `#![deny(unsafe_code)]` global, permitiendo únicamente el bloque `unsafe` aislado y documentado (`// SAFETY:`) para las llamadas Win32 `CryptProtectData` / `CryptUnprotectData` y `LocalFree` en `snapvault-infra::secrets`.
