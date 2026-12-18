"""Fast authoring checks."""

import importlib
from pathlib import Path

import numpy as np
import pytest
from PIL import Image

from art.assets import animation, export_backdrop, export_merchant
from art.pixels import Space, as_pixels, shift
from tinyworld import Canvas, Frame, Style

ASSETS = Path(__file__).resolve().parents[2] / "src/assets"


def test_every_recipe_can_be_imported_without_module_aliases():
    root = Path(__file__).parents[1]
    for folder in (
        "hero",
        "robots",
        "monsters",
        "quarry",
        "foreman",
        "marsh",
        "merchant",
    ):
        for path in (root / folder).glob("*.py"):
            importlib.import_module(f"art.{folder}.{path.stem}")


@pytest.mark.parametrize(
    "family,actor",
    [
        ("robot", "cutter"),
        ("monster", "catto"),
        ("quarry", "a_knapper"),
        ("foreman", None),
        ("hero", None),
        ("merchant", None),
        ("marsh", "crimson_duelist"),
    ],
)
def test_public_animation_draws_a_first_frame(family, actor):
    frame = animation(family, actor).render_frame(0)
    assert frame.rgba[..., 3].any()


def test_family_geometry_and_custom_rendering_stay_independent():
    from art.assets import animation
    from art.monsters import mage

    robot = animation("robot", "cutter")
    a = robot.render_frame(0).rgba
    animation("quarry", "e_lode").render_frame(0)
    np.testing.assert_array_equal(robot.render_frame(0).rgba, a)
    mage.space.resize(mage.CELL, mage.CELL)
    assert isinstance(mage.draw(mage.pose_at("idle", 0)), Canvas)
    assert isinstance(mage.draw(mage.pose_at("idle", 0)).render(), Frame)


def test_exports_match_the_committed_pngs(tmp_path):
    export_merchant(output=tmp_path)
    export_backdrop(output=tmp_path)
    written = sorted(tmp_path.rglob("*.png"))
    assert written
    for path in written:
        committed = ASSETS / path.relative_to(tmp_path)
        with Image.open(path) as generated, Image.open(committed) as original:
            np.testing.assert_array_equal(
                np.asarray(generated.convert("RGBA")),
                np.asarray(original.convert("RGBA")),
                err_msg=str(committed),
            )


def test_pixel_array_helpers():
    source = np.arange(6).reshape(2, 3)
    assert shift(source, 1, 0, -1).tolist() == [[-1, 0, 1], [-1, 3, 4]]
    assert (shift(source, 3, 0, -1) == -1).all()
    a, b = Space(2, 3), Space(5, 6)
    assert a.geometry.xx.shape == (3, 2)
    assert b.geometry.xx.shape == (6, 5)
    canvas = Canvas(a.size, Style(rim_strength=0))
    rgba, emissive = as_pixels(canvas.render())
    assert rgba.shape == (3, 2, 4)
    assert not emissive.any()


@pytest.mark.parametrize(
    "family,actor", [("unknown", None), ("robot", None), ("marsh", "missing")]
)
def test_unknown_animation_is_reported(family, actor):
    with pytest.raises(ValueError):
        animation(family, actor)


def test_preview_uses_tinyworld_gif_export(tmp_path):
    from PIL import Image

    from art.assets import preview

    path = preview("robot", "cutter", "jump", output=tmp_path / "previews/jump.gif")
    assert path == tmp_path / "previews/jump.gif"
    with Image.open(path) as image:
        assert image.format == "GIF"
        assert image.size == (320, 320)
