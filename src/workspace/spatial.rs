use serde::{Deserialize, Serialize};

pub const DEFAULT_CANVAS_WIDTH: u32 = 1000;
pub const DEFAULT_CANVAS_HEIGHT: u32 = 700;

/// Dimensiones del lienzo lógico en unidades del `viewBox` SVG.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpatialCanvas {
    pub width: u32,
    pub height: u32,
}

impl Default for SpatialCanvas {
    fn default() -> Self {
        Self {
            width: DEFAULT_CANVAS_WIDTH,
            height: DEFAULT_CANVAS_HEIGHT,
        }
    }
}

/// Rectángulo que ubica un espacio en el lienzo espacial.
///
/// La referencia es siempre por `space_id`: nombre, capacidad, tags y
/// disponibilidad viven en el espacio del dominio institucional.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpacePlacement {
    pub space_id: String,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Capa opcional de organización espacial del workspace.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpatialLayout {
    #[serde(default)]
    pub canvas: SpatialCanvas,
    #[serde(default)]
    pub placements: Vec<SpacePlacement>,
}
