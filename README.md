# Inventory 3D

A modular image-generation project using **Rust, Python, PyO3, Maturin, and GIMP 3**.

The project generates technical illustrations of inventory objects using independent renderers. Rust handles geometry and layout calculations, Python translates the resulting geometry into GIMP drawing operations, and a Rust command-line application orchestrates the rendering process.

Each renderer is an independent module with its own Rust geometry engine and Python drawing adapter.

## 1. Architecture

The project separates rendering into three responsibilities:

| Component | Responsibility |
|---|---|
| Rust CLI | Selects a renderer, prepares the output path, launches GIMP, and handles the exported image. |
| Rust geometry | Calculates dimensions, positions, rectangles, lines, and other geometric primitives. |
| Python adapter | Converts the Rust geometry plan into GIMP images and layers. |
| GIMP 3 | Executes the Python renderer and exports the resulting image. |

### Rendering workflow

```text
                    User
                     |
                     v
             Rust CLI (main.rs)
                     |
                     v
             Resolve renderer
                     |
                     v
       renderers/<renderer>/python/
                     |
                     v
              Launch GIMP 3
                     |
                     v
             Python batch script
                     |
                     v
             create_image()
                     |
                     v
          Python GIMP drawing adapter
                     |
                     v
             _geometry extension
                     |
                     v
            Rust geometry engine
                     |
                     v
              Geometry plan
                     |
                     v
             GIMP image/layer
                     |
                     v
              Export temporary
                  image
                     |
                     v
           Verify successful export
                     |
                     v
             Move to destination
```

Rust owns geometry and layout calculations.

Python acts as a thin integration layer between Rust and GIMP.

GIMP is responsible for rasterization and image export.

The CLI manages the entire rendering process, including temporary output files and replacement of existing images.

## 2. Project structure

```text
inventory-3d/
│
├── Cargo.toml
├── Cargo.lock
├── README.md
│
├── src/
│   └── main.rs
│
├── renderers/
│   │
│   ├── README.md
│   │
│   ├── palette/
│   │   ├── FILES.txt
│   │   ├── README.md
│   │   │
│   │   ├── python/
│   │   │   ├── palette.py
│   │   │   └── _geometry.abi3.so
│   │   │
│   │   └── rust/
│   │       ├── Cargo.toml
│   │       ├── Cargo.lock
│   │       ├── pyproject.toml
│   │       └── src/
│   │           ├── lib.rs
│   │           ├── params.rs
│   │           ├── primitives.rs
│   │           ├── geometry.rs
│   │           └── palette.rs
│   │
│   └── wooden-frame/
│       ├── README.md
│       ├── wooden_frame.scm
│       │
│       ├── python/
│       │   ├── wooden_frame.py
│       │   └── _geometry.abi3.so
│       │
│       └── rust/
│           ├── Cargo.toml
│           ├── Cargo.lock
│           ├── pyproject.toml
│           └── src/
│               ├── lib.rs
│               ├── params.rs
│               ├── primitives.rs
│               ├── geometry.rs
│               └── frame.rs
│
├── scripts/
│
├── output/
│   ├── palette.png
│   └── wooden-frame.png
│
└── target/
```

The structure above illustrates the intended organization. Generated files, local build environments, and optional documentation can be omitted from version control as appropriate.

Each renderer has its own Rust crate and Python adapter.

This allows renderers to evolve independently without introducing dependencies between their geometry implementations.

## 3. Requirements

The project requires:

- Linux.
- GIMP 3 with the `python-fu-eval` batch interpreter.
- Rust and Cargo.
- Python 3.9 or newer for building the Python extensions.
- Maturin `>=1.8,<2`.
- A C build toolchain.
- PyO3.
- Nalgebra.

The Rust extensions use the Python stable ABI through PyO3's `abi3-py39` feature.

This allows the extensions to work with compatible Python versions without requiring a separate build for every Python minor version.

The extension must still match the operating system and CPU architecture used by GIMP.

## 4. Building the project

There are two separate build operations:

1. Build the Rust command-line application.
2. Build the Rust geometry extension for each renderer.

### 4.1 Build the CLI

From the repository root:

```bash
cargo build --release
```

The executable will be available at:

```text
target/release/inventory-3d
```

You can also run the application directly through Cargo:

```bash
cargo run -- <renderer> <output>
```

### 4.2 Build a renderer's Rust extension

