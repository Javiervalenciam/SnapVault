# Base de Conocimiento Unificada de Frontend y UI/UX — SnapVault

> **Propósito**: Agrupar, armonizar y operacionalizar todas las skills de diseño Frontend, UI/UX, Motion y Accesibilidad instaladas en el entorno global para **SnapVault** (`Tauri 2` + `Svelte 5` + `Tailwind CSS v4` + `Windows 11 Mica`), respetando sus presupuestos estrictos de rendimiento y su identidad visual.
>
> **Contexto vivo de auditoría**: [`.unslop-anything/chart.md`](../.unslop-anything/chart.md) · **Sistema visual actual**: [`docs/design-system.md`](./design-system.md) · **Gobernanza**: [`.agents/AGENTS.md`](../.agents/AGENTS.md)

---

## 1. Inventario y Enrutamiento de Skills Instaladas

### A. Núcleo activo para la app desktop (Svelte 5 + Tailwind v4 + Tauri 2)

| Skill | Ubicación global | Rol dentro de SnapVault | Cuándo invocarla |
|---|---|---|---|
| `unslop-anything` *(recién instalada)* | `~/.agents/skills/unslop-anything` | Auditoría anti-slop (viejo y nuevo default), detector estático determinista (`scripts/detect.js`), flujo `review / treat / scan / chart / follow-up` | Antes y después de cualquier cambio visual o rediseño de pantallas |
| `hallmark` | `~/.agents/skills/hallmark` | Disciplinas anti-slop, *locked tokens*, 8 estados obligatorios por componente, autocrítica previa en 6 ejes (P/H/E/S/R/V) | Diseño de nuevos componentes/vistas, auditorías y rediseños controlados |
| `frontend-design` | `~/.agents/skills/frontend-design` | Dirección estética intencional anclada en el dominio, contención, *signature* única y redacción UX honesta | Definir dirección visual o renovar pantallas sin caer en plantillas |
| `refactoring-ui` | `~/.agents/skills/refactoring-ui` | Flujo *grayscale-first*, jerarquía de 3 palancas, escalas restringidas (espaciado/tipo/sombra/color), dark mode y densidad | Corregir jerarquía visual, espaciado, contraste o componentes planos |
| `emil-design-eng` | `~/.agents/skills/emil-design-eng` | Design Engineering: matriz de animación por frecuencia, curvas custom, física táctil (`scale`), `@starting-style`, rendimiento GPU | Pulir microinteracciones, transiciones, tooltips, toasts y sensación táctil |
| `make-interfaces-feel-better` | `~/.agents/skills/make-interfaces-feel-better` | Detalles compuestos: radios concéntricos, alineación óptica, outlines de imagen neutros, `tabular-nums`, trazo de iconos, áreas mínimas de clic | Revisiones de pulido fino (*quick* o *full* mode) antes de entregar UI |
| `12-principles-of-animation` | `~/.agents/skills/12-principles-of-animation` | Reglas de animación web con hallazgos `file:line` (timing `< 300ms`, easing, física, staging) | Auditar o ajustar cualquier transición o animación CSS/JS |
| `fixing-accessibility` | `~/.agents/skills/fixing-accessibility` | Auditoría y corrección WCAG: nombres accesibles, teclado, foco en diálogos, semántica nativa, formularios y `aria-live` | Al crear o modificar controles, formularios, modales o atajos de teclado |
| `web-design-guidelines` | `~/.agents/skills/web-design-guidelines` | Revisión de cumplimiento de *Web Interface Guidelines* (Vercel) en formato `file:line` | Auditoría integral de buenas prácticas web y UX |
| `ui-ux-pro-max` *(+ sub-skills `design-system`, `brand`, `design`, `ui-styling`)* | `~/.codex/skills/ui-ux-pro-max` | Base local buscable de estilos, paletas, UX (119 guías), iconos y recomendaciones específicas por stack (`--stack svelte`, `--stack html-tailwind`) + arquitectura de tokens en 3 capas | Consultas puntuales de patrones UX/Svelte, arquitectura de tokens y coherencia de marca |

### B. Skills complementarias (bajo demanda para web/marketing/activos/prototipos)

