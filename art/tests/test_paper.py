from pathlib import Path

import numpy as np
import yaml
from PIL import Image

from art.assets import export_crossings, export_paper_environment
from art.pixels import PREVIEWS

ASSETS = Path(__file__).resolve().parents[2] / "src/assets"


def test_paper_exports_are_reproducible_and_keep_shared_cells(tmp_path):
    export_paper_environment(output=tmp_path)
    export_crossings(output=tmp_path)
    colorway = yaml.safe_load((ASSETS / "surfaces/colorways.yaml").read_text())[
        "colorways"
    ]["paper"]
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
            if source.endswith("facade.png"):
                continue  # It repeats, at any size.
            # The gate and the gangway are no props: only their colours change.
            assert generated.size == original.size, replacement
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
            if generated.width > 256 and "fan" in replacement:
                assert not np.array_equal(rgba[:, :256], rgba[:, 256:512]), (
                    "the rosette turns"
                )
            continue
        assert np.array_equal(rgba[..., 0], rgba[..., 1]), replacement
        assert np.array_equal(rgba[..., 1], rgba[..., 2]), replacement
        assert np.array_equal(rgba[..., 3], np.asarray(original)[..., 3]), replacement
    for index in range(1, 10):
        path = Path(f"background/paper/layer-{index}.png")
        generated = np.asarray(Image.open(tmp_path / path))
        assert np.array_equal(generated, np.asarray(Image.open(ASSETS / path)))
        # The pennants' and the moon's are grids of frames.
        if index not in (3, 4):
            assert generated.shape[:2] == (941, 1672)
    relief, growth = colorway["surface_relief"], colorway["surface_growth"]
    for path in (
        *(relief[f"{side}_texture"] for side in ("top", "side", "bottom")),
        *(growth[sheet]["texture"] for sheet in ("standing", "hanging")),
    ):
        generated = np.asarray(Image.open(tmp_path / path))
        assert np.array_equal(generated, np.asarray(Image.open(ASSETS / path)))
        assert np.any(generated[..., 3] == 0), "the card beneath stays in sight"
    scrap = np.asarray(Image.open(tmp_path / "effects/paper/scrap.png"))
    assert np.array_equal(
        scrap, np.asarray(Image.open(ASSETS / "effects/paper/scrap.png"))
    )


def test_paper_keeps_its_values_apart(tmp_path):
    """Card light, backdrop mid grey, black and near-white left to the bodies."""

    def greys(path):
        image = np.asarray(Image.open(path).convert("L"), float)
        return np.percentile(image, (5, 50, 95))

    export_paper_environment(output=tmp_path)
    card = greys(ASSETS / "surfaces/textures/paper/wall.png")
    box = greys(PREVIEWS / "backdrop-paper.png")
    assert box[0] > 80 and box[2] < 190
    assert card[1] > 195 and card[1] - box[1] > 45
