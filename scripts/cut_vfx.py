#!/usr/bin/env python3
"""Cuts the effects the bonuses show themselves with out of the VFX packs.

The packs are kept as they ship under `src/assets/packs/`:

- `aw_vfx/` is the AW VFX Mega Pack (artistworld, free for commercial use),
  the base: one row of frames per sheet, 15 fps.
- `pvfx_foundry/` is PVFX Foundry (CC0), for what AW lacks: its `strict`
  tier, whose grid sheets lay the frames eight to a row.
- `dark_vfx/` is Dark VFX 03-12 (bought, licensed for commercial use): the
  dark attacks of Chapter 2's monsters and their boss, one strip of
  frames per effect.

Each clip below is laid out as one row of frames in `effects/vfx/<name>.png`,
cut down to the frames the game plays; `assets/effect_sheets.rs` lists them
with their frame size and pace. Run it with `just vfx` after a clip is added
or recut. Needs ImageMagick.
"""

import subprocess
import sys
from pathlib import Path

ASSETS = Path(__file__).resolve().parent.parent / "src/assets"
PACKS = ASSETS / "packs"
OUT = ASSETS / "effects/vfx"

AW = "aw_vfx"
PVFX = "pvfx_foundry"
DARK = "dark_vfx"


def aw(effect):
    """The Small sheet of an AW effect, by its category and name."""
    category, name = effect.split("/")
    return f"{category}/{name}/Small/{name}_Small_sheet.png"


def pvfx(effect):
    """The strict grid sheet of a PVFX effect, by its family and name."""
    return f"effects/{effect}/strict/grid/sprite-sheet.png"


