# Dirección de producto

Decisión de producto que complementa [`domain-spec.md`](domain-spec.md) (v0.6)
y [`model-review.md`](model-review.md).

## 1. Propósito

Timetabling es un **generador de la oferta horaria inscribible de ULSA**.

El sistema de la universidad resuelve la parte académica (prerrequisitos,
elegibilidad, inscripción). Nosotros recibimos **cuántos estudiantes van a llevar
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
| Catálogo institucional | Áreas, materias (carga semanal y tipo de espacio), carreras con su plan activo y malla curricular (materias por nivel y prerrequisitos en DAG), docentes (áreas habilitadas, tope y disponibilidad), espacios (capacidad, tipo y disponibilidad), calendario y parámetro global de cupo recomendado |
| Planificación (workspace = período) | Demanda por materia y turno, grupos ofertados, plan semanal, validación y evaluación |
| Salida | Oferta XLSX: código y nombre de materia, grupo, turno, docente, día, hora inicio, hora fin, aula, cupo |

La carrera y su malla curricular se capturan en el catálogo como referencia y
apoyo a la carga; la demanda y los grupos siguen siendo por materia y turno. El
turno es un atributo de demanda y grupo y no tiene calendario propio en esta
etapa. Un workspace representa un período; la acción **Nuevo período** conserva
catálogo, disponibilidad y demanda y limpia grupos y plan para planificar el
siguiente.

## 3. Flujo de trabajo

La UI es un flujo guiado de **Oferta** en cinco pasos:

1. **Materias y demanda**: tabla única por materia + turno con plantilla
   combinada o alta manual.
2. **Docentes y espacios**: recursos y disponibilidad opcional con chequeo de
   faltantes.
3. **Grupos**: previsualizar y aplicar la generación; ajustes por grupo
   colapsados.
4. **Horario**: asignar automáticamente las sesiones pendientes, revisar
   incidencias y ajustar manualmente solo si hace falta.
5. **Exportar**: descargar `oferta-ulsa.xlsx`; solo con oferta completa y válida.

`Configuración` (Académico, Docentes, Espacios, Calendario, Datos y período)
queda como capa secundaria para edición avanzada, importación por conjuntos,
importación avanzada, `Nuevo período` y reset. **Académico** reúne la **Malla
curricular** (carrera, vista cuatrimestral/semestral y vista DAG) y el
**Catálogo de materias y áreas**.

## 4. Adquisición de datos

- Catálogo de conjuntos con esquema único: **Materias y demanda** (planilla
  combinada), **Malla curricular**, **Docentes**, **Espacios**, **Materias**,
  **Demanda**, **Disponibilidad** e **Inscripción real**.
  Generación de plantilla XLSX con hojas `Datos`, `Ejemplo` e `Instrucciones`;
  mismo esquema en CSV/TSV.
- Las plantillas de Docentes y Materias crean áreas faltantes en la misma
  transacción.
- La importación por tabla mantiene `areas`, `subjects`, `programs`,
  `curriculum`, `spaces`, `teachers`, `demands`, `enrollments` y `availability`
  como vía avanzada, dentro de Datos.
- Toda importación valida, previsualiza, aplica atómicamente y registra
  procedencia por fila; no borra entidades ausentes.
- Arranque vacío: catálogo vacío sin materias, demanda ni grupos, conservando el
  calendario predeterminado.

## 5. Principios de UX

- El flujo del producto cabe en una secuencia: **Materias y demanda → Docentes
  y espacios → Grupos → Horario → Exportar**. La navegación superior es `Oferta
  · Configuración`; cada paso solo muestra la información necesaria y los
  ajustes finos quedan colapsados.
- El diagnóstico y la inscripción real se muestran dentro de Horario/Exportar,
  con acceso al diagnóstico detallado desde ahí.
- La edición de Materias/Demanda, Grupos y Malla curricular valida en línea
  duplicados, cupos, layouts y ciclos de prerrequisitos antes de guardar.
- En Académico la captura se hace desde la malla: cada nivel (cuatrimestre o
  semestre) muestra sus materias, el editor lateral permite crear áreas,
  materias y prerrequisitos en el momento, y la vista DAG valida el grafo.
- El diagnóstico de validación habla de grupos, materias, docentes y espacios
  (no de secciones/cohortes).
- La exportación muestra un error accionable si la oferta todavía tiene
  incidencias.

## 6. Fuera de alcance de esta etapa

- Cohortes, matrícula nominal, avance de estudiantes, elegibilidad y reglas de
  inscripción. La malla curricular y los prerrequisitos se capturan como
  referencia, pero no derivan demanda ni restringen grupos u horarios.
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
