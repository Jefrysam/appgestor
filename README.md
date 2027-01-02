# ResourceWatch

Aplicación de escritorio para **Windows** enfocada en la monitorización en tiempo real, el análisis histórico y la generación de recomendaciones informativas de optimización de recursos del sistema.

Construida con **Rust**, **Tauri 2**, **React**, **TypeScript** y **SQLite**.

---

## Principio Arquitectónico

ResourceWatch sigue una arquitectura modular con separación estricta de responsabilidades:

- **Backend en Rust (`src-tauri/`)**: Es el único responsable de interactuar con el sistema operativo Windows (`sysinfo`), persistir métricas y configuraciones locales en SQLite (`rusqlite`), ejecutar el motor heurístico de recomendaciones y exponer comandos/eventos IPC seguros mediante Tauri 2.
- **Frontend en React + TypeScript (`src/`)**: Se encarga exclusivamente de la presentación, la visualización de datos y la experiencia de usuario, comunicándose con Rust a través de `invoke` y `listen` sin acceder directamente al sistema operativo ni a la base de datos.

---

## Stack Tecnológico

| Capa | Tecnologías |
| :--- | :--- |
| **Contenedor nativo** | Tauri 2 (`tauri`, `tauri-build`) |
| **Telemetría del SO** | Rust + `sysinfo 0.33` |
| **Persistencia local** | SQLite integrado (`rusqlite 0.32` con feature `bundled`) |
| **Asincronía y utilidades** | `tokio`, `serde`, `serde_json`, `chrono`, `thiserror` |
| **Interfaz de usuario** | React 18, TypeScript, Vite 6, `lucide-react`, CSS nativo |

---

## Estructura del Proyecto

```text
appgestor/
├── index.html                        # Punto de entrada HTML de Vite
├── package.json                      # Dependencias y scripts npm (React, Vite, Tauri CLI)
├── tsconfig.json                     # Configuración estricta de TypeScript
├── vite.config.ts                    # Configuración de Vite para desarrollo con Tauri
├── src/                              # Capa de presentación (React + TypeScript)
│   ├── main.tsx                      # Montaje de la aplicación React
│   ├── App.tsx                       # Estado global de navegación, suscripción IPC y vistas
│   ├── types/
│   │   └── telemetry.ts              # Interfaces TypeScript alineadas con los DTOs de Rust
│   ├── services/
│   │   └── tauriApi.ts               # Cliente IPC (invoke y listen de eventos Tauri)
│   ├── utils/
│   │   └── formatters.ts             # Formateo de bytes, tiempo activo, fechas, frecuencias y tonos
│   ├── styles/
│   │   └── app.css                   # Sistema de estilos oscuro, rejillas, tablas y tarjetas
│   ├── components/
│   │   ├── Sidebar.tsx               # Navegación lateral e información del equipo/uptime
│   │   └── UsageChart.tsx            # Gráfica SVG interactiva dual (CPU % y RAM %)
│   └── views/
│       ├── DashboardView.tsx         # Resumen en tiempo real, núcleos CPU y top procesos
│       ├── ProcessesView.tsx         # Tabla filtrable y ordenable de procesos activos
│       ├── StorageView.tsx           # Estado de unidades lógicas y volúmenes montados
│       ├── HistoryView.tsx           # Consulta histórica desde SQLite y métricas agregadas
│       ├── RecommendationsView.tsx   # Diagnóstico informativo de optimización
│       └── SettingsView.tsx          # Configuración de muestreo, retención y umbrales
└── src-tauri/                        # Backend nativo (Rust + Tauri 2)
    ├── Cargo.toml                    # Dependencias Rust
    ├── build.rs                      # Script de compilación de Tauri
    ├── tauri.conf.json               # Configuración de ventana, producto e icono
    ├── capabilities/
    │   └── default.json              # Permisos IPC de Tauri 2 para la ventana principal
    └── src/
        ├── main.rs                   # Punto de entrada binario Windows
        ├── lib.rs                    # Inicialización de estado, SQLite y bucle de muestreo
        ├── error.rs                  # Tipo AppError serializable para comandos Tauri
        ├── domain/
        │   ├── mod.rs
        │   └── models.rs             # DTOs (SystemSnapshot, ProcessInfo, AppSettings, etc.)
        ├── monitor/
        │   ├── mod.rs
        │   └── collector.rs          # SystemMonitor: lectura real de CPU, RAM, discos y procesos
        ├── persistence/
        │   ├── mod.rs
        │   └── sqlite.rs             # SqliteRepository: esquema, historial y configuración
        ├── analyzer/
        │   ├── mod.rs
        │   └── recommendations.rs    # Motor de recomendaciones informativas
        └── commands/
            └── mod.rs                # Comandos #[tauri::command] y AppState
```

