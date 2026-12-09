"""Check migrated frames and exported PNGs against pre-migration references."""

from __future__ import annotations

import hashlib
import importlib
import json
from pathlib import Path

import numpy as np
from PIL import Image

from tinyworld import Frame

from .assets import FAMILIES

FIXTURES = Path(__file__).parent / "tests/fixtures"


def snapshot(family):
    package = FAMILIES[family]
    records = {}

    def record(name, frames):
        hashes = []
        for frame in frames:
            if isinstance(frame, Frame):
                rgba, emissive = frame.rgba, frame.emissive
            elif isinstance(frame, tuple):
                rgba, emissive = frame[:2]
            else:
                rgba = np.asarray(frame.convert("RGBA"))
                emissive = np.zeros(rgba.shape[:2], dtype=bool)
            digest = hashlib.sha256(rgba.tobytes())
            digest.update(emissive.tobytes())
            hashes.append(digest.hexdigest())
        records[name] = hashes
        print(f"{family}/{name}: {len(hashes)} frames", flush=True)

    if family in ("robot", "monster", "quarry"):
        exporter = importlib.import_module(f"art.{package}.export")
        names = {
            "robot": ("cutter", "riveter", "hauler", "welder"),
            "monster": ("abomination", "mage", "catto", "mad_ghost"),
            "quarry": ("a_knapper", "b_anvil", "c_geode", "d_splinter", "e_lode"),
        }[family]
        variants = ("cobalt", "ember") if family == "quarry" else ("normal",)
        for variant in variants:
            if family == "quarry":
                exporter.palette.use_vein(variant)
            for name in names:
                actor = importlib.import_module(f"art.{package}.{name}")
                exporter.palette.use_cell(actor.CELL)
                for clip, (n, _fps, _loop) in actor.CLIPS.items():
                    record(
                        f"{variant}/{name}/{clip}",
                        (actor.draw(actor.pose_at(clip, i)).render() for i in range(n)),
                    )
    elif family == "foreman":
        palette = importlib.import_module(f"art.{package}.palette")

        palette.use_cell(palette.BOSS_CELL)
        d_moves = importlib.import_module(f"art.{package}.d_moves")
        d_rig = importlib.import_module(f"art.{package}.d_rig")

        for clip, n in d_moves.LENGTHS.items():
            n = int(n) if clip in ("idle", "walk", "fall") else int(n) + 1
            record(
                clip,
                (d_rig.draw(*d_moves.clip_frame(clip, i)).render() for i in range(n)),
            )
    elif family == "marsh":
        exporter = importlib.import_module(f"art.{package}.chapter_three_export")

        exporter.palette.use_cell(exporter.CELL)
        for actor in exporter.ACTORS:
            clips = {
                "idle": 40,
                "walk": 16,
                "attack": 84 if actor == "chain_reaper" else 66,
                "jump": 12,
                "fall": 8,
                "land": 12,
                "hurt": 6,
                "dead": 24,
            }
            if actor == "crimson_duelist":
                clips.update(guard=5, counter=22, guard_miss=10)
            for clip, n in clips.items():
                record(f"{actor}/{clip}", exporter.frames_for(actor, clip, n))
    elif family == "hero":
        exporter = importlib.import_module(f"art.{package}.q_export")

        for name, spec in exporter.SPECS.items():
            record(name, exporter.render_frames(exporter.frames_of(spec)))
        for name, spec in [
            (name, exporter.SPECS[name]) for name in exporter.BARE
        ] + list(exporter.BARE_ONLY.items()):
            record(
                f"bare/{name}",
                exporter.render_frames(exporter.frames_of(spec, bare=True)),
            )
    else:
        palette = importlib.import_module(f"art.{package}.palette")
        oracle = importlib.import_module(f"art.{package}.k_ceiling_oracle")

        palette.use_cell(palette.CELL)
        record(
            "oracle",
            (oracle.frame(i / oracle.FRAMES).render() for i in range(oracle.FRAMES)),
        )
    return records


def verify_frames(families=None):
    """Check all requested original frames and emissive masks, without exporting."""
    expected = json.loads((FIXTURES / "frames.json").read_text())
    totals = {}
    for family in FAMILIES if families is None else families:
        if family not in FAMILIES:
            raise ValueError(f"Unknown family: {family!r}")
        actual = snapshot(family)
        if actual.keys() != expected[family].keys():
            raise AssertionError(f"{family}: clip set changed")
        for clip, hashes in actual.items():
            if hashes != expected[family][clip]:
                raise AssertionError(
                    f"{family}/{clip}: RGBA or emissive pixels changed"
                )
        totals[family] = sum(map(len, actual.values()))
    return totals


def verify_exports(output, *, complete=True):
    """Compare exported PNGs; use complete=False for a selected subset."""
    expected = json.loads((FIXTURES / "assets.json").read_text())
    checked = []
    for path in sorted(Path(output).rglob("*.png")):
        relative = path.relative_to(output).as_posix()
        if relative not in expected:
            raise AssertionError(f"Unexpected generated PNG: {relative}")
        with Image.open(path) as image:
            rgba = np.asarray(image.convert("RGBA"))
        if (
            list(rgba.shape) != expected[relative]["size"]
            or hashlib.sha256(rgba.tobytes()).hexdigest()
            != expected[relative]["sha256"]
        ):
            raise AssertionError(f"Generated asset changed: {relative}")
        checked.append(relative)
    if not checked:
        raise AssertionError("No generated PNGs to compare")
    if complete and set(checked) != expected.keys():
        missing = sorted(expected.keys() - set(checked))
        raise AssertionError(f"Missing generated PNGs: {missing}")
    return checked
