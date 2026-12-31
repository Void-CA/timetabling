# Revisión del modelo (v0.6)

Documento de referencia para el lenguaje, los contratos y los límites del
modelo tras la adaptación a ULSA. El modelo genera oferta horaria inscribible;
no administra inscripción ni estructura académica.

## 1. Disponibilidad, compatibilidad y capacidad

| Concepto | Definición | Implementación |
|---|---|---|
| Disponibilidad | Ventana temporal en la que un recurso puede usarse. Ausente = sin restricción. | `institution::availability::resource_available` |
| Compatibilidad | Condiciones no temporales: habilitación docente, tipo de espacio y capacidad. | `institution::compatibility` |
| Capacidad temporal | Minutos académicos disponibles según el calendario. | `TemporalReport.temporalCapacityMinutes` |
| Cota de disponibilidad | Conteo de recursos disponibles por franja. Cota superior, no capacidad institucional. | `AvailabilityBoundSummary` |
| Capacidad institucional | Resultado integrado de demanda, compatibilidad, capacidad y restricciones. | No implementada |

## 2. Entrada: demanda esperada

`Demand { subject_id, shift, students }` es la única entrada de planificación.
La materia aporta `weekly_periods` y `required_kind`; el docente y el aula se
asignan en el plan.

El catálogo académico agrega `Program { id, name, plan_name, term_label,
term_count }` y `CurriculumEntry { program_id, subject_id, level,
prerequisites }`. `Subject` es único y compartido entre carreras; una carrera
tiene un solo plan activo. Los prerrequisitos forman un DAG por carrera y no
intervienen en la generación de grupos ni en la asignación de horarios.

`Group` es la oferta: `id`, `subject_id`, `shift`, `students` (cupo),
`weekly_periods`, `teacher_id` opcional, `required_kind`, `enrolled_students`
opcional (inscriptos reales), excepciones de sesión. Ya no existen sección,
grupo de estudiantes ni solapamiento estudiantil.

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
  `max_group_size` inválido, IDs/names duplicados, referencias a materias/áreas/
  docentes inexistentes, demanda inválida o duplicada, grupos sin turno o con
  cupo cero, carga de materia o grupo no soportada, layout inválido, ventanas o
  reservas inválidas, plan de carrera vacío o inválido, entradas curriculares
  duplicadas, niveles fuera de rango, prerrequisitos inexistentes o repetidos y
  ciclos de prerrequisitos (se reporta el camino del ciclo).
- Violaciones duras del plan (`Violation`): solapes de docente y espacio,
  disponibilidad, capacidad de aula, tipo de espacio, habilitación docente, docente fijo o
  inconsistente, reglas de sesión, reservas y tope de carga.
- Un plan es válido solo si no hay errores de modelo, ni violaciones, ni
  sesiones sin ubicar.
- Evaluación: carga docente (recomendada 20, alerta > 30; constantes),
  utilización de docentes y espacios, uso por franja, cobertura por grupo,
  resumen de demanda, cota de disponibilidad y ocupación real por grupo
  (`pending`, `balanced`, `overCapacity`, `underCapacity`).

## 5. Procedencia

Metadata sidecar en `Workspace.provenance`, indexada por entidades
(`area:`, `subject:`, `program:`, `curriculum:<carrera>:<materia>`, `space:`,
`teacher:`, `group:`, `demand:<materia>:<turno>`) y parámetros
(`parameter:calendar.pattern`, `parameter:calendar.excluded_weekdays`,
`parameter:calendar.reserved`, `parameter:max_group_size`, `parameter:plan`).
Cada registro separa `source` (tipo y referencia) y `confidence`, con nota
opcional. El seed ULSA se registra como `assumption` de confianza `low`.

## 6. Persistencia y migración

- `CURRENT_SCHEMA_VERSION = 5`; v0/v1 se migran al modelo ULSA, v2 migra al
  plano en cuadrícula, v<4 convierte los tags libres en `SpaceKind` y v4 agrega
  carreras y malla curricular vacías (ver `domain-spec.md` §7).
- La migración preserva el catálogo, recursos, calendario y plan; convierte
  secciones en grupos, deriva demandas, descarta el grafo académico y el layout
  espacial de canvas anterior (los espacios quedan sin ubicar en la cuadrícula).
- El plano espacial es una cuadrícula visual opcional (`grid` + ubicaciones por
  celda) sin geometría métrica; no afecta validación ni evaluación.
- Concurrencia optimista con `expectedRevision` en `PUT` y operaciones de
  generación/asignación/importación; `409 workspace_conflict` si no coincide.
- `POST /workspace/new-period` prepara el período siguiente conservando
  catálogo, disponibilidad y demanda y limpiando grupos y plan.

## 7. Límites conocidos

- La malla curricular y los prerrequisitos son de captura y referencia; sin
  cohortes, avance de estudiantes, elegibilidad ni inscripción.
- Sin identidad de estudiantes ni validación de choques entre materias.
- Sin calendario por turno ni múltiples períodos simultáneos.
- Sin optimización de horarios más allá de la asignación constructiva.
- Sin propuestas automáticas de ajuste de grupos por inscripción real.
- Sin capacidad institucional integrada.
- El export XLSX exige que la oferta esté completa y sin incidencias.
