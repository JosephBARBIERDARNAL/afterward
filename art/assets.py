"""Python entry points for the game's authored sprites and previews."""

from __future__ import annotations

import importlib
from pathlib import Path

import numpy as np

from tinyworld import Animation, Frame

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "src/assets"
FAMILIES = {
    "robot": "robots",
    "monster": "monsters",
    "quarry": "quarry",
    "dunes": "dunes",
    "foreman": "foreman",
    "marsh": "marsh",
    "hero": "hero",
    "merchant": "merchant",
}


def export_robots(names=None, *, output=ASSETS):
    from .robots import export as recipe

    recipe.export(
        list(recipe.ROBOTS) if names is None else names, Path(output) / "enemies"
    )
    if names is None or "welder" in names:
        from .robots import surge

        surge.export(Path(output) / "effects/robots")


def export_training(*, output=ASSETS):
    """The training targets: the Sparring Post and the Hanged Hull."""
    from .robots import training

    training.export(Path(output) / "enemies")


def export_monsters(names=None, *, output=ASSETS):
    from .monsters import export as recipe

    recipe.export(recipe.MONSTERS if names is None else names, Path(output) / "enemies")


def export_quarry(names=None, *, output=ASSETS):
    from .quarry import export as recipe

    for vein in recipe.palette.VEINS:
        recipe.export(
            list(recipe.TYPES) if names is None else names,
            vein,
            Path(output) / "enemies",
        )
        recipe.shot_sheets(vein, Path(output) / "effects/quarry")
        recipe.shrapnel_sheets(vein, Path(output) / "effects/quarry")
    recipe.rockfall_sheets(Path(output) / "effects/quarry")
    recipe.fuse_sheet(Path(output) / "effects/quarry")


def export_dunes(names=None, *, output=ASSETS):
    from .dunes import export as recipe

    recipe.export(
        list(recipe.TYPES) if names is None else names, Path(output) / "enemies"
    )


def export_paper(names=None, *, output=ASSETS):
    """Chapter 6's paper bodies, their black-paper variants and their ink."""
    from .paper import export as recipe
    from .paper import fold, ink

    names = list(recipe.TYPES) if names is None else names
    recipe.export(names, Path(output))
    fold.export(names, Path(output))
    ink.export(Path(output))


def export_dunes_boss(*, output=ASSETS):
    """The Glass Dunes' boss, the Glass Serpent: slow, about ten minutes."""
    from .dunes import export as recipe

    recipe.export_boss(Path(output) / "enemies")


def export_belfry(*, output=ASSETS):
    """The Dead City's boss, from `art/monsters/boss_belfry.py`."""
    from .monsters import boss_belfry as recipe

    recipe.export(Path(output) / "enemies" / recipe.TYPE_ID)


def export_foreman(*, output=ASSETS):
    from .foreman import d_export
    from .foreman.palette import BOSS_CELL, use_cell

    use_cell(BOSS_CELL)
    d_export.export(Path(output) / "enemies/foreman")


def export_hero(*, output=ASSETS):
    from .hero import blade, q_export
    from .hero.space import space

    space.resize(128, 128)
    q_export.export(Path(output) / "player")
    blade.export(Path(output) / "effects")


def export_dust_kinds(*, output=ASSETS):
    """Fast, Heavy and Eating dust at work: thrown, landing and combined."""
    from .effects import dust_kinds

    dust_kinds.export(Path(output) / "effects/dust")


def export_merchant(*, output=ASSETS):
    from .merchant import export as recipe

    recipe.oracle.space.resize(recipe.CELL, recipe.CELL)
    recipe.export(Path(output) / "devices/merchant/oracle.png")


def export_smoke_bloom(*, output=ASSETS):
    """The item a cleared room's bonus is taken from."""
    from .pickups import smoke_bloom

    smoke_bloom.export(Path(output) / "pickups")


def export_crossings(*, output=ASSETS):
    """The gate out of a room, the gangway past it, the buildings' facade, and
    the rift out of the Hub."""
    from .crossings import gangway, rift

    gangway.export(Path(output) / "props")
    rift.export(Path(output) / "devices")


def export_lamps(*, output=ASSETS):
    """The props that light the room round them."""
    from .lamps import lamps

    lamps.export(Path(output) / "props")


def export_marsh(*, output=ASSETS, update_catalogs=False):
    """Export sprites; opt in to updating the generated Rust/YAML catalogs."""
    from .marsh import chapter_three_export

    return chapter_three_export.export(Path(output), update_catalogs=update_catalogs)