| Skill | Ubicación global | Uso apropiado en SnapVault |
|---|---|---|
| `landing-page-pro` | `~/.agents/skills/landing-page-pro` | Si se diseña la página web de descarga / presentación de SnapVault |
| `futuristic-scroll-landing` | `~/.agents/skills/futuristic-scroll-landing` | Landing cinematográfica con escenas ligadas al scroll (no usar dentro de la app de utilidad) |
| `huashu-design` | `~/.codex/skills/huashu-design` | Exploración rápida de 3 direcciones visuales en HTML de alta fidelidad o decks de presentación |
| `anatomy` / `hairline-create` | `~/.codex/skills/anatomy` · `~/.agents/skills/hairline-create` | Diagramas técnicos isométricos SVG interactivos para documentación o explicadores de arquitectura |
| `mono-color` | `~/.claude/skills/mono-color` | Pósters editoriales monocromáticos/duotono para lanzamientos o material de marca |
| `shadcn` / `react-doctor` / `threejs-*` | `~/.agents/skills/*` | Referencia de primitivos accesibles o 3D WebGL (no aplican como runtime en el núcleo Svelte 5 ligero) |

---

## 2. Los 6 Pilares Unificados para SnapVault

### Pilar 1 — Anti-AI-Slop, Identidad Real y Prioridad de Tarea
*(Síntesis de `unslop-anything` + `hallmark` + `frontend-design` + `brand` + `huashu-design`)*

1. **Prioridad estricta**: primero lo que bloquea o frena una tarea (controles movidos, lentitud, saltos de layout, modales intrusivos, errores vagos); después, la identidad visual.
2. **Eliminar ambos defaults de IA**:
   - *Old default*: gradientes púrpura/índigo, `background-clip: text` en titulares, iconos `Sparkles` decorativos, sombras con brillo de color (`glow-shadow`), tarjetas dentro de tarjetas, glassmorphism redundante.
   - *New default ("tasteful generated")*: todo encerrado en tarjetas uniformes con borde 1px, cejillas en mayúsculas espaciadas (`tracked-caps-label`) sobre cada bloque, subtítulos grises que repiten el título, puntos de color decorativos sin estado accionable, exceso de chrome quitando espacio al contenido real.
3. **Identidad propia de SnapVault**:
   - El icono oficial ([`assets/brand/logo.svg`](../assets/brand/logo.svg)) define una identidad **Obsidian + Esmeralda/Lima** (`#061711`, `#10B981`, `#4ADE80`, `#BEF264`). La interfaz debe alinearse con esa personalidad técnica de herramienta de escritorio Windows 11, evitando que el tema por defecto parezca el clásico púrpura/índigo genérico.
   - **Chrome silencioso, un punto focal**: la navegación y los bordes se mantienen discretos; el foco visual vive en la entrada de enlace, las miniaturas reales en la bóveda y el progreso vivo de descarga.
   - **Una sola firma (Signature)**: cifras vivas tabulares (`.sv-readout`) + cámaras diferenciadas (Portada → Bóveda → Cola/Historial) sobre Mica nativo.
4. **Reglas de honestidad y estructura**:
   - **Quitar antes de añadir**: mejorar primero reduciendo contenedores, bordes, etiquetas redundantes y copy innecesario.
   - **Cero contenido fabricado**: nunca inventar métricas, contadores falsos ni estados vacíos que oculten un error real.
   - **Cero chrome falso**: nunca dibujar ventanas de navegador ni marcos falsos.
   - **Sin titulares en cursiva**: todo display/heading va en romana (`font-style: normal`).
   - **Pruebas de cierre**: *Cover the logo* (¿podría ser otra app?), *Neighbor test* (¿un competidor obtendría exactamente la misma pantalla?) y *Count the containers* (¿bajó el número de cajas/bordes?).

---

### Pilar 2 — Tokens, Jerarquía, Escalas y Composición
*(Síntesis de `refactoring-ui` + `ui-ux-pro-max/design-system` + `hallmark`)*

