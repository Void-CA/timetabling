use std::collections::BTreeSet;

use crate::api::error::ApiError;
use crate::api::workspace::dto::{SpacePlacementDto, SpatialGridDto, SpatialLayoutDto};
use crate::workspace::{SpacePlacement, SpatialGrid, SpatialLayout};

const MAX_GRID_SIDE: u32 = 50;

pub(crate) fn spatial_layout_from_dto(dto: SpatialLayoutDto) -> Result<SpatialLayout, ApiError> {
    let grid = &dto.grid;
    if grid.columns == 0
        || grid.rows == 0
        || grid.columns > MAX_GRID_SIDE
        || grid.rows > MAX_GRID_SIDE
    {
        return Err(ApiError::validation(
            "invalid_spatial_layout",
            format!("la cuadrícula debe medir entre 1 y {MAX_GRID_SIDE} celdas por lado"),
            "spatialLayout",
        ));
    }

    let mut seen = BTreeSet::new();
    let mut occupied: BTreeSet<(u32, u32)> = BTreeSet::new();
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
        if placement.col_span == 0 || placement.row_span == 0 {
            return Err(ApiError::validation(
                "invalid_spatial_layout",
                format!(
                    "el espacio '{}' debe ocupar al menos una celda de ancho y alto",
                    placement.space_id
                ),
                "spatialLayout",
            ));
        }
        let right = placement.col.checked_add(placement.col_span);
        let bottom = placement.row.checked_add(placement.row_span);
        if right.is_none_or(|right| right > grid.columns)
            || bottom.is_none_or(|bottom| bottom > grid.rows)
        {
            return Err(ApiError::validation(
                "invalid_spatial_layout",
                format!(
                    "el espacio '{}' queda fuera de la cuadrícula",
                    placement.space_id
                ),
                "spatialLayout",
            ));
        }

        for col in placement.col..right.unwrap_or(0) {
            for row in placement.row..bottom.unwrap_or(0) {
                if !occupied.insert((col, row)) {
                    return Err(ApiError::validation(
                        "invalid_spatial_layout",
                        format!(
                            "el espacio '{}' se solapa con otro espacio en la celda ({col}, {row})",
                            placement.space_id
                        ),
                        "spatialLayout",
                    ));
                }
            }
        }

        placements.push(SpacePlacement {
            space_id: placement.space_id,
            col: placement.col,
            row: placement.row,
            col_span: placement.col_span,
            row_span: placement.row_span,
        });
    }

    Ok(SpatialLayout {
        grid: SpatialGrid {
            columns: grid.columns,
            rows: grid.rows,
        },
        placements,
    })
}

pub(crate) fn spatial_layout_to_dto(layout: &SpatialLayout) -> SpatialLayoutDto {
    SpatialLayoutDto {
        grid: SpatialGridDto {
            columns: layout.grid.columns,
            rows: layout.grid.rows,
        },
        placements: layout
            .placements
            .iter()
            .map(|placement| SpacePlacementDto {
                space_id: placement.space_id.clone(),
                col: placement.col,
                row: placement.row,
                col_span: placement.col_span,
                row_span: placement.row_span,
            })
            .collect(),
    }
}
