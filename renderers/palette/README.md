# Inventory 3D — Palette renderer

This renderer ports the geometry from the original `palette.scm` Script-Fu
implementation to a Rust/PyO3 geometry engine and a thin GIMP 3 Python adapter.

## Layout

```text
palette/
├── README.md
├── python/
│   └── palette.py
└── rust/
    ├── Cargo.toml
    ├── pyproject.toml
    └── src/
        ├── lib.rs
        ├── geometry.rs
        ├── params.rs
        ├── primitives.rs
        └── palette.rs
```

## Preserved geometry

- Canvas: 1080 × 1080 px
- Palette: 270 × 405 px, centered on the canvas
- Five vertical planks: 47, 30, 47, 30, 47 px wide
- Four gaps: 17, 17, 17, 18 px
- Three horizontal cross-planks: 47 px thick
- Cross-plank offsets from the palette top: 0, 179, 358 px
- Outline brush width: 6 px
- Wood fill: RGB (196, 145, 85)
- Outline: RGB (96, 62, 30)
- Background: white

The cross-planks are rendered after the vertical planks, matching the original
Script-Fu layering order.

## Build the Rust extension

Run these commands from `palette/rust`:

```bash
python -m pip install --upgrade maturin
maturin build --release
```

To install the extension into the active Python environment instead:

```bash
maturin develop --release
```

The extension module is named `_geometry`, matching the wooden-frame renderer.
**Do not load both renderer extensions with the same module name into one
Python interpreter at the same time.** Use the appropriate isolated Python
environment or module search path for each renderer.

## GIMP integration

The GIMP 3 Python environment must be able to import both:

- `palette.py` (or its containing directory)
- the compiled `_geometry` extension

The public entry point is:

```python
from palette import create_image
image = create_image()
```

`create_image()` returns a `Gimp.Image`. It does not display or export it;
those operations belong to the calling runner, consistent with the
wooden-frame adapter.

## Geometry checks

The Rust builder validates the fixed plank-width and gap totals against the
configured palette width, checks that the palette fits on the canvas, and
checks that each cross-plank stays inside the palette bounds.