# Name: (pack, sheet, frame width, frame height, columns of the sheet, the
# frames kept as a range of indexes).
CLIPS = {
    # The bonus item gathering itself as it is taken: a rune ring.
    # The bonus item giving way as it is taken: a flare.
    "charge_flare": (AW, aw("02_Impacts/Hit_Critical"), 56, 56, 7, range(7)),
    # A mid-air dash, Double Jump, Parry Wave: the air pushed off.
    "air_burst": (PVFX, pvfx("impacts/shockwave-ring"), 120, 52, 8, range(10)),
    # Chapter 2's enemies summoned (`moments.enemy_entrance.summoning`): a
    # shadow pool spreading, its tendrils rising, clenching and sinking back.
    "shadow_tendrils": (PVFX, pvfx("shadow/shadow-tendrils"), 64, 56, 8, range(20)),
    # The four powers (`combat/statuses.rs`). What a body wears while it
    # carries a status, looping: bubbles, the frost glittering on it (a burning
    # one wears the fire tornado below).
    "poisoned": (AW, aw("08_Status/Poison_Bubbles"), 32, 48, 18, range(18)),
    "frozen": (AW, aw("08_Status/Ice_FrozenSparkle"), 24, 32, 8, range(8)),
    # The ice closing on a body the moment it freezes.
    "freeze_snap": (AW, aw("08_Status/Ice_FreezeSnap"), 32, 32, 5, range(5)),
    # Shock: the arc stretched from one body to the next, and the bolt
    # called down on one.
    "lightning_arc": (AW, aw("04_Spells/Lightning_Arc"), 90, 36, 18, range(18)),
    "lightning_strike": (AW, aw("04_Spells/Lightning_Strike"), 40, 96, 15, range(15)),
    "electric_burst": (
        AW,
        aw("01_Explosions/Explosion_Electric"),
        64,
        64,
        18,
        range(18),
    ),
    # The Foreman's charge (`enemies/enemy_types.yaml`). The three above are
    # the Shock power's and read warm, which is the one thing the Foreman
    # must not: everything it gives off is cut from PVFX's lightning and
    # sci-fi families instead, which are cold and sharper at this size.
    # The turn: the chamber drawing it all in, then letting go of it at once
    # as a ring thrown out and breaking up.
    "lightning_cast": (PVFX, pvfx("lightning/lightning-cast"), 64, 64, 8, range(15)),
    "emp_pulse": (PVFX, pvfx("scifi/emp-pulse"), 120, 120, 8, range(14)),
    # What it wears from the turn on: one small arc struck somewhere on the
    # body, now and then.
    "arc_discharge": (PVFX, pvfx("lightning/arc-discharge"), 100, 66, 8, range(14)),
    # Its volley: the bolt in flight, the flash it leaves, and what it comes
    # apart into where it lands.
    "ball_lightning": (PVFX, pvfx("lightning/ball-lightning"), 96, 48, 8, range(20)),
    "static_burst": (PVFX, pvfx("lightning/static-burst"), 112, 112, 8, range(13)),
    "plasma_impact": (PVFX, pvfx("scifi/plasma-impact"), 88, 64, 8, range(18)),
    # Its heavy ram: the crack it opens runs along the floor as these.
    "thunderclap": (PVFX, pvfx("lightning/thunderclap"), 128, 112, 8, range(11)),
    # Its discharge: the floor it empties the chamber into, left live.
    "storm_field": (PVFX, pvfx("lightning/storm-field"), 124, 129, 8, range(24)),
    # The chapter 1 robots' charge (`enemies/enemy_types.yaml`), blue with
    # yellow-hot cores (`YELLOW_CORE`): the Riveter's charged rivet in
    # flight and where it bursts, the Hauler's ball of charge, and the
    # Cutter's lunge and the arcs off its saw.
    "robot_bolt": (
        PVFX,
        pvfx("projectiles/lightning-bolt-flight"),
        72,
        32,
        8,
        range(10),
    ),
    "robot_bolt_hit": (
        PVFX,
        pvfx("projectiles/lightning-bolt-impact"),
        64,
        64,
        8,
        range(10),
    ),
    "robot_plasma": (PVFX, pvfx("scifi/plasma-bolt-flight"), 72, 28, 8, range(8)),
    "robot_dash": (PVFX, pvfx("lightning/lightning-dash"), 126, 60, 8, range(11)),
    "robot_arc": (PVFX, pvfx("lightning/arc-discharge"), 100, 66, 8, range(14)),
    # Fire (`combat/statuses.rs`, `combat/powers.rs`): what a burning body
    # wears, a spinning column of flame; a burning enemy killed blowing
    # apart (Combustion); flames bursting out of the floor round a body
    # (Flashover); and the jets of fire Slow Fuse lays along the floor,
    # blowing right.
    "fire_tornado": (PVFX, pvfx("fire/fire-tornado"), 48, 80, 8, range(16)),
    "mech_explosion": (PVFX, pvfx("scifi/mech-explosion"), 120, 128, 8, range(19)),
    "lava_burst": (PVFX, pvfx("fire/lava-burst"), 64, 72, 8, range(23)),
    # The horned brute's hammer wave: lava erupting along the floor it runs
    # over, from the eruption on (the lava burst without its glowing crack).
    "lava_wave": (PVFX, pvfx("fire/lava-burst"), 64, 72, 8, range(3, 23)),
    "flamethrower": (PVFX, pvfx("fire/flamethrower"), 128, 48, 8, range(16)),
    # An enemy's plain shot (`combat/projectiles.rs`), flying right, its head
    # on the frame's 58th column.
    "fireball": (PVFX, pvfx("projectiles/fireball-flight"), 72, 32, 8, range(6)),
    # Time slowing down (`slow_time.rs`): a dial snapping open, stopping
    # and shattering.
    "time_stop": (PVFX, pvfx("arcane/time-stop"), 144, 144, 8, range(28)),
    # Poison: a cloud bursting, and the splash of it passing on.
    "toxic_burst": (AW, aw("01_Explosions/Explosion_Toxic"), 72, 52, 23, range(23)),
    "poison_splash": (AW, aw("04_Spells/Poison_Splash"), 62, 42, 18, range(18)),
    # Frost: a frozen body breaking apart, and the spikes a nova raises.
    "ice_shatter": (AW, aw("02_Impacts/Ice_Impact"), 56, 56, 7, range(7)),
    "ice_wave": (AW, aw("04_Spells/Ice_SpikeWave"), 120, 52, 11, range(11)),
    # The techniques: a body left stunned.
    "stunned": (AW, aw("08_Status/Stun_Stars"), 64, 32, 18, range(18)),
    # A poison cloud hanging where it was left.
    "toxic_cloud": (AW, aw("07_Smoke_Dust/Smoke_Rising"), 24, 48, 18, range(18)),
    # Dust kicked up by the player: landing, jumping off the floor, and the
    # dash's first push.
    "dust_land": (AW, aw("07_Smoke_Dust/Dust_Land"), 48, 20, 18, range(18)),
    "dust_jump": (AW, aw("07_Smoke_Dust/Dust_Jump"), 44, 24, 17, range(17)),
    "dust_dash": (AW, aw("07_Smoke_Dust/Dust_Dash"), 52, 20, 18, range(18)),
    # The horned brute, the boss of room 10: the floor jolting under each of
    # its steps, its hammer swung over and smashed down, and in its second
    # phase the crack it splits the floor with, running ahead of it.
    "ground_slam": (PVFX, pvfx("impacts/ground-slam"), 128, 64, 8, range(17)),
    "hammer_smash": (PVFX, pvfx("melee/hammer-smash"), 84, 56, 8, range(14)),
    "fissure": (PVFX, pvfx("nature/fissure"), 112, 40, 8, range(20)),
    # Its turn into the second phase: the air sucked into it and blown out,
    # the crater its roar leaves, and the red veins it wears from then on.
    "implosion": (PVFX, pvfx("explosions/implosion"), 96, 96, 8, range(28)),
    "crater_impact": (PVFX, pvfx("impacts/crater-impact"), 96, 64, 8, range(17)),
    "berserk": (PVFX, pvfx("status/berserk"), 56, 64, 8, range(16)),
    # An enemy noticing the player, over its head.
    "alert": (AW, aw("10_UI_Symbols/Icon_Exclamation"), 28, 28, 10, range(10)),
    # The dark attacks of Chapter 2's monsters and their boss (no fire
    # past room 10). A rift opening and a hand reaching out of it: the
    # abomination's lash.
    "dark_rift_hand": (
        DARK,
        "Dark VFX 3/Dark VFX 3 (64x48).png",
        64,
        48,
        16,
        range(16),
    ),
    # A grinning spirit, called down and standing a while: the summon.
    "dark_spirit": (DARK, "Dark VFX 4/Dark VFX 4 (48x56).png", 48, 56, 31, range(31)),
    # A skull wisp forming, flying, and bursting: the mage's far shot.
    "dark_wisp_start": (
        DARK,
        "Dark VFX 5/Dark VFX 5 Start (48x48).png",
        48,
        48,
        5,
        range(5),
    ),
    "dark_wisp": (
        DARK,
        "Dark VFX 5/Dark VFX 5 Repeatable (48x48).png",
        48,
        48,
        10,
        range(10),
    ),
    "dark_wisp_hit": (
        DARK,
        "Dark VFX 5/Dark VFX 5 Hit (48x48).png",
        48,
        48,
        7,
        range(7),
    ),
    # A slash tearing a rift that closes again: the ghost's and the
    # Belfry's blinks, upright; slantwise, it waits for a use.
    "dark_rift": (
        DARK,
        "Dark VFX 6/Dark VFX 6 Vertical (48x64).png",
        48,
        64,
        16,
        range(16),
    ),
    "dark_rift_diagonal": (
        DARK,
        "Dark VFX 6/Dark VFX 6 Diagonal (48x64).png",
        48,
        64,
        16,
        range(16),
    ),
    # A ringed black orb, flying, then collapsing: the gold abomination's.
    "dark_orb": (
        DARK,
        "Dark VFX 7/Dark VFX 7 Repeatable (48x48).png",
        48,
        48,
        12,
        range(12),
    ),
    "dark_orb_end": (
        DARK,
        "Dark VFX 7/Dark VFX 7 Ending (48x48).png",
        48,
        48,
        17,
        range(17),
    ),
    # A rune and a streak bursting forward: a pounce's and a lunge's trail.
    "dark_streak": (DARK, "Dark VFX 8/Dark VFX 8 (72x32).png", 72, 32, 16, range(16)),
    # Thorns rising out of the floor: the abomination's wave.
    "dark_thorns": (DARK, "Dark VFX 9/Dark VFX 9 (48x56).png", 48, 56, 16, range(16)),
    # An eye opening, staring and bursting: a rust monster going off.
    "dark_eye": (DARK, "Dark VFX 10/Dark VFX10 (48x48).png", 48, 48, 26, range(26)),
    # A ring warning on the floor, then a pillar erupting: the mage's patch.
    "dark_pillar": (DARK, "Dark VFX 11/Dark VFX 11 (32x48).png", 32, 48, 14, range(14)),
    # A crescent drawn, then slashed: the ghost's claws.
    "dark_crescent": (
        DARK,
        "Dark VFX 12/Dark VFX 12 (48x48).png",
        48,
        48,
        13,
        range(13),
    ),
}