1. **Diseñar en escala de grises primero**: validar jerarquía con tamaño, peso y espaciado antes de aplicar color de acento.
2. **Arquitectura de tokens en 3 capas (Locked Tokens)**:
   - *Primitivos* (`oklch()` calibrados en oscuro y claro) → *Semánticos* (`--bg-mica`, `--surface-*`, `--text-*`, `--accent`, `--status-*`) → *Componente* (`--radius-card`, `--shadow-card`).
   - Prohibido escribir colores hex/`rgb()`/`oklch()` o `font-family` sueltos en componentes Svelte: todo valor debe pasar por tokens CSS en [`ui/src/app.css`](../ui/src/app.css).
3. **Jerarquía de 3 palancas**: tamaño, peso y color. Combinar máximo 2 en texto primario; reservar las 3 solo para el elemento dominante de la vista. Desenfatizar siempre etiquetas y cabeceras frente a los datos.
4. **Escalas restringidas y densidad contextual**:
   - Espaciado en escala fija (`4 / 8 / 12 / 16 / 24 / 32 / 48 px`), escalada por `--density` (`0.92` escritorio estándar, `1` en `≥ 1280px`). Lo relacionado vive más cerca que lo no relacionado.
   - Herramienta de uso diario: densidad funcional y escaneable, no márgenes vacíos de landing page.
   - Bloques de texto acotados (`45–75 ch`), alineados a la izquierda por defecto.
   - En grids con imágenes o contenido fluido usar siempre `minmax(0, 1fr)` (nunca `1fr` desnudo) y `min-width: 0` para evitar desbordes horizontales.
5. **Tipografía Cero-RAM**:
   - `--font-display`: `"Segoe UI Variable Display"` (tracking `-0.024em`, `line-height: 1.1–1.25`, `text-wrap: balance`).
   - `--font-sans`: `"Segoe UI Variable Text"` (`14px` base de escritorio, `line-height: 1.45`, `text-wrap: pretty`, peso `≥ 400`).
   - `--font-mono`: `"Cascadia Code"` con `font-variant-numeric: tabular-nums` obligatorio en todo número dinámico.
6. **Profundidad con criterio**:
   - Sombras neutras en dos capas para elevación (nunca brillo de color).
   - Bordes únicamente para estructura, divisores, selección o foco.
   - Dark mode diseñado como paleta propia con elevación por luminosidad de superficie, nunca inversión mecánica.

---

### Pilar 3 — Ingeniería de Interfaces y Micro-detalles
*(Síntesis de `make-interfaces-feel-better` + `emil-design-eng` + `hallmark`)*

1. **Radios concéntricos estrictos**: `outerRadius = innerRadius + padding` (ej.: `--radius-shell: 14px` → `--radius-card: 10px` con `4px` de separación → `--radius-control: 7px` → `--radius-pill: 9999px`).
2. **Alineación óptica sobre geométrica**: ajustar visualmente botones con icono, triángulos de reproducción y controles compactos.
3. **Contornos de imagen neutros puros**: `1px` con `oklch(0 0 0 / 0.10)` en modo claro y `oklch(1 0 0 / 0.10)` en modo oscuro (`outline-offset: -1px`), nunca grises tintados que ensucien el borde de miniaturas.
4. **Iconografía disciplinada**:
   - Un único set: `@lucide/svelte/icons/<nombre>` (importación directa obligatoria, nunca barrel import).
   - Trazo armonizado al texto: `1.5px` junto a peso 400, `1.75–2px` junto a peso 560–600.
   - Un solo SVG usando `currentColor`; los estados (hover, activo, deshabilitado) se resuelven por CSS. Outline por defecto; relleno/acento para estado activo.
5. **Áreas de interacción (Hit areas)**: mínimo `40×40px` en escritorio denso (`44×44px` en acciones primarias), ampliable con pseudo-elemento sin solapar controles adyacentes.
6. **Cobertura completa de estados**:
   - Todo control interactivo contempla: `default · hover · :focus-visible · :active · disabled · loading · error · success`.
   - Toda vista contempla: `loading` (esqueleto si se conoce la forma, no spinner genérico para todo), `empty` (invitación accionable), `error` (causa + acción de recuperación) y `offline`.

---

### Pilar 4 — Motion, Física y Disciplina de Animación
*(Síntesis de `emil-design-eng` + `12-principles-of-animation` + `make-interfaces-feel-better`)*

