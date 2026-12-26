//! Rust geometry engine for the GIMP palette renderer.
//!
//! Geometry and layout are generated in Rust and exposed to the GIMP
//! Python adapter through PyO3.

mod geometry;
mod palette;
mod params;
mod primitives;

use palette::PalettePlan;
use params::PaletteParams;
use primitives::{LineSpec, RectSpec};

use pyo3::prelude::*;

#[pymodule]
fn _geometry(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PaletteParams>()?;
    m.add_class::<RectSpec>()?;
    m.add_class::<LineSpec>()?;
    m.add_class::<PalettePlan>()?;
    m.add_function(wrap_pyfunction!(build_palette, m)?)?;
    Ok(())
}

#[pyfunction]
#[pyo3(signature = (params = None))]
fn build_palette(params: Option<PaletteParams>) -> PalettePlan {
    let params = params.unwrap_or_else(PaletteParams::defaults);
    PalettePlan::build(&params)
}
