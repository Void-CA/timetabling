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
        aliases: &["type", "tipo de espacio", "clasificación", "clasificacion", "categoría", "categoria"],
        required: false,
        kind: FieldKind::List,
        help: "Clasificación principal del espacio, por ejemplo: aula, laboratorio, taller. Se guarda como etiqueta en minúsculas y sin acentos.",
    },
    DatasetField {
        key: "caracteristicas",
        label: "Características",
        aliases: &["tags", "caracteristicas", "recursos", "equipamiento", "extras"],
        required: false,
        kind: FieldKind::List,
        help: "Etiquetas adicionales separadas por punto y coma (;), por ejemplo: proyector; computo. Se guardan en minúsculas y sin acentos.",
    },
];

const SPACE_NOTES: &[&str] = &[
    "Completá la hoja «Datos»: la primera fila ya tiene los encabezados y no debe modificarse.",
    "Podés agregar o quitar filas, pero no columnas. Las columnas desconocidas se ignoran con una advertencia.",
    "El tipo y las características se guardan como etiquetas normalizadas (minúsculas y sin acentos), separadas por punto y coma (;).",
    "La disponibilidad y la ubicación en el plano no se importan desde esta plantilla: se conservan si el espacio ya existía y se editan en Espacios.",
];

const SPACE_EXAMPLES: &[&[&str]] = &[
    &["A101", "Aula 101", "40", "aula", "proyector; pizarra"],
    &["LAB-01", "Laboratorio de cómputo", "35", "laboratorio", "computo"],
];


const DEMAND_FIELDS: &[DatasetField] = &[
    DatasetField {
        key: "materia",
        label: "Materia",
        aliases: &["subject_id", "materia", "codigo materia", "código materia", "subject"],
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
        aliases: &["students", "estudiantes", "alumnos", "cantidad", "matricula", "matrícula"],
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

const DEMAND_EXAMPLES: &[&[&str]] = &[
    &["mate-1", "Diurno", "58"],
    &["mate-1", "Sabatino", "24"],
];

const SCHEMAS: &[DatasetSchema] = &[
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
        description: "Inventario de aulas, laboratorios y otros espacios con su capacidad y etiquetas.",
        entity: "space",
        template_file: "plantilla-espacios.xlsx",
        fields: SPACE_FIELDS,
        notes: SPACE_NOTES,
        examples: SPACE_EXAMPLES,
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

pub(crate) fn strip_accents(value: &str) -> String {
    value
        .chars()
        .map(|ch| match ch {
            'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            'Á' | 'À' | 'Ä' | 'Â' | 'Ã' => 'A',
            'É' | 'È' | 'Ë' | 'Ê' => 'E',
            'Í' | 'Ì' | 'Ï' | 'Î' => 'I',
            'Ó' | 'Ò' | 'Ö' | 'Ô' | 'Õ' => 'O',
            'Ú' | 'Ù' | 'Ü' | 'Û' => 'U',
            'Ñ' => 'N',
            'Ç' => 'C',
            other => other,
        })
        .collect()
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

/// Normaliza una etiqueta de espacio: minúsculas, sin acentos, sin extremos y
/// con espacios internos colapsados. Conserva guiones y otros separadores
/// simples para no sorprender al usuario.
pub(crate) fn normalize_tag(value: &str) -> String {
    strip_accents(value.trim())
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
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