1. **Matriz por frecuencia de uso**:
   - **Acciones de teclado / alta frecuencia** (`Ctrl+V`, `Ctrl+Enter`, `Ctrl+,`, menús contextuales al abrir): **0 ms — sin animación**.
   - **Interacciones frecuentes** (hover de filas, cambio de pestaña): transición sutil `≤ 150 ms` o cambio instantáneo.
   - **Feedback táctil de botón**: `:active { transform: scale(0.96–0.97) }` en `90–160 ms` con `ease-out` (nunca menor a `0.95`).
   - **Entradas/salidas ocasionales** (tarjetas nuevas, popovers, toasts, diálogos): `150–250 ms` (tope absoluto `< 300 ms`).
2. **Curvas y origen**:
   - Entradas UI: `--ease-snappy: cubic-bezier(0.23, 1, 0.32, 1)` (`ease-out` fuerte, nunca `ease-in` al abrir).
   - Salidas: más suaves/rápidas que las entradas (`ease-out` corto o `ease-in` rápido en cierres).
   - `linear` reservado exclusivamente a barras de progreso continuas.
   - Prohibido `scale(0)` en entradas: partir siempre de `scale(0.95–0.99)` + `opacity: 0`.
   - Popovers escalan desde el disparador (`transform-origin` hacia el trigger); modales centrados escalan desde `center`.
3. **GPU, interrumpibilidad y CSS moderno**:
   - Animar **solo** `transform`, `opacity` y `clip-path`. Prohibido `transition: all` y prohibido animar `width`, `height`, `margin` o `padding`.
   - Preferir CSS `transition` (interrumpible) sobre `@keyframes` para estados dinámicos; usar `@starting-style` para apariciones sin JS y `animation-timeline: scroll()/view()` para progreso/revelado con 0 listeners JS.
   - Stagger solo en entradas infrecuentes (`30–50 ms` por elemento, sin bloquear interacción).
   - Compuerta de hover seguro: `@media (hover: hover) and (pointer: fine)` cuando el hover implique escala/desplazamiento.
   - Respetar `@media (prefers-reduced-motion: reduce)` conservando señales estáticas (color, icono, texto).

---

### Pilar 5 — Accesibilidad (WCAG 2.2 AA), Semántica Web y Copy UX
*(Síntesis de `fixing-accessibility` + `web-design-guidelines` + `unslop-anything/web.md` + `frontend-design`)*

1. **Semántica nativa antes que ARIA**: usar `<button>`, `<a href>`, `<dialog>`, `<details>`, `<input>`, `<select>` reales. Prohibido `<div onclick>` o `<span onclick>` sin semántica ni soporte de teclado completo.
2. **Teclado y foco**:
   - Todo control alcanzable con `Tab` en orden lógico; `tabindex > 0` prohibido.
   - `:focus-visible` siempre visible con el token de acento (`outline: 2px solid var(--accent); outline-offset: 2px`).
   - Diálogos: atrapar foco, foco inicial adecuado, cerrar con `Escape` y restaurar foco al disparador.
3. **Nombres accesibles y anuncios**:
   - Todo botón de solo icono lleva `aria-label`; todo SVG decorativo lleva `aria-hidden="true"`.
   - Campos de formulario con `<label>` visible (nunca solo `placeholder`), errores vinculados con `aria-describedby` y `aria-invalid="true"`.
   - Estados dinámicos importantes (progreso crítico, errores) anunciados con `aria-live` o `role="status"`; los toasts nunca son el único medio para errores accionables.
4. **Contraste, zoom y redundancia**:
   - Contraste `≥ 4.5:1` en cuerpo y `≥ 3:1` en texto grande e iconos con significado (oscuro y claro).
   - Funcional a `200 %` de zoom sin solapes ni scroll horizontal (`overflow-x: clip`, nunca `hidden` si rompe sticky).
   - El color nunca es el único indicador de estado (emparejar siempre con texto o icono).
5. **Copy UX en español/inglés**:
   - Voz activa y verbos específicos (*"Descargar"*, *"Pegar enlace"*, *"Abrir carpeta"*, *"Actualizar motores"*; nunca *"Enviar"* o *"Procesar"*).
   - Nomenclatura consistente del botón al resultado (*"Pausar"* → *"Pausado"*).
   - Errores con causa real + siguiente paso accionable (nunca *"Oops! Algo salió mal"*).
   - Cero buzzwords (*"fluido"*, *"sin esfuerzo"*, *"potenciado"*).