Every renderer contains an independent Rust crate.

For example, to build the palette geometry engine:

```bash
cd renderers/palette/rust
```

Create an isolated Python environment:

```bash
python3 -m venv .venv
source .venv/bin/activate
```

Install Maturin:

```bash
python -m pip install --upgrade pip
python -m pip install "maturin>=1.8,<2"
```

Build the extension:

```bash
maturin build --release --strip
```

Maturin compiles the Rust code and produces a Python wheel containing the native extension.

The wheel is generated under:

```text
target/wheels/
```

The same procedure applies to other renderers.

For example:

```bash
cd renderers/wooden-frame/rust
```

Activate the corresponding build environment, install Maturin if necessary, and run:

```bash
maturin build --release --strip
```

Each renderer must be built independently because each one has its own geometry implementation.

### 4.3 Install the compiled extension

The GIMP Python environment needs access to the compiled `_geometry` module.

The simplest approach is to extract the shared library from the generated wheel and copy it into the corresponding renderer's Python directory.

Run the following script from the renderer's Rust directory:

```bash
python - <<'PY'
from pathlib import Path
from zipfile import ZipFile

wheel_dir = Path("target/wheels")

wheels = sorted(
    wheel_dir.glob("*.whl"),
    key=lambda p: p.stat().st_mtime,
)

if not wheels:
    raise SystemExit(
        "No wheel found. Run maturin build first."
    )

wheel = wheels[-1]

with ZipFile(wheel) as archive:
    matches = [
        name
        for name in archive.namelist()
        if Path(name).name.startswith("_geometry")
        and name.endswith(".so")
    ]

    if len(matches) != 1:
        raise SystemExit(
            f"Expected one _geometry shared library, found: {matches}"
        )

    filename = Path(matches[0]).name
    contents = archive.read(matches[0])

destination = Path("../python")
destination.mkdir(parents=True, exist_ok=True)

(destination / filename).write_bytes(contents)

print(f"Installed {filename} into {destination}")
PY
```

The resulting directory should contain:

```text
renderers/palette/python/
├── palette.py
└── _geometry.abi3.so
```

For the wooden frame:

```text
renderers/wooden-frame/python/
├── wooden_frame.py
└── _geometry.abi3.so
```

Repeat this process for every renderer.

**Important:** Each renderer has its own `_geometry` module. Do not copy one renderer's extension into another renderer's Python directory.

### 4.4 Test the geometry extension

Before launching GIMP, verify that the extension can be imported and that it produces a geometry plan.

For the palette:

```bash
PYTHONPATH=../python python - <<'PY'
import _geometry

plan = _geometry.build_palette()

print(
    "Canvas:",
    plan.canvas.width,
    "x",
    plan.canvas.height,
)

print(
    "Palette:",
    plan.palette.width,
    "x",
    plan.palette.height,
)

print(
    "Vertical planks:",
    len(plan.vertical_planks),
)

print(
    "Cross-planks:",
    len(plan.cross_planks),
)
PY
```

For the wooden frame, use the corresponding geometry function:

```python
import _geometry

plan = _geometry.build_wooden_frame()

print("Canvas:", plan.canvas.width, "x", plan.canvas.height)
print("Frame:", plan.frame.width, "x", plan.frame.height)
print("Inner:", plan.inner.width, "x", plan.inner.height)
```

These tests verify the Rust extension independently of GIMP.

The final integration test must still run through GIMP because that is where the Python adapter executes.

## 5. Running the renderers

The project provides a single CLI entry point for all renderers.

The command format is:

```bash
inventory-3d <renderer> <output>
```

When running through Cargo:

```bash
cargo run -- <renderer> <output>
```

### 5.1 Palette

Render the wooden palette:

```bash
cargo run -- palette ./output/palette.png
```

The renderer resolves to:

```text
renderers/palette/python/palette.py
```

Its Rust geometry engine is:

```text
renderers/palette/rust/
```

The renderer generates a 1080 × 1080 image containing a wooden pallet.

Current geometry:

| Property | Value |
|---|---:|
| Canvas | 1080 × 1080 px |
| Pallet width | 270 px |
| Pallet height | 405 px |
| Original vertical planks | 5 |
| Perpendicular cross-planks | 3 |
| Cross-plank thickness | 47 px |
| Wood fill | RGB(196, 145, 85) |
| Outline | RGB(96, 62, 30) |
| Background | RGB(255, 255, 255) |

