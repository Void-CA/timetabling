# Revisión del modelo (v0.7)

Documento de referencia para el lenguaje, los contratos y los límites del
modelo tras la adaptación a ULSA. El modelo genera oferta horaria inscribible;
no administra inscripción ni elegibilidad.

## 1. Disponibilidad, compatibilidad y capacidad

| Concepto | Definición | Implementación |
|---|---|---|
| Disponibilidad | Ventana temporal en la que un recurso puede usarse. Ausente = sin restricción. | `institution::availability::resource_available` |
| Compatibilidad | Condiciones no temporales: habilitación docente, tipo de espacio y capacidad. | `institution::compatibility` |
| Capacidad temporal | Minutos académicos disponibles según el calendario. | `TemporalReport.temporalCapacityMinutes` |
| Cota de disponibilidad | Conteo de recursos disponibles por franja. Cota superior, no capacidad institucional. | `AvailabilityBoundSummary` |
| Capacidad institucional | Resultado integrado de demanda, compatibilidad, capacidad y restricciones. | No implementada |

## 2. Entrada: demanda esperada

`Demand { subject_id, year, shift, students }` es la entrada de planificación.
La materia aporta `weekly_periods` y `required_kind`; el docente y el aula se
asignan en el plan. La clave es `(subject_id, year, shift)` y la institución
tiene un único `offer_term` (1–3) que define las materias activas: entradas de
la malla con `entry.term == offer_term`. El 5º año solo tiene cuatrimestre 1,
por lo que se activa únicamente con `offer_term = 1`.

El catálogo académico agrega `Program { id, name, plan_name }` y
`CurriculumEntry { program_id, subject_id, year, term, prerequisites }` con la
estructura fija ULSA: 4 años × 3 cuatrimestres + 5º año solo 1º (13 posiciones).
`Subject` es único y compartido entre carreras; una carrera tiene un solo plan
activo. Una materia compartida por carreras en el mismo año y cuatrimestre usa
una única demanda; si cambia el año, la demanda es separada. Los prerrequisitos
forman un DAG por carrera y no intervienen en la generación de grupos ni en la
asignación de horarios.

`Group` es la oferta: `id`, `subject_id`, `year`, `shift`, `students` (cupo),
`weekly_periods`, `teacher_id` opcional, `required_kind`, `enrolled_students`
opcional (inscriptos reales), excepciones de sesión. Los IDs siguen
`{subject_id}-A{year}-G{n}`. Ya no existen sección, grupo de estudiantes ni
solapamiento estudiantil.

La asignación automática (`POST /workspace/assign`) completa sesiones
pendientes con una heurística constructiva que respeta docente habilitado,
carga, disponibilidad, tipo/capacidad de espacio, reglas de sesión, reservas y
solapes; devuelve preview y advertencias para lo no ubicado.

## 3. Reglas de sesión fijas

`SessionPolicy` es una política unitaria con las reglas ULSA:
`max_session_periods = 3`, inicio alineado para sesiones de 2 períodos, cruce de
`Break` permitido, `EatingBreak` prohibido, días distintos para cargas > 3. Solo
se admiten excepciones declaradas por grupo (`session_layout_override`,
`allow_same_day_sessions`).

## 4. Validación y evaluación

- Invariantes estructurales del modelo (`ModelError`): calendario vacío,
  `offer_term` fuera de 1–3, `max_group_size` inválido, IDs/names duplicados,
  referencias a materias/áreas/docentes inexistentes, demanda inválida o
  duplicada por materia/año/turno, grupos sin turno o con cupo cero, carga de
  materia o grupo no soportada, layout inválido, ventanas o reservas inválidas,
  plan de carrera vacío o inválido, entradas curriculares duplicadas, año o
  cuatrimestre fuera de la estructura ULSA (año 5 solo cuatrimestre 1),
  prerrequisitos inexistentes o repetidos y ciclos de prerrequisitos (se reporta
  el camino del ciclo).
- Violaciones duras del plan (`Violation`): solapes de docente y espacio,
  disponibilidad, capacidad de aula, tipo de espacio, habilitación docente,
  docente fijo o inconsistente, reglas de sesión, reservas y tope de carga.
- Un plan es válido solo si no hay errores de modelo, ni violaciones, ni
  sesiones sin ubicar.
- Evaluación: carga docente (recomendada 20, alerta > 30; constantes),
  utilización de docentes y espacios, uso por franja, cobertura por grupo,
  resumen de demanda, cota de disponibilidad y ocupación real por grupo
  (`pending`, `balanced`, `overCapacity`, `underCapacity`).

## 5. Procedencia

Metadata sidecar en `Workspace.provenance`, indexada por entidades
(`area:`, `subject:`, `program:`, `curriculum:<carrera>:<materia>`, `space:`,
`teacher:`, `group:`, `demand:<materia>:<año>:<turno>`) y parámetros
(`parameter:calendar.pattern`, `parameter:calendar.excluded_weekdays`,
`parameter:calendar.reserved`, `parameter:max_group_size`, `parameter:plan`).
Cada registro separa `source` (tipo y referencia) y `confidence`, con nota
opcional. El seed ULSA se registra como `assumption` de confianza `low`.

## 6. Persistencia y migración

- `CURRENT_SCHEMA_VERSION = 6`; v0/v1 se migran al modelo ULSA, v2 migra al
  plano en cuadrícula, v<4 convierte los tags libres en `SpaceKind`, v4 agrega
  carreras y malla vacías y v<6 adopta la estructura fija ULSA (`offer_term`,
  `year`/`term` y año en demanda/grupo) (ver `domain-spec.md` §7).
- La migración preserva el catálogo, recursos, calendario y plan; convierte
  secciones en grupos, deriva demandas, descarta el grafo académico y el layout
  espacial de canvas anterior (los espacios quedan sin ubicar en la cuadrícula).
- El plano espacial es una cuadrícula visual opcional (`grid` + ubicaciones por
  celda) sin geometría métrica; no afecta validación ni evaluación.
- Concurrencia optimista con `expectedRevision` en `PUT` y operaciones de
  generación/asignación/importación; `409 workspace_conflict` si no coincide.
- `POST /workspace/new-period` prepara la oferta siguiente conservando
  catálogo, disponibilidad y demanda y limpiando grupos y plan.

## 7. Límites conocidos

- La malla curricular deriva las materias activas y la demanda del cuatrimestre;
  no modela cohortes, avance de estudiantes, elegibilidad ni inscripción.
- Los prerrequisitos son un DAG válido, pero no restringen grupos ni horarios.
- Sin identidad de estudiantes ni validación de choques entre materias.
- Sin calendario por turno ni múltiples períodos simultáneos.
- Sin optimización de horarios más allá de la asignación constructiva.
- Sin propuestas automáticas de ajuste de grupos por inscripción real.
- Sin capacidad institucional integrada.
- El export XLSX exige que la oferta esté completa y sin incidencias.
