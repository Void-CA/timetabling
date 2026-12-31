use crate::text::strip_accents;

/// Contrato de un conjunto de datos de adquisición.
///
/// El esquema es la única fuente de verdad: de aquí salen la plantilla, la
/// validación de columnas y la pantalla de importación. No describe entidades
/// del dominio ni formatos de archivo; describe lo que una persona reconoce.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    Text,
    PositiveInt,
    OptionalPositiveInt,
    List,
}

#[derive(Debug, Clone, Copy)]
pub struct DatasetField {
    pub key: &'static str,
    pub label: &'static str,
    pub aliases: &'static [&'static str],
    pub required: bool,
    pub kind: FieldKind,
    pub help: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct DatasetSchema {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    /// Entidad de destino principal (`teacher`, `space`, …). Se usa para
    /// mostrar el estado actual y enlazar con la vista de administración.
    pub entity: &'static str,
    pub template_file: &'static str,
    pub fields: &'static [DatasetField],
    pub notes: &'static [&'static str],
    pub examples: &'static [&'static [&'static str]],
}

pub const DATA_SHEET: &str = "Datos";
pub const EXAMPLE_SHEET: &str = "Ejemplo";
pub const INSTRUCTIONS_SHEET: &str = "Instrucciones";

const TEACHER_FIELDS: &[DatasetField] = &[
    DatasetField {
        key: "codigo",
        label: "Código",
        aliases: &[
            "id",
            "clave",
            "identificador",
            "code",
            "código de docente",
            "codigo de docente",
            "cédula",
            "cedula",
        ],
        required: true,
        kind: FieldKind::Text,
        help: "Identificador único del docente (código de empleado, cédula o una abreviatura estable). Si el código ya existe, se actualiza.",
    },
    DatasetField {
        key: "nombre",
        label: "Nombre",
        aliases: &["name", "docente", "nombre completo", "nombre del docente"],
        required: true,
        kind: FieldKind::Text,
        help: "Nombre del docente tal como se muestra en los horarios.",
    },
    DatasetField {
        key: "areas",
        label: "Áreas habilitadas",
        aliases: &[
            "areas",
            "áreas",
            "area",
            "área",
            "especialidad",
            "especialidades",
        ],
        required: true,
        kind: FieldKind::List,
        help: "Una o más áreas separadas por punto y coma (;), por ejemplo: Matemática; Computación. Si un área no existe, se crea al aplicar.",
    },
    DatasetField {
        key: "carga_maxima",
        label: "Carga máxima semanal (períodos)",
        aliases: &[
            "max_weekly_periods",
            "carga maxima",
            "carga máxima",
            "carga maxima semanal",
            "carga máxima semanal",
            "carga horaria maxima",
            "carga horaria máxima",
            "tope semanal",
            "tope",
        ],
        required: false,
        kind: FieldKind::OptionalPositiveInt,
        help: "Tope duro de períodos semanales. Dejalo vacío si no hay un tope definido.",
    },
];

const TEACHER_NOTES: &[&str] = &[
    "Completá la hoja «Datos»: la primera fila ya tiene los encabezados y no debe modificarse.",
    "Podés agregar o quitar filas, pero no columnas. Las columnas desconocidas se ignoran con una advertencia.",
    "Las listas se separan con punto y coma (;).",
    "La disponibilidad docente no se importa desde esta plantilla: se conserva si el docente ya existía y se edita en Recursos.",
];

const TEACHER_EXAMPLES: &[&[&str]] = &[
    &["DOC-001", "Ana Pérez", "Matemática; Computación", "20"],
    &["DOC-002", "Luis Gómez", "Diseño", ""],
];

