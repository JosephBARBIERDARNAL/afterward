"""Fast authoring checks; full migration parity is available through art.verify."""

import hashlib
import importlib
import json
from pathlib import Path

import numpy as np
import pytest

from art.assets import animation, export_backdrop, export_merchant
from art.pixels import Space, as_pixels, shift
from art.verify import FIXTURES, verify_exports
from tinyworld import Canvas, Frame, Style

REFERENCE = json.loads((FIXTURES / "frames.json").read_text())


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
    "family,actor,reference",
    [
        ("robot", "cutter", "normal/cutter/idle"),
        ("monster", "catto", "normal/catto/idle"),
        ("quarry", "a_knapper", "cobalt/a_knapper/idle"),
        ("foreman", None, "idle"),
        ("hero", None, "idle"),
        ("merchant", None, "oracle"),
        ("marsh", "crimson_duelist", "crimson_duelist/idle"),
    ],
)
def test_public_animation_matches_original_first_frame(family, actor, reference):
    if family == "quarry":
        from art.quarry.palette import use_vein

        use_vein("cobalt")
    frame = animation(family, actor).render_frame(0)
    digest = hashlib.sha256(frame.rgba.tobytes())
    digest.update(frame.emissive.tobytes())
    assert digest.hexdigest() == REFERENCE[family][reference][0]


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


def test_export_paths_and_backdrop_match_committed_pngs(tmp_path):
    export_merchant(output=tmp_path)
    export_backdrop(output=tmp_path)
    assert len(verify_exports(tmp_path, complete=False)) == 10
    with pytest.raises(AssertionError, match="Missing generated PNGs"):
        verify_exports(tmp_path)
    broken = tmp_path / "background/quarry/layer-1.png"
    with broken.open("wb") as handle:
        handle.write(b"not a PNG")
    with pytest.raises(OSError):
        verify_exports(tmp_path, complete=False)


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
