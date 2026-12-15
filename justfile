# List available recipes.
default:
    @just --list

# Run the game. Pass a room ID to start new runs there: `just run 7`, a
# number of bonuses (or `all`) for every run to open with: `just run 1 all`,
# and the chapter the room is played in: `just run 7 0 2`.
run room="1" bonuses="0" chapter="1":
    cargo run -- --room {{room}} --bonuses {{bonuses}} --chapter {{chapter}}

# Run the game starting directly at a chapter's boss: `just boss 2`.
boss chapter="1":
    cargo run -- --room {{ shell("echo $((900 + $1))", chapter) }}

# Capture screenshots of part of a run into target/visual-walkthrough:
# `just walkthrough menus`, `just walkthrough 3`, `just walkthrough 3-5`,
# `just walkthrough dust` (the hero's dust staged beat by beat in room 1),
# `just walkthrough death` (the death, on into the Hub opening);
# `just walkthrough 1 --bonuses all` plays it holding every bonus.
walkthrough what *args:
    cargo run -- --visual-walkthrough {{what}} {{args}}

# Take a picture of whole rooms into target/room-shots, with no window:
# `just shot 3`, `just shot --grid 3 4` (ruled in H), `just shot --chapter 2 3`
# (room 3 as Chapter 2 plays it), `just shot` for every room;
# `just shot --moments 8 3` plays it on, a picture every 0.1 s (`8:0.5`: every
# 0.5 s), and `just shot --hero 12,4 3` takes the game's own view of it with the
# hero's feet there.
shot *args:
    @scripts/room_shot.sh {{args}}

# Format all Rust code.
fmt:
    cargo fmt --all

# Run every CI check: formatting, lint, tests, and the native build.
check:
    cargo fmt --all -- --check
    cargo clippy --locked --all-targets -- -D warnings
    cargo test --locked
    cargo build --locked --bin afterward

# Run the end-to-end scenarios: the real game, headless, played through key events.
e2e:
    cargo test --locked e2e::

# Play all of Chapter 1 with the scripted test pilot. Ignored by `cargo test`
# while rooms are being designed, since it depends on their layouts.
playthrough:
    cargo test --locked chapter_one_run -- --ignored

# Run the tests, optionally filtered by name: `just test enemy_jumping`.
test filter="":
    cargo test --locked {{filter}}

# Format the Typst sources in art/ with typstyle (CI checks it).
art-fmt:
    typstyle -i art

# Recolour the horror pack's monsters into their other palettes
# (unused_enemies/horror/gold/, out of the game). Needs ImageMagick; the PNGs
# are committed, so only after a source sheet or a palette changes.
monsters:
    python3 scripts/recolour_monsters.py

# Cut the character packs (packs/dark_fantasy_boss/, shadow_series/,
# pixel_art_05/, pixel_art_09/, zweihander/, character_pack/) into one enemy
# folder each under enemies/ for Lantern Marsh or unused_enemies/ for the rest.
# Needs ImageMagick; the PNGs are committed, so
# only after a pack or a clip changes.
enemy-packs:
    python3 scripts/cut_enemy_packs.py

# Cut the sci-fi pack (packs/sci_fi/) into materials, props, devices, effects
# and a background, and its enemies into unused_enemies/. Needs ImageMagick; the PNGs are committed, so only
# after the pack or a piece changes.
sci-fi:
    python3 scripts/slice_sci_fi.py

# Cut the effects the bonuses show themselves with out of the VFX packs
# (packs/aw_vfx/, packs/pvfx_foundry/) into effects/vfx/. Needs ImageMagick;
# the PNGs are committed, so only after a clip is added or recut.
vfx *clips:
    python3 scripts/cut_vfx.py {{clips}}

# Python art is authored and exported through art.assets; see AGENTS.md.

# Render the Typst pixel art in art/ to PNGs at the same path under src/assets/
# (art/ui/enemy_shield.typ -> src/assets/ui/enemy_shield.png).
# Files starting with `_` are shared libraries, not images.
art:
    #!/usr/bin/env sh
    set -eu
    find art -name '*.typ' ! -name '_*' | while read -r src; do
        out="src/assets/${src#art/}"
        mkdir -p "$(dirname "$out")"
        typst compile --root art --format png --ppi 72 "$src" "${out%.typ}.png"
        echo "$src -> ${out%.typ}.png"
    done

# Write the asset browser's page (src/assets/index.md) and serve it at
# http://localhost:8000: every asset, animated, with where it is used.
assets:
    uv run --with pyyaml python3 scripts/asset_browser.py
    python3 scripts/unused_assets.py
    uvx zensical serve