const SPACE_FIELDS: &[DatasetField] = &[
    DatasetField {
        key: "codigo",
        label: "Código",
        aliases: &[
            "id",
            "clave",
            "identificador",
            "code",
            "código de espacio",
            "codigo de espacio",
            "código de aula",
            "codigo de aula",
        ],
        required: true,
        kind: FieldKind::Text,
        help: "Identificador único del espacio (código institucional del aula o laboratorio). Si el código ya existe, se actualiza.",
    },
    DatasetField {
        key: "nombre",
        label: "Nombre",
        aliases: &["name", "espacio", "nombre del espacio", "aula"],
        required: true,
        kind: FieldKind::Text,
        help: "Nombre del espacio tal como se muestra en los horarios.",
    },
    DatasetField {
        key: "capacidad",
        label: "Capacidad",
        aliases: &["capacity", "aforo", "alumnos", "capacidad (estudiantes)"],
        required: true,
        kind: FieldKind::PositiveInt,
        help: "Cantidad máxima de estudiantes. Debe ser un número entero mayor que 0.",
    },
    DatasetField {
        key: "tipo",
        label: "Tipo",
        aliases: &[
            "type",
            "kind",
            "space_kind",
            "tipo de espacio",
            "clasificación",
            "clasificacion",
            "categoría",
            "categoria",
        ],
        required: true,
        kind: FieldKind::Text,
        help: "Tipo de espacio. Valores permitidos: Aula, Taller de Electromecánica, Salón de Cómputo, Laboratorio de Robótica, Laboratorio de Electrónica, Taller de Dibujo.",
    },
];

const SPACE_NOTES: &[&str] = &[
    "Completá la hoja «Datos»: la primera fila ya tiene los encabezados y no debe modificarse.",
    "Podés agregar o quitar filas, pero no columnas. Las columnas desconocidas se ignoran con una advertencia.",
    "El tipo debe ser uno de los valores permitidos: Aula, Taller de Electromecánica, Salón de Cómputo, Laboratorio de Robótica, Laboratorio de Electrónica o Taller de Dibujo.",
    "La disponibilidad y la ubicación en el plano no se importan desde esta plantilla: se conservan si el espacio ya existía y se editan en Espacios.",
];

const SPACE_EXAMPLES: &[&[&str]] = &[
    &["A101", "Aula 101", "40", "Aula"],
    &["LAB-01", "Laboratorio de cómputo", "35", "Salón de Cómputo"],
];

const DEMAND_FIELDS: &[DatasetField] = &[
    DatasetField {
        key: "materia",
        label: "Materia",
        aliases: &[
            "subject_id",
            "materia",
            "codigo materia",
            "código materia",
            "subject",
        ],
        required: true,
        kind: FieldKind::Text,
        help: "Código de la materia tal como existe en el catálogo (por ejemplo mate-1).",
    },
    DatasetField {
        key: "turno",
        label: "Turno",
        aliases: &["shift", "turno", "jornada"],
        required: true,
        kind: FieldKind::Text,
        help: "Turno de la demanda, por ejemplo Diurno o Sabatino.",
    },
    DatasetField {
        key: "estudiantes",
        label: "Estudiantes",
        aliases: &[
            "students",
            "estudiantes",
            "alumnos",
            "cantidad",
            "matricula",
            "matrícula",
        ],
        required: true,
        kind: FieldKind::PositiveInt,
        help: "Cantidad esperada de estudiantes que cursarán la materia en ese turno.",
    },
];

const DEMAND_NOTES: &[&str] = &[
    "Completá la hoja «Datos»: la primera fila ya tiene los encabezados y no debe modificarse.",
    "Cada fila es una demanda de materia + turno; si ya existe se actualiza.",
    "La materia debe existir en el catálogo. Después de importar, generá la oferta de grupos.",
];

const DEMAND_EXAMPLES: &[&[&str]] = &[&["mate-1", "Diurno", "58"], &["mate-1", "Sabatino", "24"]];

const SUBJECT_FIELDS: &[DatasetField] = &[
    DatasetField {
        key: "codigo",
        label: "Código",
        aliases: &[
            "id",
            "clave",
            "identificador",
            "codigo materia",
            "código materia",
            "codigo de materia",
            "código de materia",
        ],
        required: true,
        kind: FieldKind::Text,
        help: "Identificador único de la materia (por ejemplo mate-1). Si el código ya existe, se actualiza.",
    },
    DatasetField {
        key: "nombre",
        label: "Nombre",
        aliases: &["name", "materia", "nombre de la materia", "asignatura"],
        required: true,
        kind: FieldKind::Text,
        help: "Nombre de la materia tal como se muestra en la oferta.",
    },
    DatasetField {
        key: "area",
        label: "Área",
        aliases: &[
            "area_id",
            "área",
            "area",
            "área de conocimiento",
            "area de conocimiento",
        ],
        required: true,
        kind: FieldKind::Text,
        help: "Área principal de la materia. Si no existe, se crea en la misma operación.",
    },
    DatasetField {
        key: "periodos",
        label: "Períodos semanales",
        aliases: &[
            "weekly_periods",
            "periodos",
            "períodos",
            "periodos semanales",
            "períodos semanales",
            "carga semanal",
        ],
        required: true,
        kind: FieldKind::PositiveInt,
        help: "Carga semanal de la materia en períodos (por ejemplo 4).",
    },
    DatasetField {
        key: "tipo_espacio",
        label: "Tipo de espacio",
        aliases: &[
            "required_kind",
            "kind",
            "tipo_espacio",
            "tipo de espacio",
            "tipo",
            "espacio",
        ],
        required: false,
        kind: FieldKind::Text,
        help: "Tipo de espacio requerido por la materia: Aula, Taller de Electromecánica, Salón de Cómputo, Laboratorio de Robótica, Laboratorio de Electrónica o Taller de Dibujo. Si se deja vacío, Aula.",
    },
];

