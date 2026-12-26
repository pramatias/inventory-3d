#!/usr/bin/python3
"""
Inventory 3D - Palette Renderer

GIMP 3 drawing adapter. All palette geometry is provided by the Rust/PyO3
extension named ``_geometry``.

Public interface:
    create_image() -> Gimp.Image

This module creates and returns a GIMP image. Exporting and displaying the
image remain the responsibility of the calling runner.
"""

import sys

import gi

gi.require_version("Gimp", "3.0")
gi.require_version("Gegl", "0.4")

from gi.repository import Gimp, Gegl, Babl

import _geometry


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


def _fill_rect(image, layer, rect):
    """Fill a rectangle using the color stored in its Rust spec."""
    _set_foreground(tuple(rect.color))

    if not image.select_rectangle(
        Gimp.ChannelOps.REPLACE,
        rect.x,
        rect.y,
        rect.width,
        rect.height,
    ):
        raise RuntimeError("Failed to select rectangle")

    try:
        if not layer.edit_fill(Gimp.FillType.FOREGROUND):
            raise RuntimeError("Failed to fill rectangle")
    finally:
        Gimp.Selection.none(image)


def _stroke_line(layer, line):
    """Draw a line using the color and width stored in its Rust spec."""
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


def _draw_plan(image, layer, plan):
    """Render the PalettePlan in the same order as the original Script-Fu."""

    # 1. White palette base.
    for rect in plan.base_rectangles:
        _fill_rect(image, layer, rect)

    # 2. Five vertical planks.
    for rect in plan.vertical_planks:
        _fill_rect(image, layer, rect)

    # 3. Three horizontal cross-planks, drawn over the vertical planks.
    for rect in plan.cross_planks:
        _fill_rect(image, layer, rect)

    # 4-6. Plank edges and outer boundary.
    for line in plan.vertical_outlines:
        _stroke_line(layer, line)

    for line in plan.cross_outlines:
        _stroke_line(layer, line)

    for line in plan.outer_outline:
        _stroke_line(layer, line)


def create_image() -> Gimp.Image:
    """Create and return the wooden palette GIMP image."""
    plan = _geometry.build_palette()

    print("=== inventory-3d: palette ===")
    print("Python:", sys.version)
    print("Rust geometry:", _geometry)
    print("Canvas:", plan.canvas.width, "x", plan.canvas.height)
    print("Palette:", plan.palette.width, "x", plan.palette.height)
    print("Vertical planks:", len(plan.vertical_planks))
    print("Cross-planks:", len(plan.cross_planks))
    print("Vertical outlines:", len(plan.vertical_outlines))
    print("Cross outlines:", len(plan.cross_outlines))
    print("Outer outlines:", len(plan.outer_outline))

    image = Gimp.Image.new(
        plan.canvas.width,
        plan.canvas.height,
        Gimp.ImageBaseType.RGB,
    )

    try:
        layer = Gimp.Layer.new(
            image,
            "Wooden Palette",
            plan.canvas.width,
            plan.canvas.height,
            Gimp.ImageType.RGBA_IMAGE,
            100.0,
            Gimp.LayerMode.NORMAL,
        )

        if layer is None:
            raise RuntimeError("Failed to create image layer")

        image.insert_layer(layer, None, 0)

        Gimp.context_push()
        try:
            Gimp.context_set_defaults()
            Gimp.context_set_default_colors()

            if not layer.edit_fill(Gimp.FillType.WHITE):
                raise RuntimeError("Failed to initialize white layer")

            _draw_plan(image, layer, plan)
        finally:
            try:
                Gimp.Selection.none(image)
            finally:
                Gimp.context_pop()

        print("Wooden palette image created successfully.")
        return image

    except Exception as exc:
        print(f"inventory-3d palette error: {exc}", file=sys.stderr)
        try:
            image.delete()
        except Exception:
            pass
        raise
