from pathlib import Path

import numpy as np
import yaml
from PIL import Image

from art.assets import export_crossings, export_paper_environment

ASSETS = Path(__file__).resolve().parents[2] / "src/assets"


def test_paper_exports_are_reproducible_monochrome_and_keep_shared_cells(tmp_path):
    export_paper_environment(output=tmp_path)
    export_crossings(output=tmp_path)
    colorway = yaml.safe_load((ASSETS / "surfaces/colorways.yaml").read_text())[
        "colorways"
    ]["paper"]
    assert np.array_equal(
        np.asarray(Image.open(tmp_path / "surfaces/textures/paper/stock.png")),
        np.asarray(Image.open(ASSETS.parents[1] / "art/paper/sources/stock.png")),
    ), "physical folds leave the approved grain unchanged"
    for source, replacement in colorway["texture_overrides"].items():
        original = Image.open(ASSETS / source).convert("RGBA")
        generated = Image.open(tmp_path / replacement).convert("RGBA")
        committed = Image.open(ASSETS / replacement).convert("RGBA")
        assert np.array_equal(np.asarray(generated), np.asarray(committed)), replacement
        rgba = np.asarray(generated)
        if source.startswith("surfaces/"):
            assert min(generated.size) > min(original.size), (
                "paper grain uses a larger sheet"
            )
            assert colorway["surface_pixels_per_h"] > 0
            continue
        if source.startswith("props/crossings/"):
            # The gate and the gangway are no props: only their colours change.
            assert generated.size == original.size, replacement
            assert np.array_equal(rgba[..., 0], rgba[..., 2]), replacement
            assert np.array_equal(rgba[..., 3], np.asarray(original)[..., 3])
            continue
        prop_id = next(
            name
            for name, prop in yaml.safe_load((ASSETS / "props/props.yaml").read_text())[
                "props"
            ].items()
            if prop["sprite"] == source
        )
        scale = colorway.get("prop_sheet_scale", {}).get(prop_id, 1)
        assert generated.size == tuple(size * scale for size in original.size), (
            replacement
        )
        if scale > 1:
            assert np.any(rgba[..., 3] == 0), "paper rosettes have no square backing"
            assert not np.array_equal(rgba[:, :256], rgba[:, 256:512]), (
                "the rosette turns"
            )
            continue
        assert np.array_equal(rgba[..., 0], rgba[..., 1]), replacement
        assert np.array_equal(rgba[..., 1], rgba[..., 2]), replacement
        assert np.array_equal(rgba[..., 3], np.asarray(original)[..., 3]), replacement
    for index in range(1, 7):
        path = Path(f"background/paper/layer-{index}.png")
        generated = np.asarray(Image.open(tmp_path / path))
        assert np.array_equal(generated, np.asarray(Image.open(ASSETS / path)))
        # Source reliefs retain their original pixels; the chapter's backdrop
        # grade makes them monochrome in-game without grading the hero.
        assert generated.shape[:2] == (941, 1672)
    for name in ("edge", "fold", "crease"):
        path = Path(f"surfaces/textures/paper/{name}.png")
        generated = np.asarray(Image.open(tmp_path / path))
        assert np.array_equal(generated, np.asarray(Image.open(ASSETS / path)))
        assert np.any(generated[..., 3] == 0), "relief preserves the grain beneath"
    scrap = np.asarray(Image.open(tmp_path / "effects/paper/scrap.png"))
    assert np.array_equal(
        scrap, np.asarray(Image.open(ASSETS / "effects/paper/scrap.png"))
    )