const SUBJECT_NOTES: &[&str] = &[
    "Completá la hoja «Datos»: la primera fila ya tiene los encabezados y no debe modificarse.",
    "Cada fila es una materia; si el código ya existe se actualiza.",
    "Si el área no existe, se crea automáticamente en la misma importación.",
    "El tipo de espacio requerido debe ser uno de los valores permitidos: Aula, Taller de Electromecánica, Salón de Cómputo, Laboratorio de Robótica, Laboratorio de Electrónica o Taller de Dibujo. Si se deja vacío, se usa Aula.",
];

const SUBJECT_EXAMPLES: &[&[&str]] = &[
    &["mate-1", "Matemática I", "Matemática", "4", "Aula"],
    &[
        "prog-1",
        "Programación I",
        "Computación",
        "3",
        "Salón de Cómputo",
    ],
];

const CURRICULUM_FIELDS: &[DatasetField] = &[
    DatasetField {
        key: "carrera",
        label: "Carrera",
        aliases: &["program", "programa", "career", "carrera"],
        required: true,
        kind: FieldKind::Text,
        help: "Nombre de la carrera o programa. Si no existe, se crea en la misma importación.",
    },
    DatasetField {
        key: "plan",
        label: "Plan",
        aliases: &["plan_name", "plan", "nombre del plan", "plan de estudios"],
        required: true,
        kind: FieldKind::Text,
        help: "Nombre del plan activo de la carrera, por ejemplo 2026.",
    },
    DatasetField {
        key: "tipo_periodo",
        label: "Tipo de período",
        aliases: &[
            "term_label",
            "tipo_periodo",
            "tipo de periodo",
            "tipo de período",
        ],
        required: false,
        kind: FieldKind::Text,
        help: "Etiqueta de los niveles del plan: Cuatrimestre o Semestre. Si se deja vacío, Cuatrimestre.",
    },
    DatasetField {
        key: "periodo",
        label: "Período",
        aliases: &[
            "level",
            "nivel",
            "cuatrimestre",
            "semestre",
            "ciclo",
            "periodo",
        ],
        required: true,
        kind: FieldKind::PositiveInt,
        help: "Número de nivel dentro del plan (1 = primero). Debe ser mayor que 0.",
    },
    DatasetField {
        key: "materia",
        label: "Código materia",
        aliases: &[
            "subject_id",
            "codigo",
            "código",
            "codigo materia",
            "código materia",
            "clave",
            "id",
        ],
        required: true,
        kind: FieldKind::Text,
        help: "Código de la materia. Si ya existe en el catálogo, se reutiliza y actualiza; si no, se crea.",
    },
    DatasetField {
        key: "nombre",
        label: "Nombre",
        aliases: &["name", "materia", "nombre de la materia", "asignatura"],
        required: true,
        kind: FieldKind::Text,
        help: "Nombre de la materia tal como se muestra en la oferta.",
    },
    DatasetField {
        key: "area",
        label: "Área",
        aliases: &[
            "area_id",
            "área",
            "area",
            "área de conocimiento",
            "area de conocimiento",
        ],
        required: true,
        kind: FieldKind::Text,
        help: "Área principal de la materia. Si no existe, se crea en la misma importación.",
    },
    DatasetField {
        key: "periodos",
        label: "Períodos semanales",
        aliases: &[
            "weekly_periods",
            "periodos",
            "períodos",
            "periodos semanales",
            "períodos semanales",
            "carga semanal",
        ],
        required: true,
        kind: FieldKind::PositiveInt,
        help: "Carga semanal de la materia en períodos (por ejemplo 4).",
    },
    DatasetField {
        key: "tipo_espacio",
        label: "Tipo de espacio",
        aliases: &[
            "required_kind",
            "kind",
            "tipo_espacio",
            "tipo de espacio",
            "tipo",
            "espacio",
        ],
        required: false,
        kind: FieldKind::Text,
        help: "Tipo de espacio requerido: Aula, Taller de Electromecánica, Salón de Cómputo, Laboratorio de Robótica, Laboratorio de Electrónica o Taller de Dibujo. Si se deja vacío, Aula.",
    },
    DatasetField {
        key: "prerrequisitos",
        label: "Prerrequisitos",
        aliases: &[
            "prerequisites",
            "prerrequisitos",
            "prerrequisito",
            "requisitos",
            "correlativas",
        ],
        required: false,
        kind: FieldKind::List,
        help: "Códigos de materias prerrequisito del mismo plan, separados por punto y coma (;). Vacío si no tiene.",
    },
];