def export_drowned_bell(*, output=ASSETS):
    """The Lantern Marsh's boss, from `art/marsh/drowned_bell.py`."""
    from .marsh import bell_export

    bell_export.export(Path(output) / "enemies" / bell_export.TYPE_ID)


def export_backdrop(*, output=ASSETS):
    """Chapter 4's skyline: the terraced pit, its towers and its crane."""
    from .quarry import backdrop

    backdrop.export(Path(output) / "background/quarry")


def export_quarry_platforms(*, output=ASSETS):
    """Chapter 4's platforms, and the growth and fittings on them."""
    from .quarry import tiles

    tiles.export(Path(output))


def export_dunes_platforms(*, output=ASSETS):
    """Chapter 5's platforms, and the growth and fittings on them."""
    from .dunes import tiles

    tiles.export(Path(output))


def export_dunes_backdrop(*, output=ASSETS):
    """Chapter 5's skyline: buried palaces under a colossus of their king."""
    from .dunes import backdrop

    backdrop.export(Path(output) / "background/dunes")


def export_ruins(*, output=ASSETS):
    """Chapter 1's platforms, the growth on them, and its skyline."""
    from .ruins import backdrop, tiles

    tiles.export(Path(output))
    backdrop.export(Path(output) / "background/ruins")


def export_haunted(*, output=ASSETS):
    """Chapter 2's platforms, the growth and fittings on them, and its skyline."""
    from .haunted import backdrop, tiles

    tiles.export(Path(output))
    backdrop.export(Path(output) / "background/haunted")


def export_lantern_marsh(*, output=ASSETS):
    """Chapter 3's platforms, the growth and fittings on them, and its skyline."""
    from .lantern_marsh import backdrop, tiles

    tiles.export(Path(output))
    backdrop.export(Path(output) / "background/lantern_marsh")


def export_paper_environment(*, output=ASSETS):
    from .paper import environment

    environment.export(Path(output))


def export_chapter_seven(*, output=ASSETS):
    """Export the Chapter 7 bodies, the cues of hearing, the gust and the flare."""
    from . import chapter_seven

    chapter_seven.export(Path(output))


def export_power_station(*, output=ASSETS):
    """Chapter 7's platforms, what stands on them, and the hall behind."""
    from .chapter_seven import hall, station

    station.export(Path(output))
    hall.export(Path(output) / "background/power_station")


def export_bloom(*, output=ASSETS):
    """Chapter 8's ash and living scenery."""
    from . import bloom

    bloom.export(Path(output))


def export_bloom_enemies(*, output=ASSETS):
    """Export Chapter 8’s rooted enemies and the effects their attacks use."""
    from .bloom import enemies

    enemies.export(Path(output))


def export_mirror_enemies(*, output=ASSETS):
    """Chapter 9's glass enemies, their stronger forms and their effects."""
    from .mirror import enemies

    enemies.export(Path(output))


def export_mirror_look(*, output=ASSETS):
    """Chapter 9's platforms, the growth and fittings on them, and its skyline."""
    from .mirror import backdrop, tiles

    tiles.export(Path(output))
    backdrop.export(Path(output) / "background/mirror")


def export_sovereign(*, output=ASSETS):
    """Chapter 9's boss, the Silvered Sovereign, and its clips."""
    from .mirror import sovereign

    sovereign.export(Path(output))


def export_all(*, output=ASSETS):
    """Regenerate authored PNGs, preserving existing gameplay and catalog data."""
    for export in (
        export_robots,
        export_training,
        export_monsters,
        export_belfry,
        export_foreman,
        export_marsh,
        export_drowned_bell,
        export_quarry,
        export_dunes,
        export_dunes_boss,
        export_paper,
        export_chapter_seven,
        export_power_station,
        export_hero,
        export_dust_kinds,
        export_merchant,
        export_smoke_bloom,
        export_crossings,
        export_lamps,
        export_backdrop,
        export_quarry_platforms,
        export_dunes_platforms,
        export_dunes_backdrop,
        export_paper_environment,
        export_ruins,
        export_haunted,
        export_lantern_marsh,
        export_bloom,
        export_bloom_enemies,
        export_mirror_enemies,
        export_mirror_look,
        export_sovereign,
    ):
        export(output=output)


def _animation(draw, *, size, count, fps, loop):
    def render(canvas, index):
        frame = draw(index)
        if isinstance(frame, Frame):
            return frame
        rgba, emissive = frame
        return Frame(rgba, emissive)

    return Animation(
        render,
        size=size,
        frames=count,
        fps=fps,
        loop=loop,
        poses=lambda t: round(t * (count if loop else max(1, count - 1))),
    )