---

## Funcionamiento de los Componentes

### 1. Backend en Rust (`src-tauri/src/`)

#### `domain/models.rs`
Define los modelos de datos compartidos entre la lógica interna y el frontend, todos serializados con `#[serde(rename_all = "camelCase")]`:
- **`CpuMetrics` y `CpuCoreInfo`**: Modelo del procesador, núcleos físicos y lógicos, porcentaje global, frecuencia media y carga individual por núcleo.
- **`MemoryMetrics`**: Memoria física total, usada, disponible, porcentaje de uso y métricas de memoria virtual (swap/paginación).
- **`StorageDrive`**: Nombre de volumen, punto de montaje (`C:\`, `D:\`, etc.), sistema de archivos (`NTFS`, etc.), tipo (`SSD`, `HDD`, `Desconocido`), capacidad total/usada/disponible e indicador de unidad extraíble.
- **`ProcessInfo`**: PID, nombre, porcentaje de CPU normalizado, memoria en bytes y porcentaje, lectura/escritura de disco, estado, ruta del ejecutable y banderas calculadas (`is_high_cpu`, `is_high_memory`, `is_high_consumption`).
- **`SystemSnapshot`**: Fotografía completa del sistema en un instante dado, incluyendo nombre de equipo, versión de Windows, `uptime_seconds` y los 8 procesos de mayor impacto (`top_processes`).
- **`HistorySummary` y `HistoryPoint`**: Serie temporal consultada desde SQLite junto con promedios y máximos de CPU y RAM.
- **`OptimizationRecommendation`**: Recomendación clasificada por severidad (`Critical`, `Warning`, `Info`, `Optimal`) y categoría (`Cpu`, `Memory`, `Storage`, `Processes`, `System`), con descripción, impacto, proceso relacionado opcional y lista de acciones sugeridas.
- **`AppSettings`**: Intervalo de muestreo, horas de retención y umbrales de alerta para CPU, RAM y disco.

#### `monitor/collector.rs` (`SystemMonitor`)
Encapsula las llamadas reales al sistema operativo mediante `sysinfo`:
- Mantiene una instancia persistente de `System` y `Disks` junto con `last_cpu_refresh` para respetar `MINIMUM_CPU_UPDATE_INTERVAL` y calcular deltas precisos entre lecturas.
- **Normalización de CPU por proceso**: `sysinfo` reporta el uso de CPU por proceso en relación con un único núcleo (pudiendo superar el 100% en procesadores multinúcleo). `SystemMonitor` divide dicho valor entre el número de núcleos lógicos para mostrar un porcentaje `0–100%` coherente con el Administrador de tareas de Windows, además de filtrar el proceso inactivo del sistema (`PID 0`).
- Expone `collect_snapshot`, `collect_processes` y `collect_storage`.

#### `persistence/sqlite.rs` (`SqliteRepository`)
Gestiona la base de datos local `resourcewatch.db` (ubicada en `app_data_dir` de Tauri) en modo `WAL` (`PRAGMA journal_mode = WAL`):
- **Tabla `metric_history`**: Almacena `timestamp`, `cpu_percent`, `ram_used_bytes`, `ram_total_bytes`, `ram_percent`, `top_process_name`, `top_process_cpu` y `process_count`, con índice en `timestamp` para consultas rápidas por ventana horaria.
- **Tabla `settings`**: Almacena una única fila (`id = 1`) con las preferencias locales del usuario, inicializada con valores por defecto (`sampling_interval_secs = 3`, `retention_hours = 24`, `cpu_high_threshold_percent = 15.0`, `memory_high_threshold_mb = 512`, `disk_warning_threshold_percent = 85.0`).
- Incluye validación de rangos antes de guardar (`validate_settings`) y métodos `query_history`, `prune_history` y `clear_history`.

#### `analyzer/recommendations.rs` (`generate_recommendations`)
Analiza de forma determinista el `SystemSnapshot` actual, la lista de `ProcessInfo`, el `HistorySummary` de la última hora y `AppSettings`:
- **CPU**: Alerta crítica si la CPU actual supera el `85%` o el promedio reciente supera el `75%` (con al menos 5 muestras); advertencia a partir del `65%`.
- **Memoria RAM y Swap**: Alerta crítica si la RAM supera el `88%`, advertencia desde el `75%` e información adicional si la memoria virtual (paginación) supera el `65%`.
- **Almacenamiento**: Revisa cada unidad montada frente al `92%` (crítico) y al umbral configurado `disk_warning_threshold_percent` (advertencia).
- **Procesos destacados**: Identifica hasta los 3 principales procesos que superan los umbrales de CPU o memoria e informa de forma no destructiva qué revisar.
- **Tiempo de actividad**: Sugiere un reinicio completo si el equipo supera los 7 días encendido sin reiniciar.
- **Estado óptimo**: Si no hay alertas críticas ni advertencias, emite una tarjeta `Optimal` confirmando el equilibrio del sistema.

#### `commands/mod.rs` y `lib.rs`
- **`AppState`**: Estado compartido gestionado por Tauri con `monitor: Mutex<SystemMonitor>` y `repo: SqliteRepository`.
- **Comandos expuestos**:
  - `get_system_snapshot`
  - `get_processes`
  - `get_storage_info`
  - `get_history(hours)`
  - `get_recommendations`
  - `get_settings`
  - `update_settings(settings)`
  - `clear_history`
- **Muestreador en segundo plano (`lib.rs`)**: Al iniciar la aplicación, se lanza una tarea asíncrona (`tauri::async_runtime::spawn`) que cada `sampling_interval_secs` recolecta un `SystemSnapshot`, lo guarda en SQLite, emite el evento `telemetry-updated` hacia React y ejecuta `prune_history` periódicamente cada 60 ciclos.

---

### 2. Frontend en React + TypeScript (`src/`)

#### Comunicación y Tipos
- **`src/types/telemetry.ts`**: Define las interfaces equivalentes a los DTOs de Rust.
- **`src/services/tauriApi.ts`**: Centraliza todas las llamadas `invoke` hacia los comandos Tauri y la suscripción `onTelemetryUpdated` al evento `telemetry-updated`.
- **`src/App.tsx`**: Carga el snapshot inicial y la configuración, escucha `telemetry-updated` para mantener un buffer en memoria de los últimos 24 puntos en tiempo real (`liveTrend`), y gestiona la carga bajo demanda de procesos, historial y recomendaciones según la pestaña activa.

#### Componentes y Vistas
- **`Sidebar.tsx`**: Barra lateral fija con navegación entre las 6 secciones, insignia numérica con la cantidad de procesos de consumo elevado y pie con nombre del equipo, versión de Windows y tiempo activo.
- **`UsageChart.tsx`**: Gráfica SVG responsiva de doble línea (`CPU %` y `RAM %`) con rejilla porcentual e inspección interactiva por cursor (tooltip en cabecera con hora exacta y porcentajes).
- **`DashboardView.tsx`**: Tarjetas KPI principales, gráfica de tendencia en tiempo real, tabla resumida de procesos con mayor impacto y cuadrícula de carga por núcleo lógico.
- **`ProcessesView.tsx`**: Buscador por nombre o PID, ordenación ascendente/descendente por columna (`Proceso`, `PID`, `CPU %`, `Memoria RAM`), filtro **Solo consumo elevado** y etiquetas `CPU Alto` / `RAM Alta`.
- **`StorageView.tsx`**: Tarjetas por unidad montada con tipo (`SSD`/`HDD`), sistema de archivos, barras de ocupación y estado según el umbral configurado.
- **`HistoryView.tsx`**: Selector de rango (`Última hora`, `6 horas`, `24 horas`, `7 días`), KPIs agregados (promedios y picos máximos), gráfica histórica y tabla de las 20 muestras más recientes.
- **`RecommendationsView.tsx`**: Tarjetas codificadas por severidad con descripción, impacto, proceso relacionado y lista de acciones sugeridas en Windows.
- **`SettingsView.tsx`**: Formulario reactivo para editar intervalo de muestreo, retención y umbrales, más acción para vaciar la tabla `metric_history` en SQLite.

---

## Flujo de Datos

```text
[Windows OS]
     │  (sysinfo)
     ▼
[SystemMonitor (Rust)] ──► [SqliteRepository (resourcewatch.db)]
     │                                    │
     ├──► evento "telemetry-updated" ─────┼──► [React UI (App.tsx & Vistas)]
     │                                    │
     └──► [generate_recommendations] ◄────┘ (consultas invoke bajo demanda)
```

---

## Requisitos y Ejecución

### Requisitos en Windows
- **Node.js** y **npm**
- **Rust** (`rustup`, `cargo`, `rustc`) con toolchain `x86_64-pc-windows-msvc`
- **Visual Studio Build Tools** (C++ x64/x86) y **WebView2** (incluido en Windows 10/11)

### Comandos principales
Desde la raíz del proyecto (`c:\Users\Jefry\Documents\proyectos\appgestor`):

```powershell
# Instalar dependencias frontend
npm.cmd install

# Ejecutar la aplicación de escritorio en modo desarrollo
npm.cmd run tauri dev

# Compilar y verificar tipos del frontend (TypeScript + Vite)
npm.cmd run build

# Ejecutar pruebas unitarias del backend Rust (SQLite y analizador)
cd src-tauri
cargo test

# Generar el ejecutable e instalador de producción para Windows
npm.cmd run tauri build
```