---

### Pilar 6 — Presupuestos de Rendimiento y Protocolo de Verificación
*(Síntesis de `AGENTS.md` + `docs/performance.md` + `unslop-anything/performance.md`)*

1. **Presupuestos innegociables de SnapVault**:
   - Arranque en frío `< 400 ms` · RAM Rust `< 25 MB` · RAM Total `< 120 MB` · CPU reposo `~0 %` (eventos IPC `≤ 10 Hz`, cero polling).
   - Frontend gzip: JS `< 60 KB`, CSS `< 15 KB`.
   - Cero fuentes remotas · `backdrop-filter` restringido a chapas flotantes (`≤ 8 px`) · virtualización obligatoria en listas largas (`HistoryView`) · `aspect-ratio` fijo en miniaturas (`CLS = 0`).
2. **Protocolo estándar antes de dar por cerrada cualquier pasada UI**:
   1. **Escaneo estático `unslop-anything`**:
      ```powershell
      node "$HOME/.agents/skills/unslop-anything/scripts/detect.js" "ui/src" --platform web --json
      ```
   2. **Chequeos Svelte + Bundle**:
      ```powershell
      npm --prefix ui run check
      npm --prefix ui run build
      ```
   3. **Revisión de pulido y motion**: tabla `Before | After | Why` (`emil-design-eng` / `make-interfaces-feel-better`), reglas `file:line` (`12-principles-of-animation`, `fixing-accessibility`) y autocrítica 6 ejes (`hallmark`: P/H/E/S/R/V `≥ 3`).
   4. **Verificación visual (cuando se ejecute la app/navegador)**: comprobar en claro y oscuro, distintos anchos, zoom 200 %, navegación completa con `Tab` y cámara lenta (`10 %`) en animaciones.
   5. **Regla de veracidad**: nunca marcar rendimiento o checks visuales como aprobados si no se midieron/ejecutaron; documentarlos explícitamente como *Not verified / Not profiled*.

---

## 3. Línea Base Actual Detectada en `ui/src` (Solo Lectura — 2026-11-30)

Resultado inicial de `unslop-anything/scripts/detect.js` sobre 9 archivos en [`ui/src`](../ui/src) (11 señales candidatas a revisar en la próxima pasada de diseño; aún sin modificar código):

| Severidad | Regla | Archivo y líneas | Qué revisaremos cuando se ordene una pasada |
|---|---|---|---|
| Noticeable | `gradient-text` | [`ui/src/app.css:169-170`](../ui/src/app.css#L169-L170) | `.hero-gradient-text` usa `background-clip: text`; evaluar reemplazo por jerarquía tipográfica en color sólido del tema |
| Noticeable | `slop-gradient` | [`ui/src/components/SettingsView.svelte:28`](../ui/src/components/SettingsView.svelte#L28) | Paleta `cyber-indigo` como acento por defecto frente a la identidad real Obsidian-Esmeralda de [`assets/brand/logo.svg`](../assets/brand/logo.svg) |
| Minor | `glow-shadow` | [`ui/src/app.css:234`](../ui/src/app.css#L234) | `.sv-btn-primary` usa `box-shadow` coloreado con `--accent-soft` |
| Minor | `sparkle-icon` | [`ui/src/App.svelte:4`](../ui/src/App.svelte#L4), [`ui/src/App.svelte:514`](../ui/src/App.svelte#L514) | Uso de `Sparkles` como icono; reemplazar por un icono que nombre la acción real |
| Minor | `tracked-caps-label` | [`ui/src/App.svelte:464`](../ui/src/App.svelte#L464), [`527`](../ui/src/App.svelte#L527), [`533`](../ui/src/App.svelte#L533), [`802`](../ui/src/App.svelte#L802), [`891`](../ui/src/App.svelte#L891) | 5 cejillas `text-[10px] tracking-[0.08em] uppercase`; evaluar sentence-case limpio o eliminación donde el contenido ya se explica solo |

*Estado de verificación de esta línea base*: solo análisis estático de código (`Performance: Not profiled`, `Visual screenshots: Not run`).
