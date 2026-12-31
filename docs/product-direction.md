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
| Catálogo institucional | Áreas, materias (carga semanal y tipo de espacio), docentes (áreas habilitadas, tope y disponibilidad), espacios (capacidad, tipo y disponibilidad), calendario y parámetro global de cupo recomendado |
| Planificación (workspace = período) | Demanda por materia y turno, grupos ofertados, plan semanal, validación y evaluación |
| Salida | Oferta XLSX: código y nombre de materia, grupo, turno, docente, día, hora inicio, hora fin, aula, cupo |

La carrera no se modela por ahora; el turno es un atributo de demanda y grupo y
no tiene calendario propio en esta etapa. Un workspace representa un período;
la acción **Nuevo período** conserva catálogo, disponibilidad y demanda y limpia
grupos y plan para planificar el siguiente.

## 3. Flujo de trabajo

1. **Datos**: cargar Docentes, Espacios, Materias, Demanda, Disponibilidad e
   Inscripción real desde plantillas XLSX/CSV (o editar en Configuración).
2. **Demanda**: cargar estudiantes esperados por materia y turno; ajustar el
   máximo recomendado de grupo.
3. **Grupos**: previsualizar y aplicar la generación desde demanda; revisar o
   ajustar grupos (docente, cupo, tipo de espacio, excepciones) y filtrar por
   turno.
4. **Plan semanal**: ubicar las sesiones a mano o con **Asignar automáticamente**
   (docente, aula y horario para sesiones pendientes), validar y ver incidencias.
5. **Exportar**: descargar `oferta-ulsa.xlsx` desde Plan semanal. Solo se exporta
   una oferta completa y sin incidencias.
6. **Nuevo período**: en Datos, conserva catálogo, disponibilidad y demanda y
   limpia grupos y plan para el período siguiente.

## 4. Adquisición de datos

- Catálogo de conjuntos con esquema único: **Docentes**, **Espacios**,
  **Materias**, **Demanda**, **Disponibilidad** e **Inscripción real**.
  Generación de plantilla XLSX con hojas `Datos`, `Ejemplo` e `Instrucciones`;
  mismo esquema en CSV/TSV.
- Las plantillas de Docentes y Materias crean áreas faltantes en la misma
  transacción.
- La importación por tabla mantiene `areas`, `subjects`, `spaces`, `teachers`,
  `demands`, `enrollments` y `availability` como vía avanzada, dentro de Datos.
- Toda importación valida, previsualiza, aplica atómicamente y registra
  procedencia por fila; no borra entidades ausentes.
- Arranque vacío: catálogo vacío sin materias, demanda ni grupos, conservando el
  calendario predeterminado.

## 5. Principios de UX

- El flujo del producto cabe en una secuencia: **Datos → Demanda → Grupos →
  Plan semanal → Exportar**. La navegación es `Resumen · Datos · Demanda ·
  Grupos · Plan semanal · Análisis · Configuración`.
- La guía del Resumen refleja esa secuencia y el diagnóstico por inscripción
  real muestra ajustes en Análisis.
- La edición de Demanda y Grupos valida en línea duplicados, cupos y layouts
  antes de disparar el guardado.
- El diagnóstico de validación habla de grupos, materias, docentes y espacios
  (no de secciones/cohortes).
- La exportación muestra un error accionable si la oferta todavía tiene
  incidencias.

## 6. Fuera de alcance de esta etapa

- Planes de estudio, currículo, cohortes, matrícula nominal, carrera,
  prerrequisitos y reglas de inscripción.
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
