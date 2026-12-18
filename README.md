# timetabling

Explorador web de la estructura temporal de una jornada y base de un modelo
institucional para planificación académica y análisis de capacidad.

- Backend: Rust + Axum.
- Core: `temporal`, `institution`, `workspace`, `assignment`, `evaluation`.
- Frontend: React + Vite + TypeScript + Tailwind CSS v4.

El modelo de dominio está documentado en
[`docs/domain-spec.md`](docs/domain-spec.md) (v0.4). Es un modelo **paramétrico
y aplicable a distintas instituciones**: se construye desde biblioteca
(constructores y `Institution::builder`) o mediante parámetros de API/UI,
incluyendo importación masiva CSV/TSV como operación explícita del usuario con
preview, validación y procedencia (los archivos de `docs/as-is/` no son fuente
del runtime). Incluye entidades institucionales (áreas, materias, programas,
planes de estudio con niveles genéricos, cohortes, grupos, secciones, docentes
y espacios), calendario semanal con bloques reservados, excepciones por sección,
política de sesiones configurable, reglas duras de validación y una capa de
evaluación con carga docente, utilización, cobertura de demanda y cotas de
disponibilidad. La capacidad institucional todavía no está implementada: las
cotas actuales solo consideran disponibilidad de recursos y no compatibilidad,
demanda ni restricciones. La generación automática cubre grupos y secciones a
partir de matrícula y planes; la asignación automática de tiempo/recursos sigue
pendiente.

La interfaz web usa un **navbar superior** y una vista **Resumen tipo bento**
como landing, con un seed paramétrico de ULSA editable. Las secciones son
`Calendario`, `Académico`, `Recursos`, `Plan semanal` y `Análisis`; la grilla
es una vista derivada del calendario del workspace. En `Calendario` se edita la
política de sesiones; en `Académico` están áreas, materias, planes de estudio,
cohortes, grupos, secciones e importación masiva. La generación de grupos y
secciones se previsualiza y aplica desde `Grupos` y `Secciones`. El backend
persiste el workspace en una base SQLite local (configurable con
`TIMETABLING_DB`, por defecto `timetabling.sqlite`):

```http
GET  /api/v1/workspace
PUT  /api/v1/workspace
POST /api/v1/workspace/reset
POST /api/v1/workspace/generate/groups
POST /api/v1/workspace/generate/sections
POST /api/v1/workspace/import
```

Los horarios en `docs/as-is/` son únicamente material de análisis de
referencia; no forman parte del runtime ni del formato de importación.

## Generación e importación

- **Grupos**: cada cohorte con `students` declarado se reparte en grupos
  balanceados según `maxGroupSize` (o una cantidad fija opcional por cohorte).
  Regenerar actualiza tamaños, crea/elimina grupos generados no referenciados y
  avisa si un grupo referenciado impide reducir la cohorte.
- **Secciones**: por cada cohorte vinculada a un plan/nivel se crea una sección
  por materia del nivel (o una por grupo si la entrada curricular tiene
  `splitByGroup`). Los IDs son estables y se conservan docente, irregulares y
  excepciones de la sección existente.
- **Importación**: las plantillas y ejemplos están en la pestaña `Importar` de
  `Académico`; se puede pegar desde una hoja de cálculo (TSV) o cargar CSV.
  La importación no elimina entidades ausentes y registra la procedencia como
  `institutionalDocument`.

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
POST /api/v1/workspace/generate/groups
POST /api/v1/workspace/generate/sections
POST /api/v1/workspace/import
```

- `GET /api/v1/workspace` devuelve `id`, `name`, `storage` (`sqlite` o
  `memory`), `revision`, `provenance` (metadata sidecar), `parameters`
  (institución + plan) y `results` derivados: `temporal` (bloques/reporte de la
  jornada base y días activos), `validation`, `schedule` y `evaluation`.
  `evaluation.availabilityBounds` es una cota de disponibilidad, no capacidad
  institucional.
- `parameters.institution` incluye `sessionPolicy` (`layoutRules`,
  `maxSessionPeriods`, `alignedStartPeriods`, `allowBreakCrossing`,
  `allowEatingBreakCrossing`, `distinctDaysThreshold`), `programs`,
  `studyPlans`, `curriculum` y cohortes con `studyPlanId`/`level`/`students`
  opcionales. Los defaults de `sessionPolicy` reproducen el perfil ULSA.
- El calendario se parametriza con una **jornada base**, `excludedWeekdays`
  (universo lunes–domingo) y `reserved` generales.
- `PUT /api/v1/workspace` recibe `{ name?, expectedRevision, parameters }`.
  La revisión se comprueba condicionalmente en el repositorio; si no coincide
  responde `409 workspace_conflict` sin sobrescribir.
- `POST /api/v1/workspace/generate/groups` recibe
  `{ expectedRevision, maxGroupSize, groupCounts?, dryRun }` y reparte la
  matrícula de cada cohorte en grupos balanceados con IDs estables
  `{cohorte}-gNN`. Con `dryRun: true` devuelve solo la previsualización.
- `POST /api/v1/workspace/generate/sections` recibe
  `{ expectedRevision, dryRun }` y genera secciones desde los planes, cohortes
  y grupos, conservando docente y excepciones ya configurados.
- `POST /api/v1/workspace/import` recibe
  `{ expectedRevision, target, format?, content, dryRun, sourceReference? }`.
  `target` acepta `areas`, `subjects`, `spaces`, `teachers`, `programs`,
  `study_plans`, `curriculum` y `cohorts`; el contenido puede ser CSV o TSV y
  se inserta/actualiza por clave con validación, preview y procedencia.
- `POST /api/v1/workspace/reset` restaura el seed paramétrico de ULSA.
- El workspace persistido usa un documento con `schemaVersion` y migración al
  cargar datos legacy; ver `docs/model-review.md` para definiciones y límites.

Ejemplo:

```bash
curl http://127.0.0.1:3000/api/v1/workspace | jq '.results.temporal.activeDays'
```
