//! Rust geometry engine for the wooden pallet renderer.
//!
//! The original Script-Fu layout is retained: five full-height vertical
//! planks, four white gaps, then three horizontal cross-planks. Outlines are
//! emitted in the same order as the SCM script.

use nalgebra::{Point2, Vector2};
use pyo3::prelude::*;

use crate::params::{PalletParams, BG, WOOD, WOOD_LINE};
use crate::primitives::{FloatRectSpec, LineSpec};

#[pyclass]
#[derive(Clone, Debug)]
pub struct PalletPlan {
    #[pyo3(get)]
    pub canvas: FloatRectSpec,
    #[pyo3(get)]
    pub pallet: FloatRectSpec,
    #[pyo3(get)]
    pub base_rectangles: Vec<FloatRectSpec>,
    #[pyo3(get)]
    pub vertical_planks: Vec<FloatRectSpec>,
    #[pyo3(get)]
    pub cross_planks: Vec<FloatRectSpec>,
    #[pyo3(get)]
    pub vertical_plank_outlines: Vec<LineSpec>,
    #[pyo3(get)]
    pub cross_plank_outlines: Vec<LineSpec>,
    #[pyo3(get)]
    pub outer_outline: Vec<LineSpec>,
    #[pyo3(get)]
    pub cross_plank_thickness: i32,
}

impl PalletPlan {
    pub fn build(params: &PalletParams) -> Self {
        validate(params);

        // Work in f64 so an odd-height pallet remains exactly centered on an
        // even-height canvas: (1080 - 405) / 2 = 337.5 px.
        let canvas_center = Point2::new(
            f64::from(params.canvas_width) * 0.5,
            f64::from(params.canvas_height) * 0.5,
        );
        let pallet_half_size = Vector2::new(
            f64::from(params.pallet_width) * 0.5,
            f64::from(params.pallet_height) * 0.5,
        );
        let top_left = canvas_center - pallet_half_size;
        let bottom_right = top_left
            + Vector2::new(
                f64::from(params.pallet_width),
                f64::from(params.pallet_height),
            );

        let canvas = FloatRectSpec::new(
            0.0,
            0.0,
            f64::from(params.canvas_width),
            f64::from(params.canvas_height),
            BG,
        );

        // The pallet base is white; the layer itself is also initialized white
        // by the GIMP adapter, matching draw-pallet-base in the SCM script.
        let pallet = FloatRectSpec::new(
            top_left.x,
            top_left.y,
            f64::from(params.pallet_width),
            f64::from(params.pallet_height),
            BG,
        );
        let base_rectangles = vec![pallet];

        // Five original planks run vertically after the 90-degree rotation.
        // Their intervening gaps are left white by not drawing into them.
        let mut vertical_planks = Vec::with_capacity(params.vertical_plank_widths.len());
        let mut vertical_plank_outlines =
            Vec::with_capacity(params.vertical_plank_widths.len() * 2);
        let mut plank_x = top_left.x;

        for (index, plank_width) in params.vertical_plank_widths.iter().enumerate() {
            let plank_width_f64 = f64::from(*plank_width);
            let plank_right = plank_x + plank_width_f64;

            vertical_planks.push(FloatRectSpec::new(
                plank_x,
                top_left.y,
                plank_width_f64,
                f64::from(params.pallet_height),
                WOOD,
            ));

            // Preserve the SCM ordering: left and right edge of each plank.
            vertical_plank_outlines.push(line(
                Point2::new(plank_x, top_left.y),
                Point2::new(plank_x, bottom_right.y),
                params.base_line_width,
                WOOD_LINE,
            ));
            vertical_plank_outlines.push(line(
                Point2::new(plank_right, top_left.y),
                Point2::new(plank_right, bottom_right.y),
                params.base_line_width,
                WOOD_LINE,
            ));

            plank_x = plank_right;
            if let Some(gap) = params.vertical_gaps.get(index) {
                plank_x += f64::from(*gap);
            }
        }

        // Three full-width cross-planks are drawn after the vertical boards,
        // so their wood fill visibly sits on top of the vertical planks.
        let mut cross_planks = Vec::with_capacity(params.cross_plank_starts.len());
        let mut cross_plank_outlines =
            Vec::with_capacity(params.cross_plank_starts.len() * 2);
        let cross_thickness = f64::from(params.cross_plank_thickness);

        for start_y in &params.cross_plank_starts {
            let y_top = top_left.y + f64::from(*start_y);
            let y_bottom = y_top + cross_thickness;

            cross_planks.push(FloatRectSpec::new(
                top_left.x,
                y_top,
                f64::from(params.pallet_width),
                cross_thickness,
                WOOD,
            ));

            // Top and bottom edge for each cross-plank, matching the SCM.
            cross_plank_outlines.push(line(
                Point2::new(top_left.x, y_top),
                Point2::new(bottom_right.x, y_top),
                params.base_line_width,
                WOOD_LINE,
            ));
            cross_plank_outlines.push(line(
                Point2::new(top_left.x, y_bottom),
                Point2::new(bottom_right.x, y_bottom),
                params.base_line_width,
                WOOD_LINE,
            ));
        }

        // Keep the four outer lines separate. The SCM draws these after the
        // plank outlines, even though some perimeter lines are consequently
        // stroked more than once.
        let outer_outline = vec![
            line(
                Point2::new(top_left.x, top_left.y),
                Point2::new(bottom_right.x, top_left.y),
                params.base_line_width,
                WOOD_LINE,
            ),
            line(
                Point2::new(top_left.x, bottom_right.y),
                Point2::new(bottom_right.x, bottom_right.y),
                params.base_line_width,
                WOOD_LINE,
            ),
            line(
                Point2::new(top_left.x, top_left.y),
                Point2::new(top_left.x, bottom_right.y),
                params.base_line_width,
                WOOD_LINE,
            ),
            line(
                Point2::new(bottom_right.x, top_left.y),
                Point2::new(bottom_right.x, bottom_right.y),
                params.base_line_width,
                WOOD_LINE,
            ),
        ];

        Self {
            canvas,
            pallet,
            base_rectangles,
            vertical_planks,
            cross_planks,
            vertical_plank_outlines,
            cross_plank_outlines,
            outer_outline,
            cross_plank_thickness: params.cross_plank_thickness,
        }
    }
}

