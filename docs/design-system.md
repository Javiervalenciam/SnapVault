# Sistema de Diseño UI/UX — SnapVault ("Fluent 2 Studio Glass")

> **Plataforma**: Windows 11 (`Mica` nativo vía `dwm.exe`) | **Accesibilidad**: WCAG 2.2 AA | **Coste extra de GPU/RAM**: 0 MB (sin `backdrop-filter: blur()` redundante ni fuentes remotas).
> **Guía consolidada de skills UI/UX y anti-slop**: [`docs/ui-ux-knowledge-base.md`](./ui-ux-knowledge-base.md) · **Chart activo**: [`.unslop-anything/chart.md`](../.unslop-anything/chart.md)

## 1. Paletas de Color Perceptuales (`oklch()`) en Tendencia

El fondo principal es transparente sobre el material **Mica** nativo de Windows 11, con superficies semitransparentes calibradas y 4 temas de acento seleccionables en tiempo real (tanto en modo Oscuro como Claro):

| Tema (`data-accent`) | Acento Primario (Oscuro) | Acento Primario (Claro) | Destello / Secundario | Personalidad |
|---|---|---|---|---|
| `cyber-indigo` *(defecto)* | `oklch(0.70 0.19 268)` | `oklch(0.52 0.21 266)` | `oklch(0.76 0.16 215)` | Estudio moderno, técnico y nítido |
| `emerald-pulse` | `oklch(0.76 0.17 162)` | `oklch(0.50 0.16 162)` | `oklch(0.80 0.14 185)` | Velocidad, frescura y precisión |
| `sunset-coral` | `oklch(0.72 0.19 28)` | `oklch(0.54 0.20 26)` | `oklch(0.78 0.16 65)` | Editorial, cálido y expresivo |
| `obsidian-cyan` | `oklch(0.77 0.14 212)` | `oklch(0.49 0.15 218)` | `oklch(0.72 0.16 250)` | Nativo Windows 11 minimalista |

## 2. Juegos Tipográficos Cero-RAM

- **Display Editorial (`--font-display`)**: `"Segoe UI Variable Display", "Segoe UI", system-ui` — `font-weight: 650`, `letter-spacing: -0.025em`, `text-wrap: balance`.
- **Interfaz y Microcopy (`--font-sans`)**: `"Segoe UI Variable Text", "Segoe UI", system-ui` — `font-weight: 400..600`, `line-height: 1.45`, `text-wrap: pretty`.
- **Métricas en Vivo (`--font-mono`)**: `"Cascadia Code", "Consolas", ui-monospace` con `font-variant-numeric: tabular-nums` obligatorio en porcentajes, `MB/s`, bytes y `ETA` para evitar desplazamientos de layout (CLS = 0).

## 3. Radios Concéntricos, Superficies y Microinteracciones

- **Geometría concéntrica**: Contenedores maestros `12px` (`padding: 4px`) → Tarjetas `8px` → Controles e inputs `6px` → Badges `9999px`.
- **Curvas de animación GPU**:
  - Entrada/salida UI: `cubic-bezier(0.23, 1, 0.32, 1)` (`180 ms`), usando exclusivamente `transform` y `opacity`.
  - Respuesta táctil de botones: `:active { transform: scale(0.97) }` (`90 ms`).
  - Atajos de teclado frecuentes (`Ctrl+V`, `Ctrl+Enter`, `Ctrl+,`): `0 ms` de retardo artificial.
- **Scroll-Driven Animations CSS nativas**:
  - Cabecera flotante conectada a `animation-timeline: scroll()` que incrementa sutilmente su borde luminoso y muestra una barra superior de progreso de lectura sin un solo *listener* JS de scroll.
  - Tarjetas de descarga e historial con revelación suave por `animation-timeline: view()` + `@starting-style` y `content-visibility: auto`.
  - `@media (prefers-reduced-motion: reduce)` desactiva instantáneamente los desplazamientos espaciales manteniendo señales claras de color e icono.

## 4. Arquitectura de Pantallas y Accesibilidad (WCAG 2.2 AA)

1. **Vista Descargar (Pantalla única principal)**:
   - Omnibar multi-enlace con *Drag & Drop*, detección instantánea de plataforma (chip con color e icono de X / Instagram / Facebook / TikTok) y banner opcional no intrusivo de portapapeles (`"Enlace detectado en portapapeles → ¿Descargar?"`).
   - Panel de Vista Previa: miniatura con borde `1px oklch`, autor, tipo (`Post`, `Carrusel`, `Reel`, `Historia`, `GIF`, `Slideshow`, `Hilo`), selector de calidad y selector de conversión (`MP4 original` / `GIF animado` / `WebP animado` para GIFs de X).
   - Cola activa en tiempo real (eventos Tauri `<= 10 Hz`): barra de progreso fluida con brillo sutil, velocidad `MB/s`, `ETA` y botones con etiquetas ARIA (`Pausar`, `Reanudar`, `Cancelar`, `Abrir carpeta`).
2. **Vista Historial (Virtualizada)**:
   - Buscador instantáneo + filtros por plataforma, con ventana virtualizada (`itemHeight = 76px`) capaz de desplazar +10.000 elementos manteniendo `< 40` nodos DOM en memoria.
3. **Vista Ajustes + Acerca de + Aviso Legal**:
   - Carpeta destino, plantilla de archivo con previsualización en vivo, slider de concurrencia (`1..8`), gestor de motores (`yt-dlp`, `gallery-dl`, `FFmpeg`) con hashes SHA-256 y botón `"Actualizar motores"`, bóveda de cookies DPAPI (Edge/Chrome/Firefox o `cookies.txt`), selector de paleta `oklch()`, modo claro/oscuro/sistema, idioma (`es`/`en`), inicio con Windows y avisos de licencias de código abierto.

## 3.1 Jerarquía por cámaras (pasada de 2026-11-28)

El error de la v1 era de jerarquía: hero, error, vista previa, cola y ajustes flotaban con el mismo `sv-card` a densidad 100 %, así que todo pesaba igual. La pasada introduce tres cámaras:

- **Portada (hero)**: frase de ancho corto en una franja escrita; la tarjeta no lidera con controles, sino con una columna de estado estrecha. Dentro de la franja, el recuadro y los botones bajan a densidades subordinadas.
- **Bóveda (vista previa)**: rejilla de tarjetas editoriales con póster a sangre `4:3`, índice `01…nn`, chapas de plataforma sobre imagen y franja numérica `formato · tamaño — desconocido`. La cola y el historial siguen en lista cuando el volumen manda.
- **Cifras vivas**: `.sv-readout` impone `tabular-nums` a contadores y velocidades para que nada se desplace al cambiar de valor.

Restricciones que se respetan: Segoe UI Variable (Windows 11 disponible; sin fuentes remotas ni RAM nueva), `backdrop-filter` solo en chapas flotantes (≤ 8 px), `transition` por propiedad exacta (never `all`), `scale(0.97)` global al pulsar, y densidad escalada por `--density` (0.92 en escritorio, 1 a ≥ 1280 px).