# Clips whose frames are cut to a band of their rows (the first row kept,
# and how many), where the pack leaves empty rows round what is drawn: the
# dust ends on its frame's bottom row, so the game stands it on the floor.
ROWS = {
    "dust_land": (2, 12),
    "dust_jump": (2, 16),
    "dust_dash": (3, 14),
    # Those that stand on the floor end on the row of their pivot.
    "fire_tornado": (0, 75),
    "mech_explosion": (0, 120),
    "lava_burst": (0, 63),
    "lava_wave": (0, 63),
    "ground_slam": (0, 47),
    "hammer_smash": (0, 47),
    "fissure": (0, 30),
    "crater_impact": (0, 44),
    "berserk": (0, 62),
}


# Clips recoloured after they are cut, by ImageMagick's `-modulate`
# (brightness, saturation, hue, 100 each leaving it as it is; a hue of 200 is
# half a turn round the colour wheel). Poison is purple in this game, where
# the packs draw it green.
RECOLOUR = {
    "poisoned": "100,115,206",
    "poison_splash": "100,115,206",
    "toxic_burst": "100,115,206",
}


# Clips whose coloured pixels alone are turned round the colour wheel by
# this share of a turn, their greys (smoke, rubble) left as they are. The
# hero's fire is their dust set alight: turned from the packs' orange
# toward violet.
HUE_TURN = {
    "fire_tornado": 0.74,
    "lava_burst": 0.74,
    "flamethrower": 0.74,
    "mech_explosion": 0.74,
}


