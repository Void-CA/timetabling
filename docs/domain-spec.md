# Modelo ULSA — generador de oferta (v0.7)

Especificación de dominio del generador de **oferta horaria inscribible** de
ULSA. El modelo está adaptado a ULSA y ya no pretende representar cualquier
institución: las reglas de sesión y la estructura académica de la malla son
fijas; la elegibilidad, el avance y la inscripción viven en el sistema de la
universidad.

## 1. Propósito y flujo

```text
malla curricular + cuatrimestre de la oferta
        │
        ▼
demanda esperada por materia + año + turno
        │
        ▼
grupos ofertados (cupo, docente, sesiones)
        │
        ▼
plan semanal válido
        │
        ▼
exportación XLSX de la oferta para inscripción
```

La universidad resuelve elegibilidad, prerrequisitos e inscripción. Nosotros
recibimos la malla curricular y cuántos estudiantes se esperan por materia, año
y turno en el cuatrimestre de la oferta, generamos los grupos y asignamos
docente, aula y horario. El sistema de inscripción publica después la oferta:
código de materia, carrera(s), año, cuatrimestre, grupo, turno, docente, día,
inicio, fin, aula y cupo.

Un workspace representa una oferta de un cuatrimestre (`offer_term` 1–3).
Múltiples períodos simultáneos quedan fuera de esta etapa.

## 2. Entidades

### 2.1 Catálogo institucional

- `Area`: área de conocimiento para habilitación docente y clasificación de
  materias.
- `Subject`: `id`, `name`, `area_id`, `weekly_periods` (carga semanal) y
  `required_kind` (tipo de espacio requerido por defecto al generar grupos).
  Es un catálogo único compartido entre carreras.
- `Program`: carrera con su plan activo: `id`, `name` y `plan_name`. La
  estructura ULSA es fija: 4 años con 3 cuatrimestres cada uno y un único
  cuatrimestre (el 1º) en 5º año; son 13 posiciones en total. No hay
  `term_label`, `term_count` ni nivel genérico.
- `CurriculumEntry`: ubicación de una materia en la malla de una carrera:
  `program_id`, `subject_id`, `year` (1–5), `term` (1–3; año 5 solo `term = 1`)
  y `prerequisites` (materias del mismo plan que deben aprobarse antes). El
  conjunto de prerrequisitos por carrera forma un DAG sin ciclos.
- `SpaceKind`: enum cerrado de tipo de espacio: `aula`,
  `taller-electromecanica`, `salon-computo`, `laboratorio-robotica`,
  `laboratorio-electronica` y `taller-dibujo`.
- `Teacher`: identidad, `areas` habilitadas, disponibilidad opcional y
  `max_weekly_periods` opcional (tope duro).
- `Space`: identidad, capacidad, `kind` (un único `SpaceKind`) y
  disponibilidad opcional.
- `Calendar` (`WeekCalendar`): jornada base, días excluidos y reservas.
- `max_group_size`: parámetro global de cupo recomendado por grupo.

### 2.2 Planificación

- La oferta tiene un único `offer_term` (1–3). Las materias activas se derivan
  de la malla: entradas con `entry.term == offer_term`. El 5º año solo tiene
  `term = 1`, por lo que solo se activa cuando `offer_term = 1`.
- `Demand`: `subject_id`, `year`, `shift`, `students`. Clave única por materia,
  año y turno dentro del cuatrimestre activo. Una misma materia en el mismo año
  y cuatrimestre compartida por varias carreras genera una única demanda; si
  cambia el año, es una demanda separada. No se derivan estudiantes de cohortes
  ni se valida elegibilidad.
- `Group`: grupo ofertado de una materia. Campos: `id`, `subject_id`, `year`,
  `shift`, `students` (cupo), `weekly_periods`, `teacher_id` opcional,
  `required_kind`, `enrolled_students` opcional (inscriptos reales),
  `session_layout_override` opcional, `allow_same_day_sessions` y
  `exception_reason`.
- `WeeklyPlan`: asignaciones `{ group_id, session_index, weekday, start,
  space_id, teacher_id }`.

### 2.3 Grupos

- La numeración es `{subject_id}-A{year}-G{n}`, secuencial por materia y año a
  través de todos sus turnos; el turno es un atributo del grupo.
- `n = ceil(students / max_group_size)` por demanda, con reparto balanceado: los
  primeros grupos reciben un estudiante más. Cada grupo tiene cupo = su tamaño
  objetivo.