fn line(
    start: Point2<f64>,
    end: Point2<f64>,
    width: i32,
    color: crate::primitives::Rgb8,
) -> LineSpec {
    LineSpec::new(start.x, start.y, end.x, end.y, width, color)
}

fn validate(params: &PalletParams) {
    assert!(params.canvas_width > 0);
    assert!(params.canvas_height > 0);
    assert!(params.pallet_width > 0);
    assert!(params.pallet_height > 0);
    assert!(params.pallet_width <= params.canvas_width);
    assert!(params.pallet_height <= params.canvas_height);
    assert!(params.base_line_width > 0);
    assert!(params.cross_plank_thickness > 0);

    assert_eq!(params.vertical_plank_widths.len(), 5);
    assert_eq!(params.vertical_gaps.len(), 4);
    assert_eq!(params.cross_plank_starts.len(), 3);
    assert!(params.vertical_plank_widths.iter().all(|width| *width > 0));
    assert!(params.vertical_gaps.iter().all(|gap| *gap >= 0));

    let total_width: i32 = params.vertical_plank_widths.iter().sum::<i32>()
        + params.vertical_gaps.iter().sum::<i32>();
    assert_eq!(total_width, params.pallet_width);

    assert!(params
        .cross_plank_starts
        .iter()
        .all(|start| *start >= 0 && *start + params.cross_plank_thickness <= params.pallet_height));
    assert!(params
        .cross_plank_starts
        .windows(2)
        .all(|pair| pair[0] + params.cross_plank_thickness <= pair[1]));
}

#[cfg(test)]
mod tests {
    use super::PalletPlan;
    use crate::params::PalletParams;

    #[test]
    fn default_layout_matches_palette_scm_coordinates() {
        let plan = PalletPlan::build(&PalletParams::defaults());

        assert_eq!((plan.pallet.x, plan.pallet.y), (405.0, 337.5));
        assert_eq!((plan.pallet.width, plan.pallet.height), (270.0, 405.0));

        assert_eq!(plan.vertical_planks.len(), 5);
        assert_eq!(plan.cross_planks.len(), 3);
        assert_eq!(plan.vertical_plank_outlines.len(), 10);
        assert_eq!(plan.cross_plank_outlines.len(), 6);
        assert_eq!(plan.outer_outline.len(), 4);

        assert_eq!(plan.vertical_planks[0].x, 405.0);
        assert_eq!(plan.vertical_planks[1].x, 469.0);
        assert_eq!(plan.vertical_planks[2].x, 516.0);
        assert_eq!(plan.vertical_planks[3].x, 580.0);
        assert_eq!(plan.vertical_planks[4].x, 628.0);

        assert_eq!(plan.cross_planks[0].y, 337.5);
        assert_eq!(plan.cross_planks[1].y, 516.5);
        assert_eq!(plan.cross_planks[2].y, 695.5);
    }
}
