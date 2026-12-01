# ADR-0001: Elección del Shell de Escritorio — Tauri 2.x frente a Slint e Iced

- **Estado**: Aceptado
- **Fecha**: 2026-11-17
- **Decisores**: Arquitecto Principal (3.1), Rendimiento (3.8), Diseño UI/UX (3.4)

## Contexto
SnapVault requiere una aplicación nativa para Windows 11 con arranque en frío `< 400 ms`, RAM del proceso Rust `< 25 MB`, RAM total `< 120 MB`, instalador `< 10 MB`, efecto Mica nativo, animaciones modernas aceleradas por GPU y accesibilidad WCAG 2.2 AA completa.

## Opciones evaluadas (versiones estables a 17/11/2026)
1. **Tauri `2.12.6` + WebView2 Runtime (`157.0.4341.46`) + `window-vibrancy 0.8.1`**
   - *Ventajas*: Instalador NSIS de ~3–5 MB (Windows 11 incluye WebView2 preinstalado), soporte completo de CSS moderno (`oklch()`, `animation-timeline: scroll()/view()`, `@starting-style`, `content-visibility`), accesibilidad ARIA/WCAG 2.2 AA madura, ecosistema completo de plugins oficiales (`single-instance`, `updater`, `tray`, `clipboard-manager`, `autostart`).
   - *Riesgo*: El subárbol `msedgewebview2.exe` puede consumir 80–140 MB si no se afina.
2. **Slint `1.19.0`**
   - *Ventajas*: Huella de RAM muy baja (~18–35 MB totales).
   - *Desventajas*: Licenciamiento restrictivo (Royalty-free con atribución obligatoria, GPLv3 o comercial de pago), menor flexibilidad para tipografía editorial variable, animaciones de scroll avanzadas y vistas previas ricas de carruseles.
3. **Iced `0.14.0`**
   - *Ventajas*: 100 % Rust bajo licencia MIT.
   - *Desventajas*: Superficie `wgpu`/DX12 consume 45–90 MB de VRAM/RAM, integración incompleta con lectores de pantalla UIA/WCAG 2.2 AA, texto bidireccional/IME y carencia de efecto Mica nativo sin parches Win32 manuales.

## Decisión
Adoptar **Tauri `2.12.6`** con `window-vibrancy 0.8.1` (`apply_mica`) y argumentos de optimización para WebView2 (`--disable-features=msWebOOUI,msPdfOOUI,TranslateUI --renderer-process-limit=1 --disable-extensions`).

## Plan de Contingencia
Si `measure-ram.ps1` superase los `120 MB` en reposo:
1. Activar suspensión de WebView2 (`TrySuspend`) al minimizar a la bandeja del sistema (reduce WebView2 a `< 15 MB` durante descargas en segundo plano).
2. Destruir y recrear perezosamente la ventana secundaria cuando la app corra únicamente en bandeja.
