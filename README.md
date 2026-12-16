# timetabling

Explorador web de la estructura temporal de una jornada y base de un modelo
institucional para planificación académica y análisis de capacidad.

- Backend: Rust + Axum.
- Core: `temporal`, `institution`, `workspace`, `assignment`, `evaluation`.
- Frontend: React + Vite + TypeScript + Tailwind CSS v4.

El modelo de dominio está documentado en
[`docs/domain-spec.md`](docs/domain-spec.md). Es un modelo **paramétrico**:
se construye desde biblioteca (constructores y `Institution::builder`) o
mediante parámetros de API/UI, sin importación de archivos. Incluye entidades
institucionales (áreas, materias, cohortes, grupos, secciones, docentes y
espacios), calendario semanal con bloques reservados, excepciones por sección,
reglas duras de validación y una capa de evaluación con carga docente,
utilización, cobertura de demanda y cotas de disponibilidad. La capacidad
institucional todavía no está implementada: las cotas actuales solo consideran
disponibilidad de recursos y no compatibilidad, demanda ni restricciones.

La interfaz web usa un **navbar superior** y una vista **Resumen tipo bento**
como landing, con un seed paramétrico de ULSA editable. Las secciones son
`Calendario`, `Académico`, `Recursos`, `Plan semanal` y `Análisis`; la grilla
es una vista derivada del calendario del workspace. El backend persiste el
workspace en una base SQLite local (configurable con `TIMETABLING_DB`,
por defecto `timetabling.sqlite`):

```http
GET  /api/v1/workspace
PUT  /api/v1/workspace
POST /api/v1/workspace/reset
```

Los horarios en `docs/as-is/` son únicamente material de análisis de
referencia; no forman parte del runtime ni de la entrada del sistema.

## Desarrollo

Con Make:

```bash
make dev
```

Levanta Axum en `http://127.0.0.1:3000` y Vite en `http://127.0.0.1:5173`.

También se pueden levantar por separado:

```bash
make backend
make frontend
```

O manualmente:

```bash
cargo run
```

```bash
cd web
pnpm install
pnpm dev
```

## Producción

```bash
cd web
pnpm build
cd ..
cargo run --release
```

Axum sirve `web/dist` y la API en `/api/v1` en `http://127.0.0.1:3000`.

## Comandos

El Makefile es intencionalmente mínimo:

```bash
make help       # lista los comandos
make install    # instala dependencias del frontend
make dev        # levanta backend y frontend
make backend    # solo Axum
make frontend   # solo Vite
make build      # build frontend + Rust release
```

Tests y limpieza se ejecutan directamente:

```bash
cargo test
cd web && pnpm check
```

```bash
cargo clean
rm -rf web/dist
```

## API

```http
GET  /api/v1/health
GET  /api/v1/workspace
PUT  /api/v1/workspace
POST /api/v1/workspace/reset
```

- `GET /api/v1/workspace` devuelve `id`, `name`, `storage` (`sqlite` o
  `memory`), `revision`, `provenance` (metadata sidecar), `parameters`
  (institución + plan) y `results` derivados: `temporal` (bloques/reporte de la
  jornada base y días activos), `validation`, `schedule` y `evaluation`.
  `evaluation.availabilityBounds` es una cota de disponibilidad, no capacidad
  institucional.
- El calendario se parametriza con una **jornada base**, `excludedWeekdays`
  (universo lunes–domingo) y `reserved` generales.
- `PUT /api/v1/workspace` recibe `{ name?, expectedRevision, parameters }`.
  La revisión se comprueba condicionalmente en el repositorio; si no coincide
  responde `409 workspace_conflict` sin sobrescribir.
- `POST /api/v1/workspace/reset` restaura el seed paramétrico de ULSA.
- El workspace persistido usa un documento con `schemaVersion` y migración al
  cargar datos legacy; ver `docs/model-review.md` para definiciones y límites.

Ejemplo:

```bash
curl http://127.0.0.1:3000/api/v1/workspace | jq '.results.temporal.activeDays'
```