const CURRICULUM_NOTES: &[&str] = &[
    "Completá la hoja «Datos»: la primera fila ya tiene los encabezados y no debe modificarse.",
    "Cada fila ubica una materia en un nivel del plan activo de una carrera.",
    "Las carreras, áreas y materias que no existan se crean; las existentes se actualizan.",
    "Los prerrequisitos se indican por código de materia y deben pertenecer al mismo plan.",
    "La malla no puede tener ciclos de prerrequisitos: si los hay, la importación no se aplica.",
    "Una carrera queda con un solo plan activo; si ya existía, se actualiza su nombre y su cantidad de niveles no se reduce.",
];

const CURRICULUM_EXAMPLES: &[&[&str]] = &[
    &[
        "Ingeniería Electromecánica",
        "2026",
        "Cuatrimestre",
        "1",
        "mate-1",
        "Matemática I",
        "Matemática",
        "4",
        "Aula",
        "",
    ],
    &[
        "Ingeniería Electromecánica",
        "2026",
        "Cuatrimestre",
        "2",
        "mate-2",
        "Matemática II",
        "Matemática",
        "4",
        "Aula",
        "mate-1",
    ],
];

const ENROLLMENT_FIELDS: &[DatasetField] = &[
    DatasetField {
        key: "grupo",
        label: "Grupo",
        aliases: &[
            "group_id",
            "grupo",
            "grupo_id",
            "código grupo",
            "codigo grupo",
        ],
        required: true,
        kind: FieldKind::Text,
        help: "Código del grupo ofertado, por ejemplo mate-1-G1.",
    },
    DatasetField {
        key: "inscriptos",
        label: "Inscriptos",
        aliases: &[
            "enrolled_students",
            "inscriptos",
            "estudiantes",
            "alumnos",
            "matrícula real",
        ],
        required: true,
        kind: FieldKind::PositiveInt,
        help: "Cantidad real de estudiantes inscritos en el grupo.",
    },
];

const ENROLLMENT_NOTES: &[&str] = &[
    "Completá la hoja «Datos»: la primera fila ya tiene los encabezados y no debe modificarse.",
    "Cada fila actualiza los inscriptos reales de un grupo existente.",
    "Sirve para revisar sobrecupo o subocupación después de la inscripción.",
];

const ENROLLMENT_EXAMPLES: &[&[&str]] = &[&["mate-1-G1", "29"], &["prog-1-G1", "24"]];

const AVAILABILITY_FIELDS: &[DatasetField] = &[
    DatasetField {
        key: "recurso",
        label: "Tipo de recurso",
        aliases: &["resource_type", "tipo", "tipo de recurso", "recurso"],
        required: true,
        kind: FieldKind::Text,
        help: "Tipo de recurso: Docente o Espacio.",
    },
    DatasetField {
        key: "codigo",
        label: "Código",
        aliases: &[
            "code",
            "codigo",
            "código",
            "id",
            "código de docente",
            "código de espacio",
        ],
        required: true,
        kind: FieldKind::Text,
        help: "Código del docente o espacio cuya disponibilidad se declara.",
    },
    DatasetField {
        key: "ventanas",
        label: "Disponibilidad",
        aliases: &["windows", "disponibilidad", "ventanas", "horario"],
        required: false,
        kind: FieldKind::Text,
        help: "Ventanas separadas por punto y coma con formato «Día HH:MM-HH:MM», por ejemplo: Lunes 08:00-12:00; Martes 08:00-10:00. Vacío significa sin restricción declarada.",
    },
];

