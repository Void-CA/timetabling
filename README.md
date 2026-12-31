# timetabling

Generador de la **oferta horaria inscribible de ULSA**: deriva las materias del
cuatrimestre de la malla curricular, recibe la demanda esperada por materia,
año y turno, genera grupos, permite asignar docente, aula y horario, valida las
reglas institucionales y exporta la oferta en XLSX.

- Backend: Rust + Axum.
- Core: `temporal`, `institution`, `workspace`, `assignment`, `evaluation`.
- Frontend: React + Vite + TypeScript + Tailwind CSS v4.

El modelo de dominio está documentado en
[`docs/domain-spec.md`](docs/domain-spec.md) (v0.7, modelo ULSA de oferta) y la
dirección de producto en
[`docs/product-direction.md`](docs/product-direction.md).

## Flujo

La interfaz principal es un **flujo guiado de Oferta** con cuatro pasos:

1. **Demanda**: selector del cuatrimestre de la oferta (1º/2º/3º; el 5º año
   solo aparece en 1º) y materias derivadas de la malla para ese cuatrimestre.
   Se cargan solo estudiantes y turnos por materia + año; una materia compartida
   por carreras en el mismo año y cuatrimestre tiene una única demanda.
2. **Grupos**: previsualizar y aplicar la generación desde la demanda; los IDs
   son `{materia}-A{año}-G{n}` y los ajustes finos quedan ocultos hasta abrirlos.
3. **Horario**: asignación automática de sesiones pendientes, diagnóstico de
   incidencias y ajuste manual opcional.
4. **Exportar**: descargar `oferta-ulsa.xlsx` cuando la oferta está completa y
   válida.

La navegación superior queda en `Oferta` y `Configuración` (Académico, Docentes,
Espacios, Calendario). `Académico` reúne la **Malla curricular** (carreras con
estructura fija ULSA de 4 años × 3 cuatrimestres + 5º año solo 1º cuatrimestre,
y vista DAG de prerrequisitos) y el **Catálogo de materias y áreas**.
Configuración también incluye las plantillas de importación por sección, la
importación avanzada CSV/TSV y la acción para empezar desde cero.

## Desarrollo

Con Make:

```bash
make dev
```

Levanta Axum en `http://127.0.0.1:3000` y Vite en `http://127.0.0.1:5173`.

También:

```bash
make backend
make frontend
```

o manualmente `cargo run` y `cd web && pnpm dev`.

## Producción

```bash
cd web && pnpm build && cd ..
cargo run --release
```

Axum sirve `web/dist` y la API en `/api/v1`. La persistencia usa SQLite local
(`TIMETABLING_DB`, por defecto `timetabling.sqlite`).

## Comandos

```bash
make help
make install
make build
cargo test
cd web && pnpm check
```

## API

```http
GET  /api/v1/health
GET  /api/v1/workspace
PUT  /api/v1/workspace
POST /api/v1/workspace/reset
POST /api/v1/workspace/blank
POST /api/v1/workspace/generate/groups
POST /api/v1/workspace/assign
POST /api/v1/workspace/new-period
GET  /api/v1/workspace/offer.xlsx
POST /api/v1/workspace/import
POST /api/v1/workspace/dataset-imports/{dataset}
GET  /api/v1/import/datasets
GET  /api/v1/import/datasets/{dataset}/template
```

- `GET /api/v1/workspace` devuelve `parameters` (institución + plan) y
  `results` derivados: `temporal`, `validation`, `schedule`, `evaluation`.
  `parameters.institution` incluye `calendar`, `offerTerm` (1–3),
  `maxGroupSize`, `areas`, `subjects` (con `weeklyPeriods` y `requiredKind`),
  `programs` (carreras con `planName`), `curriculum` (materias por `year` 1–5 y
  `term` 1–3, con `prerequisites`; año 5 solo admite `term = 1`), `spaces` (con
  `kind`), `teachers`, `demands` (`subjectId`, `year`, `shift`, `students`) y
  `groups` (`id`, `subjectId`, `year`, `shift`, `students`, `weeklyPeriods`,
  `teacherId`, `requiredKind`, `enrolledStudents`, excepciones). Los tipos de
  espacio son `aula`, `taller-electromecanica`, `salon-computo`,
  `laboratorio-robotica`, `laboratorio-electronica` y `taller-dibujo`.
- `PUT /api/v1/workspace` recibe `{ name?, expectedRevision, parameters }`.
  Revisión obsoleta → `409 workspace_conflict`.
- `POST /api/v1/workspace/generate/groups` recibe `{ expectedRevision, dryRun }`
  y genera grupos desde la demanda usando `maxGroupSize` acotado por la
  capacidad máxima de aulas del tipo requerido.
- `POST /api/v1/workspace/assign` recibe `{ expectedRevision, dryRun }` y
  completa las sesiones sin ubicar con docente, aula y horario; devuelve preview
  con cambios y advertencias de lo que no pudo ubicar.
- `POST /api/v1/workspace/new-period` recibe `{ expectedRevision }`, conserva
  catálogo, disponibilidad y demanda, y limpia grupos y plan semanal (sigue
  disponible en la API; la UI simplifica el manejo del cuatrimestre con
  `offerTerm`).
- `GET /api/v1/workspace/offer.xlsx` exporta la oferta (una fila por sesión con
  código y nombre de materia, carrera(s), año, cuatrimestre, grupo, turno,
  docente, día, horas, aula y cupo). Si hay incidencias responde error
  `offer_not_ready`.
- `POST /api/v1/workspace/import` con `target` en `areas`, `subjects`,
  `programs`, `curriculum`, `spaces`, `teachers`, `demands`, `enrollments`,
  `availability`.
- Conjuntos de adquisición: Malla curricular, Docentes, Espacios, Materias,
  Demanda, Disponibilidad e Inscripción real.
- `evaluation.occupancy` reporta ocupación real por grupo (`pending`,
  `balanced`, `overCapacity`, `underCapacity`).
- `POST /api/v1/workspace/reset` restaura el seed ULSA; `blank` crea un catálogo
  vacío con calendario predeterminado.
- El documento persistido usa `schemaVersion = 6` con migración desde
  v0/v1/v2/v3/v4/v5 (el plano espacial anterior se reemplaza por una cuadrícula
  de celdas, los tags libres por el enum de tipo de espacio, las carreras/malla
  se agregan vacías antes de v5 y v5→v6 adopta la estructura fija ULSA con
  `offerTerm`, `year`/`term` y año en demanda/grupo).
