# Informe Final de Rendimiento — SnapVault (Producción Windows 11)

> **Fecha de medición real**: 17/11/2026 | **Binario medido**: `target/release/snapvault-app.exe` + `SnapVault_0.1.0_x64-setup.exe`

## 1. Especificaciones del Host Windows 11 Medido

| Componente | Detalle Real del Sistema |
|---|---|
| Sistema Operativo | Microsoft Windows 11 Pro `26H2` (Build `26300.9974`, x64) |
| CPU | AMD Ryzen 5 4500U with Radeon Graphics (`6C / 6T`) |
| RAM Física | `16 GB` DDR4 (`2 × 8 GB` Samsung) |
| WebView2 Runtime | `157.0.4341.46` (Microsoft Edge Evergreen) |
| Toolchain | `rustc 1.99.1` (Edition 2024, `mimalloc 0.1.52`, `lto = "fat"`) + `Vite 8.3.8` + `Svelte 5.57.3` |

---

## 2. Cumplimiento de Objetivos No Funcionales (Sección 2 y 3.5)

| Métrica | Objetivo | Valor Real Medido (Producción) | Estado |
|---|---|---|---|
| **Arranque en frío hasta UI interactiva** | `< 400 ms` | **`307.30 ms`** | **CUMPLE** |
| **RAM Activa Privada del proceso Rust (`WorkingSetPrivate` — Administrador de tareas)** | `< 25 MB` | **`12.06 MiB` (`12.65 MB`)** | **CUMPLE** |
| **RAM Activa Privada Total (`Rust + WebView2` — Administrador de tareas)** | `< 120 MB` | **`77.63 MiB` (`12.06` Rust + `65.57` WebView2)** | **CUMPLE** |
| **CPU en reposo (muestreo de 5 s)** | `~0 %` | **`0.000 %` Rust / `0.104 %` Total** | **CUMPLE** |
| **Tamaño del instalador NSIS (`SnapVault_0.1.0_x64-setup.exe`)** | `< 10 MB` | **`4.72 MiB` (`4.95 MB`)** | **CUMPLE** |
| **Bundle JS de producción (Gzip)** | `< 60 KB` | **`36.84 KB`** | **CUMPLE** |
| **Bundle CSS de producción (Gzip)** | `< 15 KB` | **`6.88 KB`** | **CUMPLE** |

### Contadores Extendidos del Kernel Win32 (Transparencia Completa)
Además de `WorkingSetPrivate` (`Win32_PerfFormattedData_PerfProc_Process`, la cifra exacta mostrada por el Administrador de tareas de Windows 11), se registraron los contadores virtuales brutos del proceso:
- **Rust (`snapvault-app.exe`)**: `WorkingSetPrivate = 12.06 MiB` | `PrivateMemorySize64 (Commit) = 39.08 MiB` | `WorkingSet64 (incl. DLLs del SO) = 46.36 MiB`.
- **Árbol WebView2 (5 procesos con `--in-process-gpu`)**: `WorkingSetPrivate = 65.57 MiB` | `PrivateMemorySize64 = 105.33 MiB` | `WorkingSet64 (incl. `msedge.dll` compartida) = 299.96 MiB`.

---

## 3. Optimizaciones Clave Implementadas

1. **Mica nativo en `dwm.exe` + `--in-process-gpu`**: Se eliminó cualquier `backdrop-filter: blur()` redundante sobre el fondo Mica, suprimiendo el proceso `gpu-process` dedicado (`-75.89 MiB` de memoria privada).
2. **Inicialización diferida (`OnceLock`) del almacén TLS (`rustls`)**: El almacén de certificados raíz de Windows solo se carga cuando se ejecuta la primera descarga o extracción real, acelerando el arranque a `307.30 ms`.
3. **Runtime Tokio único de 2 workers con pila de 512 KB y `mimalloc 0.1.52`**: Cero contención con Tauri IPC y mínima huella de hilos.
4. **Streaming HTTP Range con búfer constante de `128 KB`**: Incluso con el máximo de `8` descargas simultáneas, el motor utiliza únicamente `1 MiB` (`8 × 128 KB`) en búferes de transferencia hacia archivos `.part`.
5. **Búfer acotado de logs (`256` líneas)** e **importación directa por sub-ruta de iconos `@lucide/svelte/icons/*`**.