const AVAILABILITY_NOTES: &[&str] = &[
    "Completá la hoja «Datos»: la primera fila ya tiene los encabezados y no debe modificarse.",
    "Cada fila reemplaza la disponibilidad declarada del recurso.",
    "Formato de ventana: Día HH:MM-HH:MM separadas por punto y coma (;), por ejemplo «Lunes 08:00-12:00; Jueves 14:00-16:40».",
    "Si la celda de disponibilidad queda vacía, el recurso queda sin restricción declarada.",
];

const AVAILABILITY_EXAMPLES: &[&[&str]] = &[
    &["Docente", "t-comp", "Lunes 13:00-16:40"],
    &["Espacio", "a101", ""],
];

const PLANNING_FIELDS: &[DatasetField] = &[
    DatasetField {
        key: "codigo",
        label: "Código materia",
        aliases: &[
            "id",
            "clave",
            "codigo materia",
            "código materia",
            "codigo de materia",
            "código de materia",
        ],
        required: true,
        kind: FieldKind::Text,
        help: "Identificador único de la materia (por ejemplo mate-1).",
    },
    DatasetField {
        key: "nombre",
        label: "Nombre",
        aliases: &["name", "materia", "nombre de la materia", "asignatura"],
        required: true,
        kind: FieldKind::Text,
        help: "Nombre de la materia tal como se muestra en la oferta.",
    },
    DatasetField {
        key: "area",
        label: "Área",
        aliases: &[
            "area_id",
            "área",
            "area",
            "área de conocimiento",
            "area de conocimiento",
        ],
        required: true,
        kind: FieldKind::Text,
        help: "Área principal de la materia. Si no existe, se crea en la misma operación.",
    },
    DatasetField {
        key: "periodos",
        label: "Períodos semanales",
        aliases: &[
            "weekly_periods",
            "periodos",
            "períodos",
            "periodos semanales",
            "períodos semanales",
            "carga semanal",
        ],
        required: true,
        kind: FieldKind::PositiveInt,
        help: "Carga semanal de la materia en períodos (por ejemplo 4).",
    },
    DatasetField {
        key: "tipo_espacio",
        label: "Tipo de espacio",
        aliases: &[
            "required_kind",
            "kind",
            "tipo_espacio",
            "tipo de espacio",
            "tipo",
            "espacio",
        ],
        required: false,
        kind: FieldKind::Text,
        help: "Tipo de espacio requerido: Aula, Taller de Electromecánica, Salón de Cómputo, Laboratorio de Robótica, Laboratorio de Electrónica o Taller de Dibujo. Si se deja vacío, Aula.",
    },
    DatasetField {
        key: "turno",
        label: "Turno",
        aliases: &["shift", "turno", "jornada"],
        required: true,
        kind: FieldKind::Text,
        help: "Turno de la demanda, por ejemplo Diurno o Sabatino.",
    },
    DatasetField {
        key: "estudiantes",
        label: "Estudiantes",
        aliases: &[
            "students",
            "estudiantes",
            "alumnos",
            "cantidad",
            "matricula",
            "matrícula",
        ],
        required: true,
        kind: FieldKind::PositiveInt,
        help: "Cantidad esperada de estudiantes que cursarán la materia en ese turno.",
    },
];

const PLANNING_NOTES: &[&str] = &[
    "Completá la hoja «Datos»: la primera fila ya tiene los encabezados y no debe modificarse.",
    "Una misma materia puede repetirse para varios turnos; sus datos de catálogo deben coincidir.",
    "Si un área no existe, se crea automáticamente en la misma importación.",
];

const PLANNING_EXAMPLES: &[&[&str]] = &[
    &[
        "mate-1",
        "Matemática I",
        "Matemática",
        "4",
        "Aula",
        "Diurno",
        "58",
    ],
    &[
        "mate-1",
        "Matemática I",
        "Matemática",
        "4",
        "Aula",
        "Sabatino",
        "24",
    ],
    &[
        "prog-1",
        "Programación I",
        "Computación",
        "3",
        "Salón de Cómputo",
        "Diurno",
        "45",
    ],
];

