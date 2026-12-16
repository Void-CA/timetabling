# Modelo institucional — especificación de dominio (v0.3)

Modelo computacional parametrizable de una institución de educación superior
para representar demanda académica, recursos y reglas, validar planificaciones
y analizar capacidad operativa.

## 1. Alcance

En v1:

- Planificación académica sobre una **semana representativa por período académico**.
- Demanda agregada por grupos; sin registros individuales de estudiantes ni malla/prerrequisitos.
- Espacios y docentes como recursos; disponibilidad sobre la misma línea temporal.
- Catálogo cerrado de reglas duras e indicadores blandos.
- Validación de una planificación propuesta y diagnóstico de déficit.
- Escenarios como `baseline + deltas`.
- Distribución como biblioteca + **configuración paramétrica** (constructores/builders,
  API y UI). El sistema no importa archivos de datos.

Fuera de v1: optimizador/generador de horarios, asignación basada en grafos
(queda como extensión), calendario por fechas con feriados, formación
automática de grupos, currículo/seriación e importación de archivos/CSV/JSON
como flujo de usuario.

## 2. Glosario y entidades

### Institucional y temporal

- `Institution`: agregado raíz con la configuración y los catálogos. Se
  construye con parámetros validados mediante constructores y un builder.
- `AcademicPeriod`: período de referencia de la configuración (ej. `2027-1`).
- `DayPattern`: jornada base reutilizable (`DayTemplate` + `DaySchedule`
  derivada). Es la conexión formal entre la grilla y el dominio institucional.
- `WeekCalendar`: una `DayPattern` base aplicada a todos los días no excluidos
  (`excluded: set<Weekday>`), más reservas institucionales. El universo de días
  es lunes–domingo; un día se excluye explícitamente cuando no opera.
- `ReservedWindow`: `{ weekday, start, end, purpose }`. Bloque reservado para
  actividades no académicas (reuniones docentes, clubes, actividades
  extracurriculares u otras). Ejemplo ULSA: miércoles 15:00–16:40 reservado
  para actividades institucionales. Es totalmente parametrizable, no un caso
  hardcodeado.
- `AvailabilityWindow`: ventana `{ weekday, start, end }` sobre la línea temporal semanal.
  - `None` en un recurso significa "sin restricción declarada".
  - `Some(windows)` exige que la sesión completa quede cubierta por una ventana.

### Catálogo académico y recursos

- `Area`: área de conocimiento. Una materia tiene **un área principal única**
  (modelo aplanado; se deja lugar a áreas secundarias si luego hace falta).
- `Subject`: materia con `area_id`.
- `Cohort`: etiqueta organizativa (carrera/año).
- `StudentGroup`: grupo atómico de estudiantes, unidad de conflicto de solape;
  pertenece a una cohorte y tiene tamaño (`size`).
  - Si una cohorte se divide, se crean varios `StudentGroup`.
  - Lo normal es que una cohorte curse las mismas secciones, pero puede variar
    por asignatura.
- `Space`: capacidad y conjunto de `tags` de características, más disponibilidad opcional.
- `Teacher`: áreas habilitadas (puede tener varias), disponibilidad opcional y
  tope duro semanal opcional.
- `Section`: oferta de una materia en el período. Contiene:
  - `subject_id`;
  - `student_group_ids` (grupos inscriptos);
  - `irregular_students` (conteo de alumnos sin cohorte);
  - `weekly_periods`;
  - `teacher_id: Option<TeacherId>` (fijo o "cualquiera habilitado");
  - `required_tags`;
  - `session_layout_override: Option<Vec<u32>>`, `allow_same_day_sessions`
    y `exception_reason`: excepciones explícitas a las reglas de sesiones.
  - La matrícula total es `Σ size(student_groups) + irregular_students`.
  - Los alumnos irregulares no generan restricciones de solape; solo suman a
    la matrícula para la capacidad del aula.

## 3. Sesiones y reglas institucionales

La carga semanal se deriva a sesiones según el patrón institucional:

| Períodos semanales | Sesiones |
|---|---|
| 1 | 1 de 1 |
| 2 | 1 de 2 |
| 3 | 1 de 3 |
| 4 | 2 sesiones de 2 |
| 5 | 1 de 3 + 1 de 2 |
| 6 | 3 sesiones de 2 |

La carga de 7 períodos observada en el as-is es una anomalía y queda fuera del modelo.

Reglas de ubicación (configuración inicial ULSA):

- Sesión de 2 períodos: inicia al inicio de jornada o inmediatamente después
  de una pausa (`Break` o `EatingBreak`).
- Sesión de 3 períodos: puede cruzar `Break`, nunca `EatingBreak` ni `Unavailable`.
  En el as-is de ULSA aparecen dos layouts: `08:50–11:40`
  (`Morning2` + `Break` + `Morning3–Morning4`) y `13:00–15:50`
  (`Afternoon1–Afternoon2` + `Break` + `Afternoon3`).
- Si `weekly_periods > 3`, las sesiones van en **días distintos** (máximo una
  sesión por día para la sección), salvo que la sección tenga
  `allow_same_day_sessions = true` como excepción explícita.
- Una sección puede declarar `session_layout_override` (por ejemplo `[3,3]`
  para una carga de 6) siempre que sea no vacío, use sesiones de 1–3 períodos y
  sume exactamente `weekly_periods`.
- Ninguna sesión puede solaparse con un `ReservedWindow` del calendario.
- `teacher_id` es por sección: todas las sesiones de una sección usan el mismo
  docente.
- El espacio se asigna **por sesión**; una sección puede cambiar de aula entre
  días (en el as-is ocurre en 53 de 169 secciones y nunca dentro del mismo día).

Excepciones confirmadas en ULSA:

- `Dibujo Técnico`: 4 períodos como dos pares el mismo día, en el aula-taller
  de dibujo; se modela por materia/sección con `allow_same_day_sessions`.
- `Inglés Comunicativo A2` (sección LAF grupo 2): 6 períodos como `[3,3]` en
  dos días; se modela con `session_layout_override` a nivel de sección.

## 4. Reglas duras (catálogo inicial)

1. Sin solapamiento de `StudentGroup`.
2. Sin solapamiento de docente.
3. Sin solapamiento de espacio.
4. Disponibilidad de docente y espacio.
5. `capacidad del espacio >= Σ matrícula de los grupos + irregulares`.
6. El espacio cumple los `tags` requeridos por la sección.
7. Docente habilitado en el área de la materia.
8. Reglas de sesión y distribución de la sección (sección 3), incluidas sus
   excepciones declaradas.
9. Tope duro de carga docente opcional (`None` por defecto).
10. Consistencia de docente por sección y, si la sección lo fija, coincidencia.
11. Ninguna sesión dentro de un bloque reservado institucional.

## 5. Evaluación y diagnóstico

La capa `institution::evaluation` consume el análisis del validador (mismas
asignaciones resueltas, sin duplicar reglas) y produce un `EvaluationReport`:

- **Carga docente**: períodos semanales por docente y estado según
  `TeacherLoadPolicy` (`WithinRecommended`, `AboveRecommended`, `Alert`).
  Recomendada `20`, alerta por encima de `30`; se reporta, no invalida el plan.
- **Preferencia blanda**: docentes que dictan dos materias distintas a un mismo
  `StudentGroup`.
- **Utilización**: por espacio y por docente (`used_periods`,
  `available_periods`, `ratio`), contando solo bloques académicos disponibles
  según calendario, disponibilidad declarada y reservas institucionales.
- **Uso por franja/día**: `SlotUsage` por bloque académico y día.
- **Cobertura y déficit**: `SectionCoverage` por sección (sesiones/períodos
  requeridos, programados y sin ubicar) y `DemandSummary` agregado.
- **Cota de disponibilidad**: `AvailabilityBoundSummary` con
  `space_period_bound`, `teacher_period_bound`, `peak_space_bound` y
  `peak_teacher_bound`. Es una cota superior calculada solo con disponibilidad
  de recursos por franja; **no** es capacidad institucional: no considera
  compatibilidad, capacidad física de aulas, demanda, cargas docentes ni
  distribución de sesiones. Los períodos requeridos/programados viven en
  `DemandSummary`.
