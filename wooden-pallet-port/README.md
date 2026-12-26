# Wooden pallet renderer: Script-Fu to Rust/Python

This bundle adds a Rust/PyO3 geometry plan and a GIMP 3 Python drawing adapter
for the wooden pallet currently described by `palette.scm`.

## Files

- `rust/src/primitives.rs` — retains `RectSpec` and `LineSpec`, and adds
  `FloatRectSpec` so half-pixel placement is representable.
- `rust/src/params.rs` — retains the existing `FrameParams` and adds
  configurable `PalletParams` defaults.
- `rust/src/pallet.rs` — new `PalletPlan` geometry builder, using `nalgebra`.
- `rust/src/lib.rs` — registers the pallet module/classes/function alongside
  the existing wooden-frame API.
- `python/wooden_pallet.py` — GIMP 3 renderer that consumes `PalletPlan`.

## Integration

1. Merge the `primitives.rs`, `params.rs`, and `lib.rs` changes into the Rust
   crate that currently builds `_geometry`. The versions in this bundle retain
   the wooden-frame API shown in the supplied source.
2. Add `pallet.rs` beside `frame.rs`, `geometry.rs`, and `params.rs`.
3. Put `wooden_pallet.py` beside the existing wooden-frame Python renderer,
   and ensure that directory and the compiled `_geometry` extension are on the
   Python import path used by GIMP.
4. Rebuild/install the existing PyO3 extension as usual. No new Cargo
   dependencies are required: this uses the existing `nalgebra` and `pyo3`.
5. Have the current headless runner import `wooden_pallet` and call
   `create_image()`. It returns a `Gimp.Image`, just like the wooden-frame
   renderer.

## Defaults preserved from `palette.scm`

- Canvas: 1080 x 1080 px.
- Rotated pallet: 270 x 405 px, centered at (405, 337.5).
- Vertical planks: 47, 30, 47, 30, 47 px.
- White gaps: 17, 17, 17, 18 px.
- Cross-planks: starts at y = 0, 179, 358 px; each 47 px thick.
- Outline brush width: 6 px.
- Wood and outline colors: (196, 145, 85) and (96, 62, 30).

The 337.5 px vertical origin deliberately preserves Script-Fu's exact
centering. The Rust frame geometry uses integer rectangle coordinates, so the
new pallet-specific `FloatRectSpec` avoids changing the existing frame API.

## Python-side customization

```python
import _geometry
import wooden_pallet

params = _geometry.PalletParams()
params.vertical_plank_widths = [47, 30, 47, 30, 47]
params.vertical_gaps = [17, 17, 17, 18]
params.cross_plank_starts = [0, 179, 358]
image = wooden_pallet.create_image(params)
```

The Rust builder validates that the plank widths plus gaps equal the pallet
width, and that all three cross-planks fit without overlapping.