- El tamaño máximo efectivo por materia se acota a la capacidad máxima de los
  espacios del tipo requerido, si existe alguno; se emite una advertencia en la
  previsualización cuando se ajusta.
- Al regenerar se conservan docente, excepciones y layout manual de los grupos
  existentes con el mismo ID. Los grupos generados que dejan de corresponder se
  eliminan salvo que estén referenciados por el plan semanal (se conservan con
  advertencia). Los grupos manuales nunca se eliminan.
- La capacidad del aula asignada debe ser `>= students` del grupo.

## 3. Reglas de sesión (fijas, perfil ULSA)

No hay política configurable; las reglas son las observadas en ULSA y solo se
admiten excepciones explícitas por grupo.

- `max_session_periods = 3`: menor cantidad de sesiones posible, reparto
  balanceado, sesiones más largas primero:

  | Períodos semanales | Sesiones |
  |---|---|
  | 1 | `1` |
  | 2 | `2` |
  | 3 | `3` |
  | 4 | `2 + 2` |
  | 5 | `3 + 2` |
  | 6 | `3 + 3` |
  | 7 | `3 + 2 + 2` |

- Sesiones de 2 períodos: inician al comienzo del día o inmediatamente después
  de una pausa (`Break` o `EatingBreak`).
- Pueden cruzar `Break`; nunca cruzan `EatingBreak`.
- Cargas mayores a 3 períodos usan días distintos (máximo una sesión por día),
  salvo `allow_same_day_sessions` en el grupo.
- `teacher_id` es por grupo: todas las sesiones usan el mismo docente; el plan
  no puede mezclar docentes en un grupo.
- Una sesión no puede solaparse con una `ReservedWindow`.
- `session_layout_override` es una excepción explícita: no vacío, valores entre
  1 y 3, y suma exacta de `weekly_periods`.

### 3.1 Asignación automática de sesiones

`POST /workspace/assign` (preview/aplicar con `expectedRevision`) completa las
sesiones sin ubicar mediante una heurística constructiva:

- no reemplaza asignaciones existentes;
- conserva el docente fijo del grupo o el ya usado por sus sesiones;
- si el grupo no tiene docente, elige uno habilitado con menor carga y dentro
  del tope `max_weekly_periods`;
- filtra aulas por capacidad, `required_kind` y disponibilidad;
- elige bloques que cumplen reglas de sesión, reservas y días distintos;
- evita solapes de docente, aula y del propio grupo;
- devuelve cambios propuestos y advertencias para lo que no pudo ubicar.

Las sesiones que no se pueden ubicar quedan pendientes y se reportan en la
previsualización.

## 4. Reglas duras de validación

1. Sin solapamiento de docente.
2. Sin solapamiento de espacio.
3. Disponibilidad declarada de docente y espacio.
4. Capacidad del espacio `>= students` del grupo.
5. El espacio es del tipo requerido por el grupo (`space.kind ==
   group.required_kind`).
6. Docente habilitado en el área de la materia.
7. Reglas de sesión y distribución del grupo (sección 3).
8. Tope duro opcional de carga docente (`max_weekly_periods`).
9. Consistencia de docente por grupo y coincidencia con el docente fijo.
10. Ninguna sesión dentro de una reserva.
11. Toda sesión requerida debe estar ubicada (`unplaced` vacío).

No se valida solapamiento entre grupos de materias distintas: no existe
identidad de estudiantes ni inscripción nominal en el modelo.

## 5. Evaluación

- **Carga docente**: períodos semanales por docente; recomendada 20, alerta por
  encima de 30 (constantes). No invalida el plan.
- **Utilización** de espacios y docentes sobre bloques académicos disponibles.
- **Uso por franja**: `SlotUsage` por bloque y día.
- **Cobertura**: `GroupCoverage` por grupo y `DemandSummary` agregado.
- **Cota de disponibilidad**: `AvailabilityBoundSummary` (solo disponibilidad de
  recursos; no es capacidad institucional).
- **Ocupación real**: `GroupOccupancy` por grupo con inscriptos reales
  (`enrolled_students`): `pending`, `balanced`, `overCapacity` o `underCapacity`
  (más de la mitad del cupo libre). Se usa para revisar ajustes luego de la
  inscripción.

## 6. Adquisición de datos