- **Capacidad temporal**: los minutos académicos disponibles del calendario se
  reportan aparte (`TemporalReport`) y no deben confundirse con capacidad
  institucional.
- **Escenarios**: pendientes; serán `baseline` + deltas tipados (aulas,
  docentes, secciones/grupos, plantilla temporal y reservas) comparados con la
  misma batería de métricas.

## 6. Entrada, validación y diagnóstico

- La configuración se recibe como parámetros: catálogos, reglas, patrones de
  día, reservas, ventanas y plan semanal. La biblioteca expone constructores
  validados y `Institution::builder(calendar)`; la API/UI traducirá parámetros
  a estas entidades. No hay carga de archivos como funcionalidad del sistema.
- `WeeklyPlan`: conjunto de asignaciones
  `{ section_id, session_index, weekday, start, space_id, teacher_id }`.
- El validador separa:
  - errores de integridad estructural del modelo (IDs duplicados, referencias
    rotas, cargas inválidas, overrides inválidos, reservas inválidas, etc.);
  - violaciones duras del plan (incluyen disponibilidad y compatibilidad entre
    recursos y secciones);
  - sesiones requeridas sin ubicar (`unplaced`), con su sección e índice.
- `Institution::builder(...).build()` solo rechaza errores estructurales. Una
  institución estructuralmente válida puede ser operativamente inviable (por
  ejemplo, sin docentes habilitados o con aulas demasiado pequeñas): se
  construye y el `ValidationReport` reporta las violaciones correspondientes.
- Disponibilidad, compatibilidad y capacidad son conceptos distintos:
  - disponibilidad: ventanas temporales declaradas de un recurso;
  - compatibilidad: habilitación docente, tags de espacio y ajuste de
    matrícula;
  - capacidad temporal: minutos académicos del calendario;
  - cota de disponibilidad: conteo de recursos disponibles por franja;
  - capacidad institucional: todavía no implementada.
- Pausas (`Break`/`EatingBreak`), reservas (`ReservedWindow`) y días excluidos
  son conceptos independientes; no se fusionan en una entidad genérica.
- Un plan es válido si no hay errores de modelo, ni violaciones duras, ni
  sesiones sin ubicar. El diagnóstico v1 es: sesiones sin ubicar + uso agregado
  por recurso y franja. La cota global de cuello de botella queda para después.

## 7. Aplicación, parametrización y datos de referencia

- El dominio de cálculo es puro y sin estado: `Institution + WeeklyPlan ->
  ValidationReport + EvaluationReport`.
- La capa de aplicación `workspace` mantiene el estado del producto:
  `Workspace { id, name, institution, plan, provenance }` detrás del trait
  `WorkspaceRepository`, con `SqliteWorkspaceRepository` como persistencia
  principal (`TIMETABLING_DB`, default `timetabling.sqlite`) y
  `MemoryWorkspaceRepository` para tests/uso efímero. El backend carga el
  workspace existente o crea el seed si la base está vacía.
- La procedencia es metadata sidecar (`ProvenanceRegistry`) indexada por
  entidad o parámetro, fuera del dominio; sobrevive a serialización, migración
  y actualizaciones del workspace. El seed de ULSA declara sus datos como
  supuestos de ejemplo.
- La persistencia usa un documento versionado (`CURRENT_SCHEMA_VERSION = 1`),
  con migración reproducible de payloads legacy y revisión optimista. `PUT`
  exige `expectedRevision`; una revisión obsoleta devuelve conflicto sin
  sobrescribir.
- El seed de ULSA usa una jornada base 08:00–16:40 como escenario de ejemplo;
  la referencia 08:10–17:00 se documenta como escenario alternativo y no se
  asume equivalente. Ver `docs/model-review.md`.
- El workspace por defecto se inicializa con un **seed paramétrico de ULSA**
  construido con `Institution::builder` (calendario lunes–jueves, miércoles
  reservado, excepciones de Dibujo Técnico e Inglés, plan semanal). Es editable
  y no se carga desde archivos.
- El producto funciona siempre a partir de parámetros configurados por el
  usuario/institución; no depende de archivos ni de datos scrapeados.