const SCHEMAS: &[DatasetSchema] = &[
    DatasetSchema {
        id: "planning",
        title: "Materias y demanda",
        description: "Carga conjunta del catálogo de materias y la demanda esperada por turno.",
        entity: "planning",
        template_file: "plantilla-materias-demanda.xlsx",
        fields: PLANNING_FIELDS,
        notes: PLANNING_NOTES,
        examples: PLANNING_EXAMPLES,
    },
    DatasetSchema {
        id: "teachers",
        title: "Docentes",
        description: "Listado de docentes con sus áreas habilitadas y carga máxima semanal.",
        entity: "teacher",
        template_file: "plantilla-docentes.xlsx",
        fields: TEACHER_FIELDS,
        notes: TEACHER_NOTES,
        examples: TEACHER_EXAMPLES,
    },
    DatasetSchema {
        id: "spaces",
        title: "Espacios",
        description: "Inventario de aulas, laboratorios y otros espacios con su capacidad y tipo.",
        entity: "space",
        template_file: "plantilla-espacios.xlsx",
        fields: SPACE_FIELDS,
        notes: SPACE_NOTES,
        examples: SPACE_EXAMPLES,
    },
    DatasetSchema {
        id: "subjects",
        title: "Materias",
        description: "Catálogo de materias con su área, carga semanal y tipo de espacio requerido.",
        entity: "subject",
        template_file: "plantilla-materias.xlsx",
        fields: SUBJECT_FIELDS,
        notes: SUBJECT_NOTES,
        examples: SUBJECT_EXAMPLES,
    },
    DatasetSchema {
        id: "curriculum",
        title: "Malla curricular",
        description: "Carreras, plan activo, materias por cuatrimestre o semestre y prerrequisitos.",
        entity: "program",
        template_file: "plantilla-malla-curricular.xlsx",
        fields: CURRICULUM_FIELDS,
        notes: CURRICULUM_NOTES,
        examples: CURRICULUM_EXAMPLES,
    },
    DatasetSchema {
        id: "availability",
        title: "Disponibilidad",
        description: "Disponibilidad declarada de docentes y espacios por día y horario.",
        entity: "availability",
        template_file: "plantilla-disponibilidad.xlsx",
        fields: AVAILABILITY_FIELDS,
        notes: AVAILABILITY_NOTES,
        examples: AVAILABILITY_EXAMPLES,
    },
    DatasetSchema {
        id: "enrollments",
        title: "Inscripción real",
        description: "Inscriptos reales por grupo para revisar la oferta después de la inscripción.",
        entity: "enrollment",
        template_file: "plantilla-inscripcion.xlsx",
        fields: ENROLLMENT_FIELDS,
        notes: ENROLLMENT_NOTES,
        examples: ENROLLMENT_EXAMPLES,
    },
    DatasetSchema {
        id: "demands",
        title: "Demanda",
        description: "Estudiantes esperados por materia y turno para generar la oferta de grupos.",
        entity: "demand",
        template_file: "plantilla-demanda.xlsx",
        fields: DEMAND_FIELDS,
        notes: DEMAND_NOTES,
        examples: DEMAND_EXAMPLES,
    },
];

pub fn all_schemas() -> &'static [DatasetSchema] {
    SCHEMAS
}

pub fn find_schema(id: &str) -> Option<&'static DatasetSchema> {
    SCHEMAS
        .iter()
        .find(|schema| schema.id.eq_ignore_ascii_case(id.trim()))
}

/// Normaliza encabezados, nombres de áreas y demás textos de comparación:
/// minúsculas, sin acentos, sin `_`/`-` y con espacios colapsados.
pub(crate) fn normalize_key(value: &str) -> String {
    let stripped = strip_accents(value.trim()).to_lowercase();
    let mut out = String::new();
    let mut pending_space = false;
    for ch in stripped.chars() {
        if ch.is_alphanumeric() {
            if pending_space && !out.is_empty() {
                out.push(' ');
            }
            pending_space = false;
            out.push(ch);
        } else {
            pending_space = true;
        }
    }
    out
}

pub(crate) fn slugify(value: &str) -> String {
    let normalized = strip_accents(value.trim()).to_lowercase();
    let mut out = String::new();
    let mut last_dash = false;
    for ch in normalized.chars() {
        if ch.is_alphanumeric() {
            out.push(ch);
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

pub(crate) fn split_list(value: &str) -> Vec<String> {
    value
        .split([';', '|', '\n'])
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_string)
        .collect()
}