- Conjuntos XLSX/CSV del catálogo de esquemas: **Malla curricular**,
  **Docentes**, **Espacios**, **Materias**, **Demanda**, **Disponibilidad** e
  **Inscripción real**. La plantilla de Docentes crea áreas faltantes y la de
  Materias también; **Malla curricular** crea carreras, áreas y materias
  faltantes, ubica cada materia por `Año` (1–5) y `Cuatrimestre` (1–3; año 5
  solo 1) en el plan activo e importa prerrequisitos por código (la malla
  resultante debe ser acíclica). **Demanda** incluye `Materia`, `Año` opcional
  (por defecto 1), `Turno` y `Estudiantes`. El tipo de espacio se valida contra
  `SpaceKind`.
- **Disponibilidad** reemplaza las ventanas de un docente o espacio con formato
  `Día HH:MM-HH:MM` separadas por `;` (vacío = sin restricción).
- **Inscripción real** actualiza `enrolled_students` por grupo para el retorno
  posterior a la inscripción.
- Importación heredada por tabla (`POST /workspace/import`): `areas`,
  `subjects`, `programs`, `curriculum`, `spaces`, `teachers`, `demands`,
  `enrollments`, `availability`.
- Toda importación es upsert con diagnóstico, preview y aplicación atómica; no
  elimina entidades ausentes; registra procedencia por fila.

## 7. Persistencia y migración

- `CURRENT_SCHEMA_VERSION = 6`.
- El plano espacial (`spatialLayout`) es una capa visual opcional: una
  cuadrícula `{ columns, rows }` y ubicaciones `{ spaceId, col, row, colSpan,
  rowSpan }` en celdas, sin medida física ni solapamientos. No interviene en
  validación ni evaluación.
- Decodificar un documento v0/v1 migra el modelo:
  - conserva áreas, materias, docentes, espacios y calendario;
  - convierte cada sección antigua en un grupo (`shift = "Diurno"`,
    `students = Σ grupos + irregulares`, mínimo 1);
  - descarta programas, planes, currículo, cohortes y grupos de estudiantes;
  - renombra `section_id` a `group_id` en el plan;
  - deriva una demanda por materia y turno a partir de los grupos convertidos;
  - inicializa `max_group_size = 30` y asigna `weekly_periods = 4` a materias
    sin carga declarada.
- Decodificar un documento v2 descarta el layout espacial de canvas anterior y
  lo reemplaza por la cuadrícula predeterminada (`12×8`) con los espacios sin
  ubicar.
- Decodificar un documento v<4 convierte los tags libres de espacios, materias y
  grupos en un único `SpaceKind`; los tags que no representan un tipo de
  espacio (por ejemplo `proyector`) se descartan y, si no se reconoce ninguno,
  se usa `aula`.
- Decodificar un documento v4 agrega `programs` y `curriculum` vacíos: las
  materias existentes siguen válidas y pueden asignarse luego a una malla.
- Decodificar un documento v5 (o anterior) migra a la estructura fija ULSA:
  agrega `offer_term = 1`, elimina `term_label`/`term_count` de las carreras,
  convierte `level` en `year`/`term` (3 cuatrimestres por año, año 5 solo
  cuatrimestre 1) y agrega `year` a demandas y grupos existentes. Los
  documentos anteriores a v5 reciben primero una malla vacía.
- Versiones futuras desconocidas se rechazan.
- `PUT /workspace` exige `expectedRevision`; conflicto `409 workspace_conflict`.
- `POST /workspace/new-period` conserva catálogo, disponibilidad y demanda,
  limpia grupos y plan semanal y elimina la procedencia de grupos/plan para
  preparar el período siguiente en el mismo workspace.

## 8. Fuera de alcance

- Cohortes, inscripción, avance de estudiantes y elegibilidad. La malla sí
  deriva las materias activas y la demanda del cuatrimestre de la oferta; el DAG
  de prerrequisitos debe ser acíclico, pero no restringe la generación de
  grupos ni la asignación de horarios.
- Identidad de estudiantes, cupos por alumno y conflictos de horario entre
  materias.
- Calendarios distintos por turno (el turno es solo atributo).
- Múltiples períodos simultáneos con histórico y comparación entre períodos.
- Optimización de horarios más allá de la asignación constructiva.
- Propuestas automáticas de fusión/creación de grupos a partir de inscriptos
  reales (solo se detectan sobrecupo y subocupación).
- Capacidad institucional integrada.
