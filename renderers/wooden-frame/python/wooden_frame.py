#!/usr/bin/python3
#/home/emporas/repos/inventory-3d/renderers/python/wooden-frame.py
"""
Inventory 3D - Wooden Frame Renderer

GIMP 3 drawing adapter.

Geometry is provided by the Rust/PyO3 extension:
    _geometry.build_wooden_frame()

Public interface:
    create_image() -> Gimp.Image

This module is imported by the Rust headless runner
inside GIMP's Python environment.
"""

import sys

import gi

gi.require_version("Gimp", "3.0")
gi.require_version("Gegl", "0.4")

from gi.repository import Gimp, Gegl, Babl

import _geometry


# ---------------------------------------------------------------------
# Colors
# ---------------------------------------------------------------------

def _color(rgb):
    """Convert an RGB tuple (0-255) into a Gegl.Color."""

    r, g, b = rgb

    color = Gegl.Color.new("white")

    srgb = Babl.space("sRGB")

    color.set_rgba_with_space(
        r / 255.0,
        g / 255.0,
        b / 255.0,
        1.0,
        srgb,
    )

    return color


def _set_foreground(rgb):
    """Set the GIMP foreground color."""

    Gimp.context_set_foreground(_color(rgb))


# ---------------------------------------------------------------------
# Drawing primitives
# ---------------------------------------------------------------------

def _fill_rect(image, layer, rect):
    """Fill a rectangle using its specified color."""

    _set_foreground(tuple(rect.color))

    if not image.select_rectangle(
        Gimp.ChannelOps.REPLACE,
        rect.x,
        rect.y,
        rect.width,
        rect.height,
    ):
        raise RuntimeError("Failed to select rectangle")

    if not layer.edit_fill(Gimp.FillType.FOREGROUND):
        raise RuntimeError("Failed to fill rectangle")


def _stroke_line(layer, line):
    """Draw a line using its specified color and width."""

    _set_foreground(tuple(line.color))

    Gimp.context_set_brush_size(line.width)

    strokes = [
        float(line.x1),
        float(line.y1),
        float(line.x2),
        float(line.y2),
    ]

    if not Gimp.paintbrush_default(layer, strokes):
        raise RuntimeError("Failed to paint line")


# ---------------------------------------------------------------------
# Geometry drawing
# ---------------------------------------------------------------------

def _select_inner(image, plan):
    """Select the inner frame opening."""

    if not image.select_rectangle(
        Gimp.ChannelOps.REPLACE,
        plan.inner.x,
        plan.inner.y,
        plan.inner.width,
        plan.inner.height,
    ):
        raise RuntimeError("Failed to select inner opening")


def _draw_plan(image, layer, plan):
    """
    Draw the complete wooden frame from the Rust FramePlan.

    Drawing order:
        1. Base rectangles.
        2. Positive diagonal strips.
        3. Negative diagonal strips.
        4. Frame outlines.
    """

    # -------------------------------------------------------------
    # Base rectangles: wood frame and white inner opening.
    # -------------------------------------------------------------

    for rect in plan.base_rectangles:
        _fill_rect(image, layer, rect)

    # -------------------------------------------------------------
    # Positive diagonal pattern (+45 degrees).
    # Clip the strips to the inner opening.
    # -------------------------------------------------------------

    _select_inner(image, plan)

    for line in plan.positive_diagonals:
        _stroke_line(layer, line)

    Gimp.Selection.none(image)

    # -------------------------------------------------------------
    # Negative diagonal pattern (-45 degrees).
    # Clip the strips to the inner opening.
    # -------------------------------------------------------------

    _select_inner(image, plan)

    for line in plan.negative_diagonals:
        _stroke_line(layer, line)

    Gimp.Selection.none(image)

    # -------------------------------------------------------------
    # Outer frame and inner opening outlines.
    # -------------------------------------------------------------

    for line in plan.outlines:
        _stroke_line(layer, line)


# ---------------------------------------------------------------------
# Image creation
# ---------------------------------------------------------------------

def create_image() -> Gimp.Image:
    """
    Create and return a wooden-frame GIMP image.

    This function is called by the Rust headless runner.

    It does not:
        - Register a GIMP plug-in.
        - Create a GIMP menu entry.
        - Open a display.
        - Export the image.

    Image exporting is handled by the Rust runner.
    """

    plan = _geometry.build_wooden_frame()

    # -------------------------------------------------------------
    # Geometry diagnostics.
    # -------------------------------------------------------------

    print("=== inventory-3d: wooden frame ===")
    print("Python:", sys.version)
    print("Rust geometry:", _geometry)

    print(
        "Canvas:",
        plan.canvas.width,
        "x",
        plan.canvas.height,
    )

    print(
        "Frame:",
        plan.frame.width,
        "x",
        plan.frame.height,
    )

    print(
        "Inner:",
        plan.inner.width,
        "x",
        plan.inner.height,
    )

    print("Strip width:", plan.strip_width)
    print("Diagonal pitch:", plan.diagonal_pitch)

    print(
        "Generated:",
        len(plan.positive_diagonals),
        "+45 lines,",
        len(plan.negative_diagonals),
        "-45 lines,",
        len(plan.outlines),
        "outline lines",
    )

    # -------------------------------------------------------------
    # Create the GIMP image.
    # -------------------------------------------------------------

    image = Gimp.Image.new(
        plan.canvas.width,
        plan.canvas.height,
        Gimp.ImageBaseType.RGB,
    )

    try:
        # ---------------------------------------------------------
        # Create the drawing layer.
        # ---------------------------------------------------------

        layer = Gimp.Layer.new(
            image,
            "Wooden Frame",
            plan.canvas.width,
            plan.canvas.height,
            Gimp.ImageType.RGBA_IMAGE,
            100.0,
            Gimp.LayerMode.NORMAL,
        )

        if layer is None:
            raise RuntimeError("Failed to create image layer")

        image.insert_layer(layer, None, 0)

        # ---------------------------------------------------------
        # Draw the image.
        #
        # Push and restore GIMP context to avoid leaving modified
        # foreground colors, brushes or other settings behind.
        # ---------------------------------------------------------

        Gimp.context_push()

        try:
            Gimp.context_set_defaults()
            Gimp.context_set_default_colors()

            # Initialize the layer with a white background.
            if not layer.edit_fill(Gimp.FillType.WHITE):
                raise RuntimeError(
                    "Failed to initialize white layer"
                )

            _draw_plan(image, layer, plan)

        finally:
            try:
                Gimp.Selection.none(image)
            finally:
                Gimp.context_pop()

        print("Wooden frame image created successfully.")

        # Return the image to the Rust runner.
        return image

    except Exception as exc:
        print(
            f"inventory-3d wooden-frame error: {exc}",
            file=sys.stderr,
        )

        # Do not leave a partially constructed image behind.
        try:
            image.delete()
        except Exception:
            pass

        raise
