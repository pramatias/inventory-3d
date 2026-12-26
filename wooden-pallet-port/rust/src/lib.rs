mod frame;
mod geometry;
mod pallet;
mod params;
mod primitives;

use frame::FramePlan;
use pallet::PalletPlan;
use params::{FrameParams, PalletParams};
use primitives::{FloatRectSpec, LineSpec, RectSpec};

use pyo3::prelude::*;

#[pymodule]
fn _geometry(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<FrameParams>()?;
    m.add_class::<PalletParams>()?;
    m.add_class::<RectSpec>()?;
    m.add_class::<FloatRectSpec>()?;
    m.add_class::<LineSpec>()?;
    m.add_class::<FramePlan>()?;
    m.add_class::<PalletPlan>()?;
    m.add_function(wrap_pyfunction!(build_wooden_frame, m)?)?;
    m.add_function(wrap_pyfunction!(build_wooden_pallet, m)?)?;
    Ok(())
}

#[pyfunction]
#[pyo3(signature = (params = None))]
fn build_wooden_frame(params: Option<FrameParams>) -> FramePlan {
    let params = params.unwrap_or_else(FrameParams::defaults);
    FramePlan::build(&params)
}

#[pyfunction]
#[pyo3(signature = (params = None))]
fn build_wooden_pallet(params: Option<PalletParams>) -> PalletPlan {
    let params = params.unwrap_or_else(PalletParams::defaults);
    PalletPlan::build(&params)
}
