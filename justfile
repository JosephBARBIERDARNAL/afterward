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
# `just walkthrough menus`, `just walkthrough 3`, `just walkthrough 3-5`;
# `just walkthrough 1 --bonuses all` plays it holding every bonus.
walkthrough what *args:
    cargo run -- --visual-walkthrough {{what}} {{args}}

# Take a picture of whole rooms into target/room-shots, with no window:
# `just shot 3`, `just shot --grid 3 4` (ruled in H), `just shot --chapter 2 3`
# (room 3 as Chapter 2 plays it), `just shot` for every room.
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

# Cut the Black Knight's atlas into one strip per clip (enemies/black_knight/).
# Needs ImageMagick; the PNGs are committed, so only after the atlas or a clip changes.
black-knight:
    python3 scripts/slice_black_knight.py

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

# Render the hero's sheets (src/assets/player/sheets/) from its rig in
# scripts/hero_concepts/; the PNGs are committed, so only after a move changes.
# `just hero preview [clip...]` writes the GIFs and the grid of every move to
# target/hero-concepts/q/ instead.
hero *args:
    #!/usr/bin/env sh
    set -eu
    if [ "${1:-}" = preview ]; then
        shift
        uv run --with numpy --with pillow python scripts/hero_concepts/q_preview.py "$@"
    else
        uv run --with numpy --with pillow python scripts/hero_concepts/q_export.py
    fi

# Render the Foreman concepts (Chapter 1's boss) from scripts/foreman_concepts/
# to target/foreman-concepts/: a GIF and a still of each, a lineup, and
# in_room.png, which stands them all on room 10's floor beside the hero at the
# size they are played. `just foreman a_dockhand` renders one.
foreman *names:
    uv run --with numpy --with pillow python scripts/foreman_concepts/preview.py {{names}}

# Look at the Stoker's moves: a GIF and a grid of every frame of each clip in
# target/foreman-concepts/moves/. `just foreman-moves ram pull` does some.
foreman-moves *clips:
    uv run --with numpy --with pillow python scripts/foreman_concepts/d_preview.py {{clips}}

# Render the monster concepts (the horror pack's four, redrawn at the hero's
# own 68 px to the H) from scripts/monster_concepts/ to
# target/monster-concepts/: a GIF and a still of each, a lineup standing
# beside the hero, and beside_old.png, which puts each next to the pack's
# sheet it replaces. `just monster-concepts catto` renders one.
monster-concepts *names:
    uv run --with numpy --with pillow python scripts/monster_concepts/preview.py {{names}}

# Render the chapter 1 robot concepts from scripts/robot_concepts/ to
# target/robot-concepts/: a GIF and a still of each, a lineup beside the hero
# and the pack robots they replace, and the same at the size they are played.
# `just robot-concepts a_cutter_torch` renders one.
robot-concepts *names:
    uv run --with numpy --with pillow python scripts/robot_concepts/preview.py {{names}}

# Render the chapter 1 robots' sheets (src/assets/enemies/<type>/, the dark
# ones too) from their rigs in scripts/robot_concepts/; the PNGs are
# committed, so only after a move changes. It prints the lines
# enemy_sheets.rs and enemy_types.yaml need.
robot-export *names:
    uv run --with numpy --with pillow python scripts/robot_concepts/export.py {{names}}

# Look at the robots' moves: a GIF and a row of every frame of each clip in
# target/robot-concepts/moves/. `just robot-moves cutter attack` does some; a
# bare name takes every clip of that robot.
robot-moves *args:
    uv run --with numpy --with pillow python scripts/robot_concepts/moves.py {{args}}

# Preview the four approved Lantern Marsh enemies and their lineup.
marsh-concepts *names:
    uv run scripts/marsh_concepts/chapter_three_rework.py {{names}}

# Preview particular Marsh actions: `just marsh-moves chain_reaper attack`.
marsh-moves *args:
    uv run scripts/marsh_concepts/chapter_three_rework.py {{args}}

# Export the approved Marsh enemies, their energy, and the game sheet catalog.
marsh-export:
    uv run scripts/marsh_concepts/chapter_three_export.py

# Render the Cobalt Quarry concepts (chapter 4's golems) from
# scripts/quarry_concepts/ to target/quarry-concepts/: a GIF and a still of
# each, and a lineup beside the hero and the golem pack's own body, at the
# hero's scale and at the size the game draws them. `just quarry-concepts
# a_knapper` renders one.
quarry-concepts *names:
    uv run --with numpy --with pillow python scripts/quarry_concepts/preview.py {{names}}

# Look at the Quarry bodies' moves: a GIF and a row of every frame of each
# clip in target/quarry-concepts/moves/, plus <body>_moves.png with every
# clip of a body as a labelled row. `just quarry-moves b_anvil attack` does
# some; a bare name takes every clip of that body.
quarry-moves *args:
    uv run --with numpy --with pillow python scripts/quarry_concepts/clips.py {{args}}

# Render the Quarry bodies' sheets (src/assets/enemies/<type>/) from their
# rigs in scripts/quarry_concepts/; the PNGs are committed, so only after a
# move changes. It prints the lines quarry_sheets.rs and enemy_types.yaml
# need.
quarry-export *names:
    uv run --with numpy --with pillow python scripts/quarry_concepts/export.py {{names}}

# Make Chapter 4's backdrop (src/assets/background/quarry/) out of the city
# pack's unused night-stars skyline: its rows recoloured into the Quarry's
# blues with crystal grown out of their rooflines. The PNGs are committed,
# so only after the script changes.
quarry-backdrop:
    uv run --with numpy --with pillow python scripts/quarry_concepts/backdrop.py

# Look at every Quarry body in every vein of its palette, at the hero's
# scale and at the size the game draws them: the sheet a stronger type's
# colourway is settled on.
quarry-veins:
    uv run --with numpy --with pillow python scripts/quarry_concepts/veins.py

# Look at the monsters' moves: a GIF and a grid of every frame of each clip
# in target/monster-concepts/moves/. `just monster-moves catto attack` does
# some; a bare name takes every clip of that monster.
monster-moves *args:
    uv run --with numpy --with pillow python scripts/monster_concepts/clips.py {{args}}

# Render the monsters' sheets (src/assets/enemies/<monster>/) from their rigs
# in scripts/monster_concepts/; the PNGs are committed, so only after a move
# changes. It prints the lines monster_sheets.rs and enemy_types.yaml need.
monster-export *names:
    uv run --with numpy --with pillow python scripts/monster_concepts/export.py {{names}}

# Render the Stoker's sheets (src/assets/enemies/foreman/) from its rig in
# scripts/foreman_concepts/; the PNGs are committed, so only after a move
# changes. It prints the frames and pace boss_sheets.rs must give.
foreman-export:
    uv run --with numpy --with pillow python scripts/foreman_concepts/d_export.py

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

# Render the Hub merchant concepts from scripts/merchant_concepts/ to
# target/merchant-concepts/: a GIF and a still of each, lineup.gif beside the
# hero, and in_room.gif, which stands them all on the Hub's floor at the size
# they are played (run `just shot 0` first). `just merchant a_lantern_keeper`
# renders one.
merchant *names:
    uv run --with numpy --with pillow python scripts/merchant_concepts/preview.py {{names}}

# Render the merchant's idle sheet (src/assets/devices/merchant/oracle.png)
# from scripts/merchant_concepts/k_ceiling_oracle.py; the PNG is committed,
# so only after the rig changes. Update the merchant in devices.yaml with the
# frame size it prints.
merchant-export:
    uv run --with numpy --with pillow python scripts/merchant_concepts/export.py