# Clips whose white-hot pixels are turned a pale yellow after they are cut,
# so the charge reads blue and yellow.
YELLOW_CORE = {
    "robot_bolt",
    "robot_bolt_hit",
    "robot_plasma",
    "robot_dash",
    "robot_arc",
}


def main(names):
    """Cuts every clip, or only the ones named on the command line."""
    OUT.mkdir(parents=True, exist_ok=True)
    for name, (pack, sheet, width, height, columns, frames) in CLIPS.items():
        if names and name not in names:
            continue
        source = PACKS / pack / sheet
        top, kept = ROWS.get(name, (0, height))
        crops = []
        for index in frames:
            x = (index % columns) * width
            y = (index // columns) * height + top
            crops += [
                "(",
                str(source),
                "-crop",
                f"{width}x{kept}+{x}+{y}",
                "+repage",
                ")",
            ]
        target = OUT / f"{name}.png"
        recolour = ["-modulate", RECOLOUR[name]] if name in RECOLOUR else []
        if name in HUE_TURN:
            recolour += [
                "-colorspace",
                "HSL",
                "-channel",
                "R",
                "-fx",
                f"u.g > 0.25 ? (u.r + {HUE_TURN[name]} > 1 ? u.r + {HUE_TURN[name] - 1} : u.r + {HUE_TURN[name]}) : u.r",
                "+channel",
                "-colorspace",
                "sRGB",
            ]
        if name in YELLOW_CORE:
            recolour += [
                "-channel",
                "RGB",
                "-fx",
                "intensity>0.8 ? channel(1.0,0.95,0.7,1) : u",
                "+channel",
            ]
        subprocess.run(
            [
                "magick",
                *crops,
                "-background",
                "none",
                "+append",
                "+repage",
                *recolour,
                str(target),
            ],
            check=True,
        )
        print(f"{pack}/{sheet} -> {target.relative_to(ASSETS)} ({len(frames)} frames)")


if __name__ == "__main__":
    main(sys.argv[1:])
