# ADR-0005: Stack Frontend — Svelte 5 (Runes), Tailwind CSS v4 y Animaciones GPU sin Coste de RAM

- **Estado**: Aceptado
- **Fecha**: 2026-11-17

## Contexto
La interfaz debe ofrecer un acabado visual de nivel estudio de diseño en Windows 11 (paletas modernas en tendencia, juegos tipográficos, microinteracciones táctiles, iconos reactivos y animaciones de scroll), manteniendo un bundle inicial `< 60 KB gzip` JS y `< 15 KB gzip` CSS, y consumo mínimo de RAM en WebView2.

## Opciones Evaluadas (a 17/11/2026)
1. **Svelte `5.57.3` (Runes) + `@sveltejs/vite-plugin-svelte 7.3.1`**
   - Compilador AOT sin Virtual DOM, señales granulares (`$state`, `$derived`, `$effect`), estilos CSS con *scoping* en tiempo de compilación (0 bytes de runtime CSS-in-JS) y madurez total en su rama estable 5.x.
   - Validación empírica en Fase 0: **23.08 KB gzip JS** y **3.42 KB gzip CSS** (holgadamente por debajo de los límites de 60 KB y 15 KB).
2. **SolidJS `2.0.0` + `vite-plugin-solid 2.11.16`**
   - Excelente reactividad fina, pero `2.0.0` acaba de estrenar ciclo mayor con ecosistema de librerías aún en transición y requiere solución separada para CSS con ámbito por componente.

## Decisión
Adoptar **Svelte `5.57.3` + TypeScript `6.0.3` (`strict`, compatible con `svelte-check 4.7.8`) + Vite `8.3.8` + Tailwind CSS `4.3.5` + `@lucide/svelte 1.74.0`**:
- **Prohibido barrel import de iconos**: Importar siempre sub-rutas directas (`@lucide/svelte/icons/download`, etc.) para compilación instantánea y tree-shaking perfecto.
- **Diseño Visual y Tipografía Cero-RAM**:
  - Paletas perceptuales en `oklch()` con soporte nativo `light-dark()` sobre fondo **Mica** y 4 temas de acento modernos seleccionables (*Cyber Indigo*, *Emerald Pulse*, *Sunset Coral*, *Obsidian Cyan*).
  - Trío tipográfico del sistema Windows 11 (0 KB de descarga de fuentes): `Segoe UI Variable Display` (títulos editoriales), `Segoe UI Variable Text` (interfaz) y `Cascadia Code` con `font-variant-numeric: tabular-nums` (velocidades, porcentajes, ETA).
- **Animaciones Avanzadas sin Hilos JS**:
  - *Scroll-Driven Animations* CSS nativas (`animation-timeline: scroll()` y `view()`), entradas con `@starting-style`, `content-visibility: auto` y virtualización de ventana deslizante en el Historial para soportar +10.000 elementos con `< 50` nodos DOM vivos.
  - Respeto total a `prefers-reduced-motion: reduce` y WCAG 2.2 AA.
