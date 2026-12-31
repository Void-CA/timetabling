# Dirección de producto

Decisión de producto que complementa [`domain-spec.md`](domain-spec.md) (v0.7)
y [`model-review.md`](model-review.md).

## 1. Propósito

Timetabling es un **generador de la oferta horaria inscribible de ULSA**.

El sistema de la universidad resuelve la parte académica (elegibilidad,
inscripción y avance de estudiantes). Nosotros partimos de la malla curricular
y del cuatrimestre de la oferta, recibimos **cuántos estudiantes van a llevar
cada materia en cada turno** y producimos:

1. los grupos ofertados (partición balanceada de la demanda según el máximo
   recomendado de estudiantes por grupo);
2. la asignación de docente, aula y horario de cada grupo;
3. la validación de la oferta (reglas ULSA y de recursos);
4. la exportación XLSX de la oferta para que el sistema de inscripción la
   publique.

El valor está **antes** de la inscripción. Como retorno posterior se pueden
registrar los inscriptos reales por grupo (edición o importación) para detectar
sobrecupo y subocupación en el diagnóstico.

## 2. Capas y alcance

| Capa | Contenido |
|---|---|
| Catálogo institucional | Áreas, materias (carga semanal y tipo de espacio), carreras con su plan activo y malla curricular fija ULSA (4 años × 3 cuatrimestres + 5º año solo 1º; prerrequisitos en DAG), docentes (áreas habilitadas, tope y disponibilidad), espacios (capacidad, tipo y disponibilidad), calendario y parámetro global de cupo recomendado |
| Planificación (workspace = cuatrimestre de la oferta) | `offerTerm` (1–3), demanda por materia + año + turno derivada de las materias activas de la malla, grupos ofertados, plan semanal, validación y evaluación |
| Salida | Oferta XLSX: código y nombre de materia, carrera(s), año, cuatrimestre, grupo, turno, docente, día, hora inicio, hora fin, aula, cupo |

La malla curricular es la fuente de las materias que se ofertan en el
cuatrimestre elegido (`entry.term == offerTerm`). El 5º año solo tiene el
cuatrimestre 1. Una materia compartida por carreras en el mismo año y
cuatrimestre usa una única demanda; si cambia el año, la demanda es separada.
El turno es un atributo de demanda y grupo y no tiene calendario propio en esta
etapa. Un workspace representa una oferta de un cuatrimestre; la API conserva
`Nuevo período` para preparar otra oferta sobre el mismo catálogo.

## 3. Flujo de trabajo

La UI es un flujo guiado de **Oferta** en cuatro pasos:

1. **Demanda**: selector único del cuatrimestre de la oferta y materias
   derivadas de la malla; se cargan solo turnos y cantidades de estudiantes por
   materia + año.
2. **Grupos**: previsualizar y aplicar la generación desde la demanda; ajustes
   por grupo colapsados.
3. **Horario**: asignar automáticamente las sesiones pendientes, revisar
   incidencias y ajustar manualmente solo si hace falta.
4. **Exportar**: descargar `oferta-ulsa.xlsx`; solo con oferta completa y
   válida.

`Configuración` tiene cuatro pestañas: **Académico**, **Docentes**,
**Espacios** y **Calendario**. Es la capa de configuración institucional y
carga inicial: **Académico** reúne la **Malla curricular** (carrera, años y
cuatrimestres fijos, vista DAG) y el **Catálogo de materias y áreas**; cada
sección ofrece su plantilla de importación y al pie quedan la importación
avanzada CSV/TSV y `Empezar de cero`. Si faltan docentes o espacios, la Oferta
muestra un aviso con acceso directo a la sección correspondiente.

## 4. Adquisición de datos

- Catálogo de conjuntos con esquema único: **Malla curricular**, **Docentes**,
  **Espacios**, **Materias**, **Demanda**, **Disponibilidad** e **Inscripción
  real**. No hay plantilla combinada de materias y demanda.
  Generación de plantilla XLSX con hojas `Datos`, `Ejemplo` e `Instrucciones`;
  mismo esquema en CSV/TSV.
- La plantilla de Malla curricular usa `Carrera`, `Plan`, `Año`,
  `Cuatrimestre`, `Código materia`, `Nombre`, `Área`, `Períodos semanales`,
  `Tipo de espacio` y `Prerrequisitos`; crea carreras, áreas y materias
  faltantes. La de Demanda incluye `Materia`, `Año`, `Turno` y `Estudiantes`.
- Las plantillas de Docentes y Materias crean áreas faltantes en la misma
  transacción.
- La importación por tabla mantiene `areas`, `subjects`, `programs`,
  `curriculum`, `spaces`, `teachers`, `demands`, `enrollments` y `availability`
  como vía avanzada, dentro de Configuración.
- Toda importación valida, previsualiza, aplica atómicamente y registra
  procedencia por fila; no borra entidades ausentes.
- Arranque vacío: catálogo vacío sin carreras, malla, materias, demanda ni
  grupos, conservando el calendario predeterminado.

## 5. Principios de UX

- El flujo del producto cabe en una secuencia: **Demanda → Grupos → Horario →
  Exportar**. La navegación superior es `Oferta · Configuración`; cada paso
  solo muestra la información necesaria y los ajustes finos quedan colapsados.
- El cuatrimestre de la oferta se elige una sola vez y gobierna las materias
  activas; no hay un panel de períodos separado.
- El diagnóstico y la inscripción real se muestran dentro de Horario/Exportar,
  con acceso al diagnóstico detallado desde ahí.
- La edición de Demanda, Grupos y Malla curricular valida en línea duplicados,
  cupos, layouts y ciclos de prerrequisitos antes de guardar.
- En Académico la captura se hace desde la malla: cada año muestra sus
  cuatrimestres (el 5º solo el 1º), el editor lateral permite crear áreas,
  materias y prerrequisitos en el momento, y la vista DAG valida el grafo.
- El diagnóstico de validación habla de grupos, materias, docentes y espacios
  (no de secciones/cohortes).
- La exportación muestra un error accionable si la oferta todavía tiene
  incidencias.

## 6. Fuera de alcance de esta etapa

- Cohortes, matrícula nominal, avance de estudiantes, elegibilidad y reglas de
  inscripción. La malla curricular deriva las materias activas y la demanda del
  cuatrimestre, pero los prerrequisitos no restringen grupos ni horarios.
- Validación de solapamiento estudiantil entre materias.
- Calendarios por turno.
- Múltiples períodos simultáneos e histórico/comparación entre períodos.
- Optimización de horarios más allá de la asignación automática constructiva.
- Propuestas automáticas de ajuste de grupos por inscripción real.
- Capacidad institucional integrada.
- Plano espacial en cuadrícula: capa visual opcional de los espacios, sin
  geometría métrica ni efecto en validación o asignación.
- Roles, permisos, multiusuario, historial persistente de importaciones, ETL,
  DSL de mapeo e IA.
- Más generalización del dominio sin un dato concreto que la exija.