- Los JSON/CSV de `docs/as-is/` y del proyecto `calendar_parser` son material
  de investigación para estudiar estructuras y validar el modelo. No son un
  formato de entrada ni un objetivo del runtime.
- ULSA es una instancia configurable con parámetros, no código específico.
- API: `GET /api/v1/workspace`, `PUT /api/v1/workspace` y
  `POST /api/v1/workspace/reset`. La respuesta separa `id`, `name`, `storage`,
  `revision` y `provenance`, y `parameters` (institución + plan) de `results`
  (`temporal` con bloques/reporte de la jornada base y días activos,
  `validation`, `schedule` y `evaluation`). `PUT` recibe `expectedRevision` y
  responde `409 workspace_conflict` si la revisión no coincide. `calendar`
  tiene `pattern`, `excludedWeekdays` y `reserved`; `results.temporal` tiene
  `blocks`, `report` (con `temporalCapacityMinutes`) y `activeDays`;
  `results.evaluation` expone `availabilityBounds`, no capacidad institucional.
  Los endpoints antiguos `/grid` y `/presets` se retiraron: la grilla es ahora
  una vista derivada del calendario del workspace.
- La UI web consume esos parámetros, edita el modelo/plan y muestra validación,
  asignación semanal y evaluación.

## 8. Evidencia del as-is (IIC-2026, 4 años)

Datos tras deduplicar 427 filas a 369 encuentros únicos: 169 secciones,
61 docentes, 35 aulas, 72 nombres de materia. Días observados: lunes a jueves.

- Inicios de sesiones de 2 períodos: solo `08:00`, `10:00`, `13:00`, `15:00`
  (inicio de jornada o después de pausa). Confirmado.
- Sesiones de 3 períodos: solo los dos layouts de la sección 3 (11 + 7 secciones).
- **Miércoles tarde:** `Afternoon3–4` (15:00–16:40) tiene 0 clases en todos los
  años analizados. Es regla institucional: ese período se reserva para
  reuniones docentes, clubes universitarios y otras actividades
  extracurriculares. En el modelo se expresa con `ReservedWindow` y/o un
  `DayPattern` de miércoles más corto.
- Cargas: 2 (2 secciones), 3 (18), 4 (118), 5 (9), 6 (21), 7 (1, anomalía excluida).
  - 4: 111 de 118 como 2+2 en días distintos; 7 como dos pares el mismo día:
    6 de `Dibujo Técnico` (confirmado como excepción por la naturaleza del
    taller, siempre en G101) y 1 de `Gestión Estratégica Publicitaria` (probable
    excepción a confirmar, tratada como override de sección).
  - 5: 9 de 9 como 3+2 en días distintos.
  - 6: 20 de 21 como 2+2+2 en días distintos; 1 (`Inglés Comunicativo A2`, LAF
    grupo 2) como 3+3 en dos días — excepción de sección.
- Docente único por sección en 169/169; sin solapes de docente ni aula.
- Carga docente observada: máximo 23, luego 21; resto ≤ 20; nadie > 30.
- 15 de 169 secciones compartidas por más de una carrera; el modelo de sección
  que sirve a varias cohortes es necesario.
- `Gpo N` es el número de sección de la materia, no una cohorte persistente.
  El as-is no contiene inscripción de estudiantes; los solapes estudiantiles no
  pueden validarse sin supuestos de cohortes/grupos.
- Datos de calidad del as-is: 58 filas duplicadas exactas, nombres de docentes
  con separación incorrecta de iniciales y nombres de materia con variantes
  (`Física` / `Física General` / `Física I`, etc.). Se usan solo como
  referencia, no se cargan al runtime.

## 9. Parámetros que no vienen del as-is y deben configurarse

- Matrícula por sección y tamaño de grupos.
- Inventario de aulas: capacidad y tags (el as-is solo usa códigos de aula).
- Áreas de conocimiento por materia y habilitaciones docentes.
- Disponibilidad declarada de docentes y aulas.
- Tope duro de carga docente (por defecto `None`).
- Excepciones institucionales a reglas de sesiones (por sección/materia).
- Reservas institucionales de bloques temporales y sus motivos.
