# List available recipes.
default:
    @just --list

# Run the game. Pass a room ID to start new runs there: `just run 7`, a
# number of bonuses (or `all`) for every run to open with: `just run 1 all`,
# the chapter the room is played in: `just run 7 0 2`, and the weapon every
# run holds (else the first of `config/weapons.yaml`): `just run 999 0 1 hands`.
run room="1" bonuses="0" chapter="1" weapon="":
    cargo run -- --room {{room}} --bonuses {{bonuses}} --chapter {{chapter}} {{ if weapon == "" { "" } else { "--weapon " + weapon } }}

# Try combat in the test room, its waves coming back for ever, with a chapter's
# enemies: `just sandbox 3`. Tab lists every bonus and technique to turn on and
# off, a number key picks the weapon, H turns infinite health on and off.
sandbox chapter="1":
    cargo run -- --room 999 --chapter {{chapter}}

# Run the game starting directly at a chapter's boss: `just boss 2`.
boss chapter="1":
    cargo run -- --room {{ shell("echo $((900 + $1))", chapter) }}

# Look closely at one thing at a time, frame by frame, with its sounds: an
# enemy or a boss (its attacks, entrance, death, phases and clips), the hero
# (`hero/dash`, `hero.sword+2/heavy` holding two units of dust), the scenery
# (`chapter_3/backdrop`, `chapter_3/gate`, `hub/room`) or a recording
# (`sounds/jump`). `just gallery foreman`
# opens on an enemy, `just gallery foreman/ram@0.42` on a moment of what it
# does, `just gallery blade_unit+2/attack` on one wearing armor. Its copy
# button gives that address back, with what a prompt needs about it.
gallery address="blade_unit":
    cargo run -- --gallery {{address}}

# Take pictures of the same into target/gallery, with no window, and print how
# it goes second by second: `just gallery-shot foreman/ram` (what tells it),
# `just gallery-shot foreman/ram@0.42` (that moment). `--hitboxes` outlines
# what hits and what is hit, `--panels` leaves the gallery's panels in.
gallery-shot address *args:
    @RUST_LOG=error cargo run --quiet -- --gallery {{address}} --shot {{args}}

# Capture screenshots of part of a run into target/visual-walkthrough:
# `just walkthrough menus`, `just walkthrough 3`, `just walkthrough 3-5`,
# `just walkthrough dust` (the hero's dust staged beat by beat in room 1),
# `just walkthrough death` (the death, on into the Hub opening),
# `just walkthrough begin` (Begin pressed: off the roof and into the Hub);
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

# Run every check before committing: formatting, lint and all the tests. The
# native build is left to CI: Clippy already checks the binary.
check:
    cargo fmt --all -- --check
    cargo clippy --locked --all-targets -- -D warnings
    cargo nextest run --locked

# Check while iterating: formatting and lint, then only the tests matching a
# filter, if one is given: `just quick enemy_jumping`.
quick filter="":
    cargo fmt --all -- --check
    cargo clippy --locked --all-targets -- -D warnings
    {{ if filter == "" { "" } else { "cargo nextest run --locked " + filter } }}

# Run the end-to-end scenarios: the real game, headless, played through key events.
e2e:
    cargo nextest run --locked -E 'test(/::e2e::/)'

# Play all of Chapter 1 with the scripted test pilot. Ignored by the tests
# while rooms are being designed, since it depends on their layouts.
playthrough:
    cargo nextest run --locked --run-ignored only chapter_one_run

# Run the tests, optionally filtered by name: `just test enemy_jumping`.
test filter="":
    cargo nextest run --locked {{filter}}

# Format the Typst sources in art/ with typstyle (CI checks it).
art-fmt:
    typstyle -i art

# Cut the sci-fi pack (packs/sci_fi/) into materials, props and a background.
# Needs ImageMagick; the PNGs are committed, so only after the pack or a piece
# changes.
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
