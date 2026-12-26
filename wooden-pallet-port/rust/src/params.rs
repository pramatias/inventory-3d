use pyo3::prelude::*;

use crate::primitives::Rgb8;

pub const CANVAS_WIDTH: i32 = 1080;
pub const CANVAS_HEIGHT: i32 = 1080;

pub const FRAME_WIDTH: i32 = 360;
pub const FRAME_HEIGHT: i32 = 960;

pub const BORDER_WIDTH: i32 = 24;
pub const STRIP_WIDTH: i32 = 11;
pub const BASE_LINE_WIDTH: i32 = 6;

pub const WOOD: Rgb8 = (196, 145, 85);
pub const WOOD_LINE: Rgb8 = (96, 62, 30);
pub const BG: Rgb8 = (255, 255, 255);

#[pyclass]
#[derive(Clone, Copy, Debug)]
pub struct FrameParams {
    #[pyo3(get, set)]
    pub canvas_width: i32,
    #[pyo3(get, set)]
    pub canvas_height: i32,
    #[pyo3(get, set)]
    pub frame_width: i32,
    #[pyo3(get, set)]
    pub frame_height: i32,
    #[pyo3(get, set)]
    pub border_width: i32,
    #[pyo3(get, set)]
    pub strip_width: i32,
    #[pyo3(get, set)]
    pub base_line_width: i32,
}

impl FrameParams {
    pub fn defaults() -> Self {
        Self {
            canvas_width: CANVAS_WIDTH,
            canvas_height: CANVAS_HEIGHT,
            frame_width: FRAME_WIDTH,
            frame_height: FRAME_HEIGHT,
            border_width: BORDER_WIDTH,
            strip_width: STRIP_WIDTH,
            base_line_width: BASE_LINE_WIDTH,
        }
    }
}

#[pymethods]
impl FrameParams {
    #[new]
    #[pyo3(signature = (
        canvas_width = CANVAS_WIDTH,
        canvas_height = CANVAS_HEIGHT,
        frame_width = FRAME_WIDTH,
        frame_height = FRAME_HEIGHT,
        border_width = BORDER_WIDTH,
        strip_width = STRIP_WIDTH,
        base_line_width = BASE_LINE_WIDTH,
    ))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        canvas_width: i32,
        canvas_height: i32,
        frame_width: i32,
        frame_height: i32,
        border_width: i32,
        strip_width: i32,
        base_line_width: i32,
    ) -> Self {
        Self {
            canvas_width,
            canvas_height,
            frame_width,
            frame_height,
            border_width,
            strip_width,
            base_line_width,
        }
    }

    /// Perpendicular strip-plus-gap pitch projected onto x/y for 45-degree lines.
    pub fn diagonal_pitch(&self) -> i32 {
        (2.0 * f64::from(self.strip_width) * 2.0_f64.sqrt()).round() as i32
    }
}

// ---------------------------------------------------------------------------
// Wooden pallet parameters
// ---------------------------------------------------------------------------

pub const PALLET_WIDTH: i32 = 270;
pub const PALLET_HEIGHT: i32 = 405;
pub const PALLET_VERTICAL_PLANK_WIDTHS: [i32; 5] = [47, 30, 47, 30, 47];
pub const PALLET_VERTICAL_GAPS: [i32; 4] = [17, 17, 17, 18];
pub const PALLET_CROSS_PLANK_THICKNESS: i32 = 47;
pub const PALLET_CROSS_PLANK_STARTS: [i32; 3] = [0, 179, 358];

/// Parameters for the rotated 80 cm x 120 cm pallet drawing.
///
/// The Vec fields intentionally map to Python lists, making it easy to alter
/// plank widths, gaps, or cross-plank positions from the renderer.
#[pyclass]
#[derive(Clone, Debug)]
pub struct PalletParams {
    #[pyo3(get, set)]
    pub canvas_width: i32,
    #[pyo3(get, set)]
    pub canvas_height: i32,
    #[pyo3(get, set)]
    pub pallet_width: i32,
    #[pyo3(get, set)]
    pub pallet_height: i32,
    #[pyo3(get, set)]
    pub vertical_plank_widths: Vec<i32>,
    #[pyo3(get, set)]
    pub vertical_gaps: Vec<i32>,
    #[pyo3(get, set)]
    pub cross_plank_thickness: i32,
    #[pyo3(get, set)]
    pub cross_plank_starts: Vec<i32>,
    #[pyo3(get, set)]
    pub base_line_width: i32,
}

impl PalletParams {
    pub fn defaults() -> Self {
        Self {
            canvas_width: CANVAS_WIDTH,
            canvas_height: CANVAS_HEIGHT,
            pallet_width: PALLET_WIDTH,
            pallet_height: PALLET_HEIGHT,
            vertical_plank_widths: PALLET_VERTICAL_PLANK_WIDTHS.to_vec(),
            vertical_gaps: PALLET_VERTICAL_GAPS.to_vec(),
            cross_plank_thickness: PALLET_CROSS_PLANK_THICKNESS,
            cross_plank_starts: PALLET_CROSS_PLANK_STARTS.to_vec(),
            base_line_width: BASE_LINE_WIDTH,
        }
    }
}

#[pymethods]
impl PalletParams {
    #[new]
    pub fn new() -> Self {
        Self::defaults()
    }
}