def animation(family, actor=None, clip="idle"):
    """Return a tinyworld animation for a current game actor, without writing files.

    Family names include robot, monster, quarry, dunes, foreman, marsh, hero,
    merchant, chapter_seven, bloom and mirror.
    Actor names are recipe module stems, e.g. cutter, catto, a_knapper, b_scarab,
    or the approved Marsh IDs such as crimson_duelist.
    """
    if family == "mirror":
        from .mirror import enemies

        if actor is None:
            raise ValueError("A Mirror actor name is required")
        return enemies.animation(actor, clip)
    if family == "bloom":
        from .bloom import enemies

        if actor is None:
            raise ValueError("A Bloom actor name is required")
        return enemies.animation(actor, clip)
    if family == "chapter_seven":
        from . import chapter_seven

        if actor is None:
            raise ValueError("A Chapter 7 actor name is required")
        count, fps = (
            (chapter_seven.IDLE_FRAMES[actor], 10)
            if clip == "idle"
            else chapter_seven.CLIPS[clip]
        )

        def draw(index):
            pixels = np.asarray(chapter_seven.frame(actor, clip, index))
            return pixels, np.zeros(pixels.shape[:2], dtype=bool)

        return _animation(
            draw,
            size=chapter_seven.CELL,
            count=count,
            fps=fps,
            loop=clip in {"idle", "walk"},
        )
    if family not in FAMILIES:
        raise ValueError(f"Unknown family: {family!r}")
    package = "art." + FAMILIES[family]
    if family in ("robot", "monster", "quarry", "dunes"):
        if actor is None:
            raise ValueError("An actor recipe name is required")
        recipe = importlib.import_module(package + "." + actor)
        palette = importlib.import_module(package + ".palette")
        count, fps, loop = recipe.CLIPS[clip]

        def draw(index):
            palette.use_cell(recipe.CELL)
            return recipe.draw(recipe.pose_at(clip, index)).render()

        return _animation(
            draw, size=(recipe.CELL, recipe.CELL), count=count, fps=fps, loop=loop
        )
    if family == "foreman":
        from .foreman import d_export, d_moves, d_rig
        from .foreman.palette import BOSS_CELL, use_cell

        count, fps, loop = d_export.SHEETS_SPEC[clip]

        def draw(index):
            use_cell(BOSS_CELL)
            return d_rig.draw(*d_moves.clip_frame(clip, index)).render()

        return _animation(draw, size=(BOSS_CELL,) * 2, count=count, fps=fps, loop=loop)
    if family == "hero":
        from .hero import q_export
        from .hero.space import space

        space.resize(128, 128)
        spec = q_export.SPECS[clip]
        frames = q_export.render_frames(q_export.frames_of(spec))
        return _animation(
            lambda i: frames[i][:2],
            size=(128, 128),
            count=spec.frames,
            fps=spec.fps,
            loop=spec.loop,
        )
    if family == "merchant":
        from .merchant import k_ceiling_oracle as oracle
        from .merchant import palette

        def draw(index):
            palette.use_cell(palette.CELL)
            return oracle.frame(index / oracle.FRAMES).render()

        return _animation(
            draw,
            size=(palette.CELL,) * 2,
            count=oracle.FRAMES,
            fps=oracle.FPS,
            loop=True,
        )
    from .marsh import chapter_three_export as marsh

    if actor not in marsh.ACTORS:
        raise ValueError(f"Unknown Marsh actor: {actor!r}")
    clips = {
        "idle": (40, 20),
        "walk": (16, 24),
        "attack": (84 if actor == "chain_reaper" else 66, 30),
        "jump": (12, 30),
        "fall": (8, 30),
        "land": (12, 30),
        "hurt": (6, 24),
        "dead": (24, 30),
    }
    count, fps = clips[clip]
    marsh.palette.use_cell(marsh.CELL)
    frames = [
        np.asarray(image.convert("RGBA"))
        for image in marsh.frames_for(actor, clip, count)
    ]
    return _animation(
        lambda i: (frames[i], np.zeros(frames[i].shape[:2], dtype=bool)),
        size=(marsh.CELL,) * 2,
        count=count,
        fps=fps,
        loop=clip in ("idle", "walk", "fall"),
    )


def preview(family, actor=None, clip="idle", *, output=None, scale=2):
    """Save a GIF preview with tinyworld and return its path."""
    asset = animation(family, actor, clip)
    if output is None:
        name = "_".join(part for part in (family, actor, clip) if part)
        output = ROOT / "target/art-previews" / f"{name}.gif"
    output = Path(output)
    output.parent.mkdir(parents=True, exist_ok=True)
    return asset.save_gif(output, scale=scale)
