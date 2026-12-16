# Revisión y consolidación del modelo

Documento de referencia para el lenguaje, los contratos y los límites del
modelo tras la sesión de consolidación. El objetivo es que las métricas,
restricciones y supuestos tengan significados explícitos y defendibles.

## 1. Disponibilidad, compatibilidad y capacidad

Son conceptos independientes:

| Concepto | Definición | Implementación actual |
|---|---|---|
| Disponibilidad | Ventana temporal en la que un recurso puede usarse. `None` = sin restricción declarada. | `institution::availability::resource_available` |
| Compatibilidad | Condiciones no temporales entre una actividad y un recurso: habilitación docente, tags de espacio y matrícula. | `institution::compatibility` |
| Capacidad temporal | Minutos académicos disponibles según el calendario. | `TemporalReport.temporalCapacityMinutes` |
| Cota de disponibilidad | Conteo de espacios/docentes disponibles por franja. Es una cota superior. | `AvailabilityBoundSummary` |
| Capacidad institucional | Resultado de considerar demanda, compatibilidad, capacidad física, cargas y restricciones en conjunto. | No implementada |

La cota de disponibilidad **no** es capacidad institucional y no debe
presentarse como tal. Sus campos son:

- `space_period_bound`: suma de espacios disponibles por bloque académico.
- `teacher_period_bound`: suma de docentes disponibles por bloque académico.
- `peak_space_bound` / `peak_teacher_bound`: máximo simultáneo por franja.

Los períodos requeridos y programados viven en `DemandSummary`, no en la cota
de disponibilidad.

## 2. Compatibilidad centralizada

`institution::compatibility` es la única fuente de verdad para los predicados
de compatibilidad:

- `teacher_qualified_for_subject`: áreas habilitadas del docente vs área de la
  materia.
- `missing_required_tags` / `space_matches_required_tags`: tags requeridos por
  la sección vs tags del espacio.
- `section_enrollment`: matrícula de la sección.
- `space_fits_enrollment`: capacidad física del espacio vs matrícula.
- `space_compatible_with_section`: combinación de capacidad y tags.

La validación de asignaciones consume estos predicados. La evaluación consume
la validación como parte de su análisis y comparte la verificación de
disponibilidad mediante `institution::availability`. La capa `assignment`
actual resuelve ubicación temporal de actividades; cuando incorpore asignación
de recursos deberá consumir este mismo módulo, sin duplicar reglas.

La disponibilidad temporal también está centralizada en
`institution::availability::resource_available`, usada por validación,
evaluación y utilización.

## 3. Invariantes estructurales vs reglas operativas

- **Invariantes estructurales**: errores que impiden construir el modelo con
  sentido (IDs duplicados, referencias rotas, atributos inválidos, ventanas
  inconsistentes, calendario vacío, etc.). Los rechaza
  `Institution::builder(...).build()` y aparecen en `model_errors`.
- **Reglas operativas**: una institución estructuralmente válida puede no ser
  operativamente viable (docente no habilitado, aula pequeña, falta de
  disponibilidad, solapes, tope de carga, sesiones sin ubicar). Se construye y
  se reporta mediante `violations` y `unplaced` en `ValidationReport`.

La validación de un plan separa además `unplaced` de las violaciones duras.
Un plan es válido solo si no hay errores de modelo, violaciones ni sesiones sin
ubicar.

## 4. Semántica temporal

- **Pausa** (`Break` / `EatingBreak`): interrupción planificada dentro de la
  jornada base. Forma parte de los bloques de la jornada.
- **Reserva** (`ReservedWindow`): intervalo reservado para actividades no
  académicas en un día concreto; se superpone al calendario y bloquea sesiones.
- **Exclusión**: día completo sin operación según `WeekCalendar.excluded`.

Aunque visualmente se representen como intervalos, no se fusionan en una
entidad genérica. Pausas y reservas tienen comportamientos y validaciones
distintas.

## 5. Procedencia de datos

La procedencia es metadata sidecar en `Workspace.provenance`
(`ProvenanceRegistry`), indexada por:

- entidades: `area:<id>`, `subject:<id>`, `cohort:<id>`,
  `student_group:<id>`, `space:<id>`, `teacher:<id>`, `section:<id>`, etc.;
- parámetros: `parameter:calendar.pattern`,
  `parameter:calendar.excluded_weekdays`, `parameter:calendar.reserved`,
  `parameter:load_policy`, `parameter:plan`.

Cada `ProvenanceRecord` separa dos dimensiones:

- `source`: origen del dato (`DataSource { kind, reference }`), con tipos
  `institutionalDocument`, `observation`, `inference`, `assumption`;
- `confidence`: nivel de confianza (`low`, `medium`, `high`);
- `note`: aclaración opcional.

Una clave ausente en el registro significa procedencia no registrada. El seed de ULSA se registra como `assumption` con confianza `low` y referencia
al seed de ejemplo. La metadata no vive en las entidades del dominio, se
serializa con el workspace, se conserva en actualizaciones y reset, y los
payloads legacy migran con un registro vacío.

## 6. Calendario de referencia

El seed actual representa una jornada base de **08:00–16:40**, lunes a jueves,
con reserva del miércoles 15:00–16:40. La referencia histórica manejada en el
análisis previo era **08:10–17:00** con descansos específicos. No se asume que
sean equivalentes: el seed es un escenario de ejemplo; la diferencia queda
explícitamente documentada y puede modelarse como configuración distinta sin
alterar el dominio.

## 7. Persistencia, versiones y concurrencia

- Cada workspace persistido usa un documento con `schemaVersion` y `revision`.
- `CURRENT_SCHEMA_VERSION = 1`.
- v0 corresponde al payload legacy (`Workspace` JSON sin envelope ni
  `provenance`). La migración v0 → v1 es pura y reproducible: agrega
  `provenance` vacío mediante `serde(default)` sin modificar institución ni
  plan.
- Las versiones futuras desconocidas se rechazan como error de almacenamiento.
- `PUT /api/v1/workspace` exige `expectedRevision`; la actualización se ejecuta
  dentro de una transacción SQLite con `UPDATE ... WHERE revision = ?`. Si la
  revisión no coincide responde `409 workspace_conflict`.
- No hay resolución automática de conflictos ni sincronización distribuida en
  esta etapa. `POST /workspace/reset` restaura el seed explícitamente.

## 8. Qué puede representar el modelo actual

Puede representar:

- catálogos académicos, cohortes, grupos, secciones y recursos;
- disponibilidad declarada y compatibilidad por área/tags/capacidad;
- calendario semanal con jornada base, exclusiones, pausas y reservas;
- plan semanal y validación de reglas duras;
- evaluación de demanda, cobertura, carga docente, utilización y cota de
  disponibilidad;
- metadata de procedencia y persistencia versionada con concurrencia optimista.

Todavía no puede:

- calcular capacidad institucional integrada;
- generar u optimizar horarios automáticamente;
- modelar currículo, prerrequisitos o trayectorias individuales;
- representar múltiples calendarios por workspace;
- resolver automáticamente conflictos de edición concurrente.
