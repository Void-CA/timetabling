use std::collections::BTreeSet;

use crate::api::error::ApiError;
use crate::api::workspace::dto::{SpacePlacementDto, SpatialCanvasDto, SpatialLayoutDto};
use crate::workspace::{SpacePlacement, SpatialCanvas, SpatialLayout};

const MAX_CANVAS_SIDE: u32 = 10_000;

pub(crate) fn spatial_layout_from_dto(dto: SpatialLayoutDto) -> Result<SpatialLayout, ApiError> {
    let canvas = &dto.canvas;
    if canvas.width == 0
        || canvas.height == 0
        || canvas.width > MAX_CANVAS_SIDE
        || canvas.height > MAX_CANVAS_SIDE
    {
        return Err(ApiError::validation(
            "invalid_spatial_layout",
            format!("el lienzo debe medir entre 1 y {MAX_CANVAS_SIDE} unidades por lado"),
            "spatialLayout",
        ));
    }

    let mut seen = BTreeSet::new();
    let mut placements = Vec::with_capacity(dto.placements.len());

    for placement in dto.placements {
        if placement.space_id.trim().is_empty() {
            return Err(ApiError::validation(
                "invalid_spatial_layout",
                "cada ubicación debe referenciar un espacio",
                "spatialLayout",
            ));
        }
        if !seen.insert(placement.space_id.clone()) {
            return Err(ApiError::validation(
                "invalid_spatial_layout",
                format!(
                    "el espacio '{}' tiene más de una ubicación en el plano",
                    placement.space_id
                ),
                "spatialLayout",
            ));
        }
        if placement.width == 0 || placement.height == 0 {
            return Err(ApiError::validation(
                "invalid_spatial_layout",
                format!(
                    "el espacio '{}' debe tener ancho y alto mayores que cero",
                    placement.space_id
                ),
                "spatialLayout",
            ));
        }
        let right = placement.x.checked_add(placement.width);
        let bottom = placement.y.checked_add(placement.height);
        if right.is_none_or(|right| right > canvas.width)
            || bottom.is_none_or(|bottom| bottom > canvas.height)
        {
            return Err(ApiError::validation(
                "invalid_spatial_layout",
                format!("el espacio '{}' queda fuera del lienzo", placement.space_id),
                "spatialLayout",
            ));
        }

        placements.push(SpacePlacement {
            space_id: placement.space_id,
            x: placement.x,
            y: placement.y,
            width: placement.width,
            height: placement.height,
        });
    }

    Ok(SpatialLayout {
        canvas: SpatialCanvas {
            width: canvas.width,
            height: canvas.height,
        },
        placements,
    })
}

pub(crate) fn spatial_layout_to_dto(layout: &SpatialLayout) -> SpatialLayoutDto {
    SpatialLayoutDto {
        canvas: SpatialCanvasDto {
            width: layout.canvas.width,
            height: layout.canvas.height,
        },
        placements: layout
            .placements
            .iter()
            .map(|placement| SpacePlacementDto {
                space_id: placement.space_id.clone(),
                x: placement.x,
                y: placement.y,
                width: placement.width,
                height: placement.height,
            })
            .collect(),
    }
}
