use crate::geometry::{horizontal_line, vertical_line, Bounds};
use crate::params::{
    PaletteParams, BG, CROSS_PLANK_POSITIONS, PLANK_GAPS, PLANK_WIDTHS, WOOD, WOOD_LINE,
};
use crate::primitives::{LineSpec, RectSpec};

use nalgebra::Point2;
use pyo3::prelude::*;

#[pyclass]
#[derive(Clone, Debug)]
pub struct PalettePlan {
    #[pyo3(get)]
    pub canvas: RectSpec,
    #[pyo3(get)]
    pub palette: RectSpec,
    #[pyo3(get)]
    pub base_rectangles: Vec<RectSpec>,
    #[pyo3(get)]
    pub vertical_planks: Vec<RectSpec>,
    #[pyo3(get)]
    pub cross_planks: Vec<RectSpec>,
    #[pyo3(get)]
    pub vertical_outlines: Vec<LineSpec>,
    #[pyo3(get)]
    pub cross_outlines: Vec<LineSpec>,
    #[pyo3(get)]
    pub outer_outline: Vec<LineSpec>,
}

impl PalettePlan {
    pub fn build(params: &PaletteParams) -> Self {
        assert!(params.canvas_width > 0, "canvas width must be positive");
        assert!(params.canvas_height > 0, "canvas height must be positive");
        assert!(params.palette_width > 0, "palette width must be positive");
        assert!(params.palette_height > 0, "palette height must be positive");
        assert!(params.cross_plank_thickness > 0, "cross-plank thickness must be positive");
        assert!(params.base_line_width > 0, "outline width must be positive");
        assert!(params.canvas_width >= params.palette_width, "palette is wider than canvas");
        assert!(params.canvas_height >= params.palette_height, "palette is taller than canvas");
        assert!(PLANK_WIDTHS.iter().all(|&width| width > 0));
        assert!(PLANK_GAPS.iter().all(|&gap| gap >= 0));
        assert_eq!(
            PLANK_WIDTHS.iter().sum::<i32>() + PLANK_GAPS.iter().sum::<i32>(),
            params.palette_width,
            "vertical plank widths and gaps must equal palette width",
        );
        assert!(CROSS_PLANK_POSITIONS.iter().all(|&y| {
            y >= 0 && y + params.cross_plank_thickness <= params.palette_height
        }), "cross-plank lies outside palette bounds");

        let palette_x = (params.canvas_width - params.palette_width) / 2;
        let palette_y = (params.canvas_height - params.palette_height) / 2;

        let bounds = Bounds::from_xywh(
            palette_x,
            palette_y,
            params.palette_width,
            params.palette_height,
        );
        let _palette_centre: Point2<f64> = bounds.centre();

        let canvas = RectSpec::new(0, 0, params.canvas_width, params.canvas_height, BG);
        let palette = RectSpec::new(
            bounds.left,
            bounds.top,
            bounds.width(),
            bounds.height(),
            BG,
        );
        let base_rectangles = vec![palette];

        // Five vertical planks, separated by the four original white gaps.
        let mut vertical_planks = Vec::with_capacity(PLANK_WIDTHS.len());
        let mut plank_x = bounds.left;

        for (index, &width) in PLANK_WIDTHS.iter().enumerate() {
            vertical_planks.push(RectSpec::new(
                plank_x,
                bounds.top,
                width,
                bounds.height(),
                WOOD,
            ));

            plank_x += width;
            if index < PLANK_GAPS.len() {
                plank_x += PLANK_GAPS[index];
            }
        }

        // Three cross-planks are laid over the vertical planks.
        let mut cross_planks = Vec::with_capacity(CROSS_PLANK_POSITIONS.len());
        for &relative_y in CROSS_PLANK_POSITIONS.iter() {
            cross_planks.push(RectSpec::new(
                bounds.left,
                bounds.top + relative_y,
                bounds.width(),
                params.cross_plank_thickness,
                WOOD,
            ));
        }

        // Both vertical edges of each original plank, including its boundary.
        let mut vertical_outlines = Vec::with_capacity(PLANK_WIDTHS.len() * 2);
        let mut plank_x = bounds.left;

        for (index, &width) in PLANK_WIDTHS.iter().enumerate() {
            let left = plank_x;
            let right = plank_x + width;

            for x in [left, right] {
                let (a, b) = vertical_line(x, bounds.top, bounds.bottom);
                vertical_outlines.push(LineSpec::new(
                    a.x,
                    a.y,
                    b.x,
                    b.y,
                    params.base_line_width,
                    WOOD_LINE,
                ));
            }

            plank_x += width;
            if index < PLANK_GAPS.len() {
                plank_x += PLANK_GAPS[index];
            }
        }

        // Top and bottom edges of each cross-plank.
        let mut cross_outlines = Vec::with_capacity(CROSS_PLANK_POSITIONS.len() * 2);
        for &relative_y in CROSS_PLANK_POSITIONS.iter() {
            let top = bounds.top + relative_y;
            let bottom = top + params.cross_plank_thickness;

            for y in [top, bottom] {
                let (a, b) = horizontal_line(y, bounds.left, bounds.right);
                cross_outlines.push(LineSpec::new(
                    a.x,
                    a.y,
                    b.x,
                    b.y,
                    params.base_line_width,
                    WOOD_LINE,
                ));
            }
        }

        // Four edges around the complete palette.
        let mut outer_outline = Vec::with_capacity(4);
        let edges = [
            (
                Point2::new(f64::from(bounds.left), f64::from(bounds.top)),
                Point2::new(f64::from(bounds.right), f64::from(bounds.top)),
            ),
            (
                Point2::new(f64::from(bounds.left), f64::from(bounds.bottom)),
                Point2::new(f64::from(bounds.right), f64::from(bounds.bottom)),
            ),
            (
                Point2::new(f64::from(bounds.left), f64::from(bounds.top)),
                Point2::new(f64::from(bounds.left), f64::from(bounds.bottom)),
            ),
            (
                Point2::new(f64::from(bounds.right), f64::from(bounds.top)),
                Point2::new(f64::from(bounds.right), f64::from(bounds.bottom)),
            ),
        ];

        for (a, b) in edges {
            outer_outline.push(LineSpec::new(
                a.x,
                a.y,
                b.x,
                b.y,
                params.base_line_width,
                WOOD_LINE,
            ));
        }

        Self {
            canvas,
            palette,
            base_rectangles,
            vertical_planks,
            cross_planks,
            vertical_outlines,
            cross_outlines,
            outer_outline,
        }
    }
}
