# ADR-0006: Empaquetado Windows 11 (NSIS/MSI), Seguridad CSP/Capabilities y CI/CD

- **Estado**: Aceptado
- **Fecha**: 2026-11-17

## Contexto
SnapVault debe distribuirse en Windows 11 (`x86_64` y `ARM64`) mediante un instalador profesional `< 10 MB` sin requerir permisos de administrador, creando accesos directos con identidad propia y cumpliendo estándares estrictos de seguridad.

## Decisión
1. **Instalador NSIS Primario + MSI Opcional**:
   - Modo `currentUser` (`%LOCALAPPDATA%\Programs\SnapVault`), compresión `lzma`, creación automática de accesos directos en **Escritorio** y **Menú Inicio** con `icon.ico` multitamaño (`16, 24, 32, 48, 64, 256 px`).
   - Modo WebView2 `downloadBootstrapper` (cero peso extra en Windows 11, donde ya reside preinstalado).
   - Plugin `tauri-plugin-autostart 2.7.0` integrado y **desactivado por defecto**.
2. **Plugins Oficiales Tauri v2 (`2.12.6`)**:
   - `single-instance 2.5.5` (enfoca la ventana existente y pasa enlaces CLI/protocolo), `updater 2.14.1` (con verificación de firma pública), `notification 2.8.1`, `clipboard-manager 2.5.0` (detección opcional desactivada por defecto), `dialog 2.8.4`, `shell 2.6.0`, `store 2.5.1`, `opener 2.7.3` y bandeja del sistema (`tray-icon`) con minimizado en segundo plano durante descargas.
3. **Seguridad por Defecto**:
   - CSP estricta sin `unsafe-eval`, navegación externa bloqueada y archivo de capabilities `src-tauri/capabilities/default.json` con principio de mínimo privilegio.
   - Modal obligatorio de aviso legal y uso responsable en el primer arranque.
4. **CI/CD y Firma de Código**:
   - Workflows en `.github/workflows/ci.yml` y `release.yml` para `x86_64-pc-windows-msvc` y `aarch64-pc-windows-msvc` ejecutando `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test`, `svelte-check`, `vitest`, `cargo audit` y `cargo deny` (`deny.toml`), dejando listo el hook de firma Authenticode / Azure Trusted Signing.