### 5.2 Wooden frame

Render the wooden frame:

```bash
cargo run -- wooden-frame ./output/wooden-frame.png
```

The renderer resolves to:

```text
renderers/wooden-frame/python/wooden_frame.py
```

Its Rust geometry engine is:

```text
renderers/wooden-frame/rust/
```

The frame uses the following default dimensions:

| Property | Value |
|---|---:|
| Canvas | 1080 × 1080 px |
| Frame width | 360 px |
| Frame height | 960 px |
| Border width | 24 px |
| Inner width | 312 px |
| Inner height | 912 px |
| Diagonal strip width | 11 px |
| Diagonal pitch | 31 px |
| Wood fill | RGB(196, 145, 85) |
| Outline | RGB(96, 62, 30) |
| Background | RGB(255, 255, 255) |

The inner opening contains two diagonal line families, producing a crossed wooden-strip pattern.

### 5.3 Select the GIMP executable

By default, the CLI uses:

```text
gimp-console
```

The executable can be overridden through the `GIMP_CMD` environment variable.

For Flatpak installations:

```bash
GIMP_CMD='flatpak run org.gimp.GIMP' \
cargo run -- palette ./output/palette.png
```

Or:

```bash
GIMP_CMD='flatpak run org.gimp.GIMP' \
cargo run -- wooden-frame ./output/wooden-frame.png
```

The command supports an executable followed by optional arguments.

For example:

```bash
GIMP_CMD='flatpak run org.gimp.GIMP' \
cargo run -- palette ./output/palette.png
```

The CLI starts GIMP with the following options:

```text
--new-instance
--no-interface
--no-splash
--console-messages
--batch-interpreter=python-fu-eval
--batch=-
--quit
```

The Python batch script is sent directly through standard input.

No interactive GIMP window is required.

## 6. Python renderer interface

Every renderer must expose the same public interface:

```python
def create_image() -> Gimp.Image:
    ...
```

This function is the contract between the renderer and the CLI.

The function must:

1. Import its corresponding `_geometry` extension.
2. Generate a geometry plan using Rust.
3. Create a GIMP image.
4. Create and insert the required image layers.
5. Translate Rust rectangles and lines into GIMP drawing operations.
6. Return the resulting `Gimp.Image`.

For example, the palette renderer uses:

```python
def create_image() -> Gimp.Image:
    plan = _geometry.build_palette()

    image = Gimp.Image.new(
        plan.canvas.width,
        plan.canvas.height,
        Gimp.ImageBaseType.RGB,
    )

    # Create layer and draw the geometry.

    return image
```

The renderer must not:

- Launch GIMP itself.
- Call `Gimp.main()`.
- Register a menu procedure.
- Start a separate GIMP plug-in lifecycle.
- Open an interactive display.
- Export the final image.

These responsibilities belong to the CLI and its GIMP batch script.

The CLI calls `create_image()`, receives the resulting image, and handles exporting.

## 7. Adding a new renderer

The architecture is designed to accommodate additional renderers without modifying the CLI.

To add a renderer, create a new directory under `renderers/`.

For example, a future renderer named `wooden-box` would use:

```text
renderers/
└── wooden-box/
    ├── README.md
    │
    ├── python/
    │   ├── wooden_box.py
    │   └── _geometry.abi3.so
    │
    └── rust/
        ├── Cargo.toml
        ├── pyproject.toml
        └── src/
            ├── lib.rs
            ├── params.rs
            ├── primitives.rs
            ├── geometry.rs
            └── wooden_box.rs
```

### Step 1: Create the Rust geometry crate

Implement the geometry calculations and expose them through PyO3.

The extension module must be named:

```python
_geometry
```

Its public functions should provide the geometry plans required by the Python adapter.

### Step 2: Create the Python adapter

Create:

```text
renderers/wooden-box/python/wooden_box.py
```

Implement:

```python
def create_image() -> Gimp.Image:
    ...
```

The module should import `_geometry` and translate its geometry specifications into GIMP drawing operations.

### Step 3: Compile the extension

Build the Rust crate using Maturin:

```bash
cd renderers/wooden-box/rust

maturin build --release --strip
```

Install the generated shared library into:

```text
renderers/wooden-box/python/
```

### Step 4: Run the renderer

From the repository root:

```bash
cargo run -- wooden-box ./output/wooden-box.png
```

