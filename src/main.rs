//home/emporas/repos/inventory-3d/src/main.rs

use anyhow::{bail, Context, Result};
use clap::Parser;

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use tempfile::Builder;

const REPO_ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// Render images using headless GIMP 3.
#[derive(Parser, Debug)]
#[command(
    name = "inventory-3d",
    version,
    about = "Render inventory-3d images using headless GIMP 3"
)]
struct Args {
    /// Renderer directory under renderers/
    renderer: String,

    /// Destination image path
    output: PathBuf,

    /// GIMP executable and optional arguments
    #[arg(
        long,
        env = "GIMP_CMD",
        default_value = "gimp-console",
        value_name = "COMMAND"
    )]
    gimp_cmd: String,
}

/// Information needed to load a renderer.
struct Renderer {
    python_dir: PathBuf,
    module_name: String,
}

/// Locate and validate a renderer.
fn resolve_renderer(name: &str) -> Result<Renderer> {
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.contains('/')
        || name.contains('\\')
    {
        bail!("Invalid renderer name: {name}");
    }

    let renderer_dir = Path::new(REPO_ROOT)
        .join("renderers")
        .join(name);

    let python_dir = renderer_dir.join("python");

    let module_name = name.replace('-', "_");

    let module_file = python_dir.join(
        format!("{module_name}.py")
    );

    if !renderer_dir.is_dir() {
        bail!(
            "Renderer directory not found: {}",
            renderer_dir.display()
        );
    }

    if !python_dir.is_dir() {
        bail!(
            "Renderer Python directory not found: {}",
            python_dir.display()
        );
    }

    if !module_file.is_file() {
        bail!(
            "Renderer module not found: {}",
            module_file.display()
        );
    }

    Ok(Renderer {
        python_dir: python_dir.canonicalize()?,
        module_name,
    })
}

/// Resolve the output to an absolute path.
///
/// The parent directory is created automatically.
fn prepare_output_path(path: &Path) -> Result<PathBuf> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };

    let filename = absolute
        .file_name()
        .context("Output path has no filename")?
        .to_os_string();

    let parent = absolute
        .parent()
        .context("Output path has no parent directory")?;

    fs::create_dir_all(parent)
        .context("Cannot create output directory")?;

    let parent = parent
        .canonicalize()
        .context("Cannot resolve output directory")?;

    Ok(parent.join(filename))
}

/// Serialize a Rust string as a Python string literal.
///
/// JSON string syntax is compatible with Python string literals
/// for the characters used in filesystem paths.
fn python_string(value: &str) -> Result<String> {
    Ok(serde_json::to_string(value)?)
}

/// Build the Python code sent to GIMP's batch interpreter.
fn build_batch_code(
    python_dir: &Path,
    module_name: &str,
    output_path: &Path,
) -> Result<String> {
    let python_dir = python_dir
        .to_str()
        .context("Python directory is not valid UTF-8")?;

    let output_path = output_path
        .to_str()
        .context("Output path is not valid UTF-8")?;

    let python_dir = python_string(python_dir)?;
    let module_name = python_string(module_name)?;
    let output_path = python_string(output_path)?;

    let code = format!(
        r#"
import importlib
import sys

import gi

gi.require_version("Gimp", "3.0")
from gi.repository import Gimp, Gio

python_dir = {python_dir}
module_name = {module_name}
output_path = {output_path}

sys.path.insert(0, python_dir)

module = importlib.import_module(module_name)

if not hasattr(module, "create_image"):
    raise RuntimeError(
        f"Renderer {{module_name!r}} must define create_image()"
    )

image = None

try:
    image = module.create_image()

    if image is None:
        raise RuntimeError(
            "create_image() returned None"
        )

    if not isinstance(image, Gimp.Image):
        raise TypeError(
            f"Expected Gimp.Image, got {{type(image).__name__}}"
        )

    output_file = Gio.File.new_for_path(output_path)

    ok = Gimp.file_save(
        Gimp.RunMode.NONINTERACTIVE,
        image,
        output_file,
        None,
    )

    if not ok:
        raise RuntimeError(
            f"GIMP failed to export {{output_path}}"
        )

    print(
        f"Rendered {{module_name}} -> {{output_path}}"
    )

finally:
    if image is not None:
        try:
            image.delete()
        except Exception:
            pass
"#
    );

    Ok(code)
}

/// Launch GIMP and send the Python batch script through stdin.
fn run_gimp(
    gimp_cmd: &str,
    batch_code: &str,
) -> Result<()> {
    let argv = shlex::split(gimp_cmd)
        .context("Invalid GIMP command syntax")?;

    let (program, arguments) = argv
        .split_first()
        .context("GIMP command cannot be empty")?;

    println!("GIMP: {}", gimp_cmd);

    let mut child = Command::new(program)
        .args(arguments)
        .arg("--new-instance")
        .arg("--no-interface")
        .arg("--no-splash")
        .arg("--console-messages")
        .arg("--batch-interpreter=python-fu-eval")
        .arg("--batch=-")
        .arg("--quit")
        .stdin(Stdio::piped())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
        .with_context(|| {
            format!("Failed to launch GIMP: {program}")
        })?;

    // Send the Python script to GIMP.
    {
        let mut stdin = child
            .stdin
            .take()
            .context("Could not open GIMP stdin")?;

        stdin
            .write_all(batch_code.as_bytes())
            .context("Failed to send Python script to GIMP")?;
    }

    // Closing stdin signals that the input is complete.
    let status = child
        .wait()
        .context("Failed to wait for GIMP")?;

    if !status.success() {
        bail!("GIMP exited with status: {status}");
    }

    Ok(())
}

/// Execute the rendering workflow.
fn render(args: Args) -> Result<()> {
    let renderer = resolve_renderer(&args.renderer)?;

    let output = prepare_output_path(&args.output)?;

    let extension = output
        .extension()
        .and_then(|ext| ext.to_str())
        .filter(|ext| !ext.is_empty())
        .context("Output must have an image extension")?;

    let parent = output
        .parent()
        .context("Output has no parent directory")?;

    println!("Renderer: {}", args.renderer);
    println!("Output:   {}", output.display());

    // Create a temporary directory alongside the final output.
    // This ensures that the final rename happens on the same filesystem.
    let temporary_dir = Builder::new()
        .prefix(".inventory-3d-")
        .tempdir_in(parent)
        .context("Failed to create temporary directory")?;

    // Keep the extension so GIMP chooses the correct exporter.
    let temporary_output = temporary_dir
        .path()
        .join(format!("render.{extension}"));

    // Generate the Python batch script.
    let batch_code = build_batch_code(
        &renderer.python_dir,
        &renderer.module_name,
        &temporary_output,
    )?;

    // Run GIMP.
    run_gimp(&args.gimp_cmd, &batch_code)?;

    // Verify that GIMP actually created the image.
    if !temporary_output.is_file() {
        bail!(
            "GIMP exited successfully but did not create an output image"
        );
    }

    let size = fs::metadata(&temporary_output)?.len();

    if size == 0 {
        bail!("GIMP produced an empty image");
    }

    // Move the generated image into its final destination.
    // On Linux, rename replaces an existing destination atomically.
    fs::rename(&temporary_output, &output)
        .context("Failed to move temporary image to destination")?;

    println!(
        "Successfully rendered: {} ({} bytes)",
        output.display(),
        size
    );

    // temporary_dir is automatically removed here.

    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();

    render(args)
}
