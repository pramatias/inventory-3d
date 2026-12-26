use pyo3::prelude::*;

use crate::primitives::Rgb8;

pub const CANVAS_WIDTH: i32 = 1080;
pub const CANVAS_HEIGHT: i32 = 1080;

pub const PALETTE_WIDTH: i32 = 270;
pub const PALETTE_HEIGHT: i32 = 405;

pub const PLANK_WIDTHS: [i32; 5] = [47, 30, 47, 30, 47];
pub const PLANK_GAPS: [i32; 4] = [17, 17, 17, 18];

pub const CROSS_PLANK_THICKNESS: i32 = 47;
pub const CROSS_PLANK_POSITIONS: [i32; 3] = [0, 179, 358];

pub const BASE_LINE_WIDTH: i32 = 6;

pub const WOOD: Rgb8 = (196, 145, 85);
pub const WOOD_LINE: Rgb8 = (96, 62, 30);
pub const BG: Rgb8 = (255, 255, 255);

#[pyclass]
#[derive(Clone, Copy, Debug)]
pub struct PaletteParams {
    #[pyo3(get, set)]
    pub canvas_width: i32,
    #[pyo3(get, set)]
    pub canvas_height: i32,
    #[pyo3(get, set)]
    pub palette_width: i32,
    #[pyo3(get, set)]
    pub palette_height: i32,
    #[pyo3(get, set)]
    pub cross_plank_thickness: i32,
    #[pyo3(get, set)]
    pub base_line_width: i32,
}

impl PaletteParams {
    pub fn defaults() -> Self {
        Self {
            canvas_width: CANVAS_WIDTH,
            canvas_height: CANVAS_HEIGHT,
            palette_width: PALETTE_WIDTH,
            palette_height: PALETTE_HEIGHT,
            cross_plank_thickness: CROSS_PLANK_THICKNESS,
            base_line_width: BASE_LINE_WIDTH,
        }
    }
}

#[pymethods]
impl PaletteParams {
    #[new]
    #[pyo3(signature = (
        canvas_width = CANVAS_WIDTH,
        canvas_height = CANVAS_HEIGHT,
        palette_width = PALETTE_WIDTH,
        palette_height = PALETTE_HEIGHT,
        cross_plank_thickness = CROSS_PLANK_THICKNESS,
        base_line_width = BASE_LINE_WIDTH,
    ))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        canvas_width: i32,
        canvas_height: i32,
        palette_width: i32,
        palette_height: i32,
        cross_plank_thickness: i32,
        base_line_width: i32,
    ) -> Self {
        Self {
            canvas_width,
            canvas_height,
            palette_width,
            palette_height,
            cross_plank_thickness,
            base_line_width,
        }
    }
}