The CLI automatically resolves the renderer directory, Python module, and geometry extension.

No changes to `src/main.rs` should be necessary for a new renderer that follows the established directory and interface conventions.

## 8. Output handling

The CLI handles output files safely.

The rendering process follows these steps:

1. Resolve the requested output path.
2. Create the destination directory if necessary.
3. Create a temporary directory alongside the destination.
4. Generate the image using GIMP.
5. Export the image to the temporary directory.
6. Verify that the exported file exists.
7. Verify that the exported file is not empty.
8. Move the temporary image to the final destination.

The temporary directory is created on the same filesystem as the destination.

This allows the final rename to replace an existing output atomically on Linux.

If rendering fails, the existing destination image is not replaced.

The output extension determines the exporter used by GIMP.

For example:

```bash
cargo run -- palette ./output/palette.png
```

```bash
cargo run -- palette ./output/palette.jpg
```

The parent output directory is created automatically.

## 9. Development guidelines

The project follows a few architectural conventions.

### Rust owns geometry

All dimensions, coordinates, geometric calculations, and layout decisions should live in Rust.

Use the renderer's `params.rs` for configurable dimensions and defaults.

Use `primitives.rs` for reusable geometric specifications.

Use `geometry.rs` for geometric calculations.

Use the renderer-specific planning module (`palette.rs`, `frame.rs`, etc.) to assemble the final rendering plan.

### Python owns GIMP operations

Python should remain a relatively thin adapter.

Its responsibility is to:

- Create GIMP images and layers.
- Convert Rust specifications into GIMP operations.
- Apply colors and drawing settings.
- Execute drawing operations in the correct order.
- Return the completed image.

Avoid duplicating geometry calculations in Python.

### Keep renderers independent

Each renderer should have its own:

- Rust crate.
- Geometry parameters.
- Geometry planning implementation.
- PyO3 extension.
- Python adapter.
- Renderer documentation.

Shared geometry functionality can be extracted into reusable libraries when necessary, but renderers should not depend on one another.

### Keep the CLI generic

The root CLI should not contain renderer-specific drawing logic or geometry.

It should only manage:

- Renderer discovery.
- Input validation.
- GIMP startup.
- Python batch execution.
- Image export.
- Output verification.
- Final file placement.

Adding a renderer should normally require creating its directory and implementing the established interfaces, not modifying the CLI.

## 10. Troubleshooting

### GIMP executable not found

If the default executable is unavailable, specify the GIMP command:

```bash
GIMP_CMD='flatpak run org.gimp.GIMP' \
cargo run -- palette ./output/palette.png
```

### Renderer module not found

Verify that the expected Python module exists.

For the palette:

```text
renderers/palette/python/palette.py
```

For the wooden frame:

```text
renderers/wooden-frame/python/wooden_frame.py
```

The module filename is derived automatically from the renderer name by replacing hyphens with underscores.

### `_geometry` cannot be imported

Verify that the native extension exists beside the Python renderer:

```text
renderers/<renderer>/python/_geometry.abi3.so
```

Rebuild the corresponding Rust crate if necessary.

Make sure the extension matches the platform and architecture used by GIMP.

### `create_image()` is missing

Every renderer must expose:

```python
def create_image() -> Gimp.Image:
    ...
```

The function must return an actual GIMP image.

Do not import an old interactive plug-in entry point as the renderer module.

### GIMP exits successfully but no image is generated

Check the GIMP console output.

Verify that:

- The Python module imports successfully.
- The geometry extension imports successfully.
- `create_image()` returns a valid image.
- The requested image format is supported by GIMP.
- The renderer completes its drawing operations.

### GIMP displays container warnings

Some GIMP 3 installations may print nonfatal internal container warnings during shutdown.

A warning does not necessarily mean rendering failed.

The important checks are whether the batch command completed successfully and whether the exported image exists and is nonempty.

## 11. Current renderers

| Renderer | Geometry engine | Python adapter | Status |
|---|---|---|---|
| `palette` | Rust / PyO3 | `palette.py` | Implemented |
| `wooden-frame` | Rust / PyO3 | `wooden_frame.py` | Renderer architecture defined |

The project is intended to grow through additional independent renderers.

Each renderer should have its own README documenting its geometry, dimensions, design decisions, and implementation details.

---

**Inventory 3D**  
Rust geometry. Python integration. GIMP rendering.
