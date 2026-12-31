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

El valor está **antes** de la inscripción. El resultado de la inscripción (cupos
reales) queda como retorno opcional para una fase futura de ajuste.

## 2. Capas y alcance

| Capa | Contenido |
|---|---|
| Catálogo institucional | Áreas, materias (carga semanal y tipo de espacio), docentes (áreas habilitadas, tope y disponibilidad), espacios (capacidad, tipo y disponibilidad), calendario y parámetro global de cupo recomendado |
| Planificación (workspace = período) | Demanda por materia y turno, grupos ofertados, plan semanal, validación y evaluación |
| Salida | Oferta XLSX: código y nombre de materia, grupo, turno, docente, día, hora inicio, hora fin, aula, cupo |

La carrera no se modela por ahora; el turno es un atributo de demanda y grupo y
no tiene calendario propio en esta etapa. Múltiples períodos por workspace
quedan fuera de esta etapa.

## 3. Flujo de trabajo

1. **Datos**: cargar Docentes y Espacios desde plantillas XLSX/CSV (o editar en
   sus vistas). Cargar Materias y Áreas desde `Oferta` o importación de tabla.
2. **Demanda**: cargar estudiantes esperados por materia y turno; ajustar el
   máximo recomendado de grupo.
3. **Grupos**: previsualizar y aplicar la generación desde demanda; revisar o
   ajustar grupos (docente, cupo, tipo de espacio, excepciones).
4. **Plan semanal**: ubicar las sesiones (día, hora, aula, docente) y validar.
5. **Exportar**: descargar `oferta-ulsa.xlsx`. Solo se exporta una oferta
   completa y sin incidencias.

## 4. Adquisición de datos

- Catálogo de conjuntos con esquema único: **Docentes**, **Espacios** y
  **Demanda**. Generación de plantilla XLSX con hojas `Datos`, `Ejemplo` e
  `Instrucciones`; mismo esquema en CSV/TSV.
- La plantilla de Docentes crea áreas faltantes en la misma transacción.
- La importación por tabla mantiene `areas`, `subjects`, `spaces`, `teachers` y
  `demands` como vía avanzada.
- Toda importación valida, previsualiza, aplica atómicamente y registra
  procedencia por fila; no borra entidades ausentes.
- Arranque vacío: catálogo vacío sin materias, demanda ni grupos, conservando el
  calendario predeterminado.

## 5. Principios de UX

- El flujo del producto cabe en una secuencia: **Datos → Demanda → Grupos →
  Plan semanal → Exportar**.
- La guía del Resumen refleja esa secuencia.
- El diagnóstico de validación habla de grupos, materias, docentes y espacios
  (no de secciones/cohortes).
- La exportación muestra un error accionable si la oferta todavía tiene
  incidencias.

## 6. Fuera de alcance de esta etapa

- Planes de estudio, currículo, cohortes, matrícula nominal, carrera,
  prerrequisitos y reglas de inscripción.
- Validación de solapamiento estudiantil entre materias.
- Calendarios por turno.
- Múltiples períodos y comparación histórica.
- Asignación automática de docente/aula/horario y optimización.
- Capacidad institucional integrada.
- Plano espacial en cuadrícula: capa visual opcional de los espacios, sin
  geometría métrica ni efecto en validación o asignación.
- Roles, permisos, multiusuario, historial persistente de importaciones, ETL,
  DSL de mapeo e IA.
- Más generalización del dominio sin un dato concreto que la exija.
