use serde::{Deserialize, Serialize};

pub const DEFAULT_GRID_COLUMNS: u32 = 12;
pub const DEFAULT_GRID_ROWS: u32 = 8;

/// Tamaño de la cuadrícula lógica del plano espacial.
///
/// Cada celda es una unidad visual sin medida física: no representa metros ni
/// afecta validación, capacidad ni asignación.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpatialGrid {
    pub columns: u32,
    pub rows: u32,
}

impl Default for SpatialGrid {
    fn default() -> Self {
        Self {
            columns: DEFAULT_GRID_COLUMNS,
            rows: DEFAULT_GRID_ROWS,
        }
    }
}

/// Rectángulo en celdas que ubica un espacio dentro de la cuadrícula.
///
/// La referencia es siempre por `space_id`: nombre, capacidad, tags y
/// disponibilidad viven en el espacio del dominio institucional.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpacePlacement {
    pub space_id: String,
    pub col: u32,
    pub row: u32,
    pub col_span: u32,
    pub row_span: u32,
}

/// Capa opcional de organización espacial del workspace.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpatialLayout {
    #[serde(default)]
    pub grid: SpatialGrid,
    #[serde(default)]
    pub placements: Vec<SpacePlacement>,
}
