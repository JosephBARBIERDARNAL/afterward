# Afterward

Afterward is an offline, single-player 2D action roguelite platformer made with Rust and Bevy. It targets macOS, Windows, and Linux. Chapter 1 is the current focus. Work on later chapters only when requested.

## Game design

- A run spans 70 rooms in ten chapters. Rooms are hand-authored and chapter-agnostic: one pool (`rooms/`) that every chapter draws from. As a run starts it plans each chapter: 6 pool rooms drawn at random, no room twice while the pool lasts, then the chapter's own boss room. The run ends with the last chapter whose boss room is playable. A new game's first run opens in room 1, with no bonus: the Hub is met only once a run ends. After that the player waits in the Hub (room 0), where the merchant sells what outlives a run, one key (`switch_weapon`) turns to the next weapon unlocked, and the training targets are there to try it on. A run starts only through the Hub's dust rift: Interact opens a short confirmation of what the run takes, and confirming sends the hero off as smoke. The Hub offers no bonus. Death returns the player to the Hub with a fresh build: only what was bought carries over.
- Chapter 7 is a blackout (`blackout:` of its file, `src/game/blackout.rs`): its platforms are drawn unlit, and the lighting pass shows them only round the hero, round its glowing enemies and along the arcs that run over bare surfaces. A faint lip always marks every floor. Enemies, their wind-ups and their shots stay readable with no arc about.
- The saved game (`save.yaml`, up to three slots so several people may play on one machine: the main menu's Continue picks a saved game up again, and New starts one in a free slot or, all taken, in one given up) keeps the shards earned, what was bought with them, the weapon last picked, and how runs ended, which the Hub lays its echoes out from. A run in progress is never saved, and a run's own numbers are let go of once the screen it ends on is left.
- A chapter (`chapters/chapter_NN.yaml`) gives the rooms it plays its look (backdrop and colorway), its mood, how its enemies come in, the enemy types on four slots with a stronger type for each, and its boss. Rooms place enemies on slots, never by type, so any room fits any chapter.
- Rooms are multilevel arenas. Platforms are solid on all sides and stop shots. Mix short wave fights, gauntlets, and elite duels. Enemies telegraph attacks and deal damage through attack hitboxes and projectiles. Each armor layer absorbs one hit. Enemies' bodies never block the hero, who walks through them. No enemy is armored by default: as a regular enemy comes in it rolls, apart, for its slot's stronger type and for armor (`room_flow.enemy_rolls`). Enemies' health and damage grow chapter by chapter (`room_flow.enemy_health`, `enemy_damage`); a stronger type is written with its base type's numbers and multiplied by `room_flow.stronger_enemies`.
- The player fights in melee and closes distance with jumps and dashes. A run holds one weapon (`config/weapons.yaml`), picked in the Hub before it starts (a new game's first run holds Hands); every saved game has Hands and the Sword (`unlocked`), and the merchant sells the others. Every weapon fills the same moves, Attack (a combo, on the ground and in mid-air), Heavy (Attack held, then let go) and Slam (Down + Attack in mid-air), with its own relationship to dust. Hands is the first; the Sword parries a body caught at the end of its wind-up and grows its blade with the dust held; the Axe strips extra armor and pours all the dust held into its charged cleave. Each move is a slot (`MoveSlot`) a bonus can ride. Techniques change the player's moves: they are bought from the Hub's merchant rather than earned in a run, and every run that follows holds them. An upgrade of a technique is sold once that technique is owned. Infusions put a kind of dust (Fast, Heavy or Eating, each using dust its own way) on a move slot at a level of 1 to 5, the card's rarity its level: the same kind again raises it, another replaces it. Bonuses come in five families (`config/bonuses.yaml`): infusions, kind upgrades (offered once the kind is held), combos of two kinds (once both are held), weapon upgrades (deepening the run's weapon's signature move, offered only for it) and traits (health, dust held, critical hits, getting about). A room's item offers three cards, one of them always an infusion. A boss room's item offers ordinary bonuses, leaning on the rarer ones. Give player actions a dedicated animation and make bonuses visibly show when they take effect.
- Clearing the last wave restores health and makes the room's bonus available. Clearing without taking damage favors rarer offers. Interact opens the bonus choice. Enemies drop no health. Taking it opens the gate in the room's right wall (`exit:` of a room file: the floor it opens on). The hero walks out, over the gangway and in through the next room's entrance, at the controls all the way and with no cut: the next room stands level with the gate left, whatever their heights, and the gate shuts behind them. Into a new chapter, out of the Hub, and in the chapters without gates (the blackout and the bloom), the hero still crosses automatically as smoke. A chapter's boss going down clears the chapter and drops a shard, every time; the hero picks it up before the room's bonus. Shards are the only currency. The merchant sells, each for its own shards, the techniques, the weapons, +10 max health (from 50, up to twenty times), dust orbs (a unit of dust each), critical hits (none land until bought), rerolls and afterlives (each brings the hero back from a blow that would end the run), in one scrolling list by category. A run starts with no reroll but those bought. The rerolls and afterlives a run holds show at the bottom left; under the dust bar, its weapon and its moves, each lit in the colour of the kind of dust it holds over ticks for the level (`src/game/marks.rs`, the marks the bonus cards and the build window share, drawn in `art/ui/marks/`: a new weapon needs its own). There is no XP.
- `H` is the height of the player's collision box and the unit for gameplay measurements. The camera shows a fixed 16:9 view (20 H × 11.25 H) at every window size.

## Working in this repo

- Do only the requested work and write code only when asked. Ask before resolving unclear or conflicting instructions or treating an experimental choice as settled. Prefer simple changes that are easy to replace.
- Keep room layouts, enemy counts, gameplay tuning, and other game data in [src/assets/](src/assets/). Use [GameData](src/data.rs) to load and validate it. Consult the YAML and code for current values and behavior.
- Room layouts and assets can change freely within the task. Put new gameplay features in a room where they can be tried. Remove obsolete assets after moves, renames, or replacements.
- Preserve concurrent changes. Stage only your own edits. Commit finished features and bug fixes with a concise message using the configured Git identity. Omit AI attribution and co-author trailers. Do not push. Keep development instructions out of `README.md`.
- Do not run `cd DIR` when you're already in the right directory, this is not necessary.
- Be concise in your answers and messages, go straight to the point.

## Rust conventions

- Keep modules focused. `src/game/mod.rs` wires `GamePlugin` and holds shared items. Keep components and resources in the modules that own them.
- Fix Clippy findings without lowering lint levels or adding suppressions.
- Model validation and conversion with newtypes implementing `Deserialize`, `FromStr`, or `TryFrom`.
- Inline single-use helpers. Inline test fixtures used by only one or two tests.
- Group imports from a crate in one `use` statement. Expose a field as `pub(crate)` instead of writing a getter that only returns it.
- Prefer operations that name what moves, such as `Option::take`, `Vec::split_off`, or `HashMap::remove`, over `std::mem::take`.

## Run and verify

- Run commands from the repository root. See the [justfile](justfile) for recipes. Use `just run <room>` to start at a specific room, and `just run <room> 0 <chapter>` to play it in another chapter.
- Run `just check` after code changes. It checks formatting, Clippy, tests, and the native build. Local builds link Bevy dynamically through the default `dev` feature. CI and release builds use `--no-default-features`. Hook configuration lives in [prek.toml](prek.toml).
- Add a headless end-to-end scenario for each player-facing flow or input bug. Use input events and inline rooms so scenarios survive layout edits. Reserve `defeat_enemies` and `take_bonus` for steps whose input depends on room layout. Use copied data when a test saves YAML. Run `just e2e` for the scenarios or `just playthrough` for the layout-dependent Chapter 1 run.
- Use `just walkthrough menus` or `just walkthrough 3-5` to inspect a sequence of screens. Check the screenshots after the changed screen too.

## Room authoring

- After every room YAML edit, run `just shot <room>` and inspect the PNG in `target/room-shots/`. Use `just shot --grid <room>` to read placement coordinates and `just shot --chapter <n> <room>` to see a room in another chapter. `just shot --moments 8:0.5 <room>` plays the room on and takes a picture every 0.5 s, for what a still cannot show, and `--hero <x>,<y>` takes the game's own view of the hero standing there. Room coordinates start at the lower left. Spawn positions mark the feet baseline.
- Every room of a run has an `entrance`, a door in its left wall, and a playable pool room an `exit`, one in its right wall. The hero starts just inside the entrance; only a room with none (the Hub, the test room) has a `player_spawn` instead. Both doors need a floor running up to the wall at their own height and 2 H of clear air. Loading and saving refuse a door that cannot be walked up to. Keep the last wave, the bonus and the exit in the same part of the room, so the player never walks back through an empty one. In the editor, the room's Entrance and Exit rows give it its doors, each dragged up and down its wall.
- Pool rooms are numbered from 1 with no gap. Chapter `n`'s boss room is room `900 + n`, stored as `chapters/chapter_NN_boss.yaml`, and is the only room that places the boss slot.
- The debug room editor opens from the main or pause menu and has built-in shortcut help. With nothing selected, `M` turns between the room's rows, its chapter's and the chapter's mood; the room's Chapter row shows it in another chapter. Playtest changes in memory or use room 999 to try builds against repeating waves. Saving validates the data and rewrites room and chapter YAML in the canonical layout.
- Put per-item notes in `label:` fields because the editor rewrites YAML comments. When adding a room or chapter field, update [room_yaml.rs](src/data/room_yaml.rs) and check the round trip.
- Keep editor and game behavior aligned. Route editor shortcuts and buttons through the same `EditorAction` and reuse the game's geometry for overlays.

## Assets

- Python art is authored under `art/` using `tinyworld/`, a separate package and Git repository. Follow the Python art workflow below. Coding agents should feel free to fix bugs and add general-purpose tinyworld features when useful for Afterward; follow its own `AGENTS.md` and keep commits separate.
- Keep asset sources and outputs together in version control. Preserve the source sheets and licenses needed to reproduce cuts. Verify the license before using a new pack. Pack sources live under `src/assets/packs/`.
- For Typst art under `art/`, run `just art-fmt` and `just art`. Commit the source and generated PNG. Use the Typst and typstyle versions pinned in [art.yml](.github/workflows/art.yml). Draw on whole pixels to keep edges crisp.
- For hero animations, edit `art/hero/q_moves.py` and the body/lighting in `art/hero/l_rig.py` and `q_rig.py`. Preview with `art.assets.preview("hero", clip="strike_1")` and regenerate with `art.assets.export_hero()`. Update [animations.yaml](src/assets/player/animations.yaml) with the exported frame count and rate. Preserve one-shot gameplay durations and align each strike with its configured contact time.
- Use recorded audio. Leave cues without recordings silent.

## Python art workflow

- Run from this repository root. Keep the independent tinyworld checkout at `tinyworld/` (clone `https://github.com/josephbarbierdarnal/tinyworld` there if missing). `uv sync --group dev` installs the locked art environment. `uv run python` opens Python with the local tinyworld package available. After changing tinyworld, run `uv sync --reinstall-package tinyworld` so this environment uses its new code.
- Creation, preview and export are Python APIs, with no asset CLI or argument parsing. `just art` still renders only Typst; pack slicing remains in `scripts/`.
- `art/assets.py` is the entry point. Its `animation()` returns a tinyworld `Animation`; `preview()` saves a GIF under `target/art-previews/` and returns its path. Use the animation’s `save_gif()` directly to customize the preview. Native frames retain their source cell; game exporters apply the game's common height, centered crop and anchor.

```python
from art.assets import preview, export_robots, export_hero

preview("robot", "cutter", clip="attack")
preview("hero", clip="strike_1")
export_robots(["cutter"])  # Normal/dark clips and wreckage in src/assets/enemies/
export_hero()             # The hero's clips
```

| Sources | Current recipes | Export function in `art.assets` |
| --- | --- | --- |
| `art/robots/` | `cutter`, `riveter`, `hauler`, `welder`; shared parts and palette | `export_robots(names=None)` |
| `art/foreman/` | `d_rig.py`, `d_moves.py`, `d_export.py` | `export_foreman()` |
| `art/monsters/` | `abomination`, `mage`, `catto`, `mad_ghost`; forged variants | `export_monsters(names=None)` |
| `art/monsters/boss_belfry.py` | The chapter 2 boss and its clips | `export_belfry()` |
| `art/marsh/` | Approved actors in `chapter_three_rework.py`; energy and ivory/crimson variants | `export_marsh()` |
| `art/quarry/` | `a_knapper`, `b_anvil`, `c_geode`, `d_splinter`, `e_lode`; both veins and shots | `export_quarry(names=None)` |
| `art/paper/` | `a_inkclaw`, `b_scribe`, `c_inkwing`; black-paper variants (`vermilion_*`), `fold.py` (folding up, and turning edge-on) and `ink.py` (the ink pool and splat; the ink shot comes from the Inkwing's rig) | `export_paper(names=None)` |
| `art/hero/` | `q_moves.py`, `l_rig.py`, `q_rig.py`; game sampling in `q_export.py`; `veins.py`, the dust held shown on the body, a row for each quarter filled, laid over every clip from `player/veins/`; `blade.py`, the Sword's cut the game stretches over a blow | `export_hero()` |
| `art/effects/dust_kinds.py` | Fast, Heavy and Eating dust at work (`src/game/combat/kind_effects.rs`): thrown as a sweep, a thrust or along the floor, landing, jumping, and an eroding body crumbling | `export_dust_kinds()` |
| `art/merchant/` | `k_ceiling_oracle.py` | `export_merchant()` |
| `art/pickups/smoke_bloom.py` | The bonus item: its idle loop and its opening | `export_smoke_bloom()` |
| `art/crossings/` | `rift.py`: the dust rift a run leaves the Hub through. `gangway.py`: the gate between rooms, the gangway, the buildings' facade and the marker pointing to the way out; drawn in the colour families the colorways shift, with a paper cut for Chapter 6 | `export_crossings()` |
| `art/lamps/lamps.py` | The lamps rooms place as props: the caged lamp and the tube under a platform | `export_lamps()` |
| `art/ruins/` | Chapter 1, the Reclaimed City: `tiles.py` (concrete surfaces, corner, ledge, plants and cables of the `ruins` colorway) and `backdrop.py` (its skyline, shared by the Hub and the menus) | `export_ruins()` |
| `art/haunted/` | Chapter 2, the haunted quarter: `tiles.py` (masonry, corner, ledge, growth, and the fittings the `haunted` colorway puts in place of the fan, the lamps and the facade) and `backdrop.py` (its skyline and bell tower) | `export_haunted()` |
| `art/lantern_marsh/` | Chapter 3, the Lantern Marsh: `tiles.py` (plank walkways, fieldstone, corner, ledge, growth, and the fittings the `lantern_marsh` colorway puts in place of the fan, the lamps and the facade) and `backdrop.py` (its drowned skyline and leaning lantern, cut from the Bloom's). The enemies are in `art/marsh/` | `export_lantern_marsh()` |
| `art/marsh/drowned_bell.py` | The chapter 3 boss; sheets cut by `bell_export.py` | `export_drowned_bell()` |
| `art/quarry/tiles.py` | Chapter 4, the Cobalt Quarry: bedded rock with sawn faces and galleries, tram-railed floor, corner, ledge, growth, and the fittings the `quarry` colorway puts in place of the fan, the lamps and the facade | `export_quarry_platforms()` |
| `art/quarry/backdrop.py` | Chapter 4's skyline: the city pack's towers along the rim of a terraced pit, under a hammerhead crane | `export_backdrop()` |
| `art/dunes/tiles.py` | Chapter 5, the Glass Dunes: sandstone courses with friezes, colonnades, bronze and run glass, corner, ledge, growth, and the fittings the `glass_dunes` colorway puts in place of the fan, the lamps and the facade | `export_dunes_platforms()` |
| `art/dunes/backdrop.py` | Chapter 5's skyline: the city pack's blocks as palaces buried in dunes, under a colossus of the Sand King (`boss_sandking.py`). Other chapters' skylines import its `rooflines` and `erode` | `export_dunes_backdrop()` |
| `art/chapter_seven/` | Chapter 7's creatures; `perception.py` draws the cues of hearing (the rings where the hero was heard, the question mark of a body that lost them), the Bellows Snail's gust and the Puffskull's flare | `export_chapter_seven()` |
| `art/mirror/sovereign.py` | The Chapter 9 boss, the Silvered Sovereign: an arched mirror on armoured legs, a crimson reflection standing in its cracked glass; its `volley`, `slam`, `swap` and `dead` clips, drawn with the glass enemies' `rig.py` in a 224 by 200 cell | `export_sovereign()` |
| `art/mirror/tiles.py`, `backdrop.py` | Chapter 9, the Mirror: `tiles.py` (polished blue-black stone, silver frames, inset mirrors, a film of still water along every floor, glass growth, and the fittings the `mirror` colorway puts in place of the fan, the lamps and the facade) and `backdrop.py` (its skyline: the city pack's `night-stars` and `neon-pink` towers turned to pale glass in still water, under a giant cracked mirror). Nothing in them is warm: crimson is the reflections' alone | `export_mirror_look()` |
| `art/mirror/enemies/` | Chapter 9's glass enemies: `glint`, `lensbearer`, `quickmere`, `framewarden`, drawn in flat facets of `rig.py`'s cold palette, and their stronger `silvered_` forms recoloured to mirror glass with the reflection's crimson in their eyes and seams; `effects.py` draws the shard, its burst, the floor ripple and the crimson rift | `export_mirror_enemies()` |
| `art/chapter_seven/station.py`, `hall.py` | Chapter 7, the dead power station: `station.py` (riveted plate, cable and ceramic, growth, the fittings the `power_station` colorway puts in place of the fan and the lamps, and the pale lip the game lays along real floors) and `hall.py` (the hall glimpsed behind: the sci-fi pack's industrial skyline under pylons and a dead turbine). Nothing but the lip may be paler than `HINTED` in `lighting.wgsl`, nor both bright and saturated | `export_power_station()` |
| `art/paper/theatre.py`, `stage.py` | Chapter 6, the paper theatre, exported through `environment.py` and drawn at 128 px to the H: `theatre.py` (the pasted card of the platforms, the cut stack along their edges, growth, and the fittings the `paper` colorway puts in place of the fan, the lamps and the facade) and `stage.py` (the torn sky, pop-up castle and moon behind the approved planes of `sources/`). Both lay sheets with `cut.py`, whose `WARM`, `COOL` and `NEUTRAL` stocks set the colour | `export_paper_environment()` |

- For `animation()`, family names are `robot`, `foreman`, `monster`, `marsh`, `quarry`, `hero`, `merchant`, `bloom` and `mirror`. Pass a recipe stem as the actor for robot/monster/quarry, and an approved actor ID for Marsh (`crimson_duelist`, `hooded_warden`, `reed_stilt`, `chain_reaper`). Hero, Foreman and merchant need no actor argument.
- Export functions default to `src/assets/`; `export_all()` regenerates every authored Python asset, including effects, variants and the backdrop. Pass `output=Path("target/art-check")` to any exporter for isolated verification. `export_marsh(update_catalogs=True)` additionally updates its generated Rust/YAML catalogs; ordinary PNG regeneration leaves gameplay data and catalogs alone. Other exporters print their frame/anchor metadata for the corresponding `src/game/assets/*_sheets.rs` and YAML profiles.
- New artwork should use tinyworld `Material`, `Style`, `Canvas` drawing functions and `Animation` with a `Timeline` or pose callback. Keep game-specific shapes, materials, seeds and poses in `art/`; general rendering/export improvements belong in tinyworld. Do not copy its rasterizer back into this repository.
- Migrated rigs return tinyworld `Canvas` objects; `.render()` returns a tinyworld `Frame`. `art/pixels.py` exposes arrays for the game's custom postprocessing and gives each family an independent geometry grid. Use the public `animation()` wrapper when mixing families: it selects the correct cell. The hero's directional outline and cloth lighting remain specialized Canvas subclasses; historical Pillow masks retain exact borrowed-skyline pixel edges.
- Preserve source pixel coordinates, facing, floors/anchors, random seeds, emissive masks, clip counts/FPS and strike/contact timing. Review previews after intentional changes, then export the source and generated PNGs together.
- Check Python changes in `art/` and `scripts/` with `uv run ruff check`, `uv run ruff format --check`, `uv run ty check`, `uv run pyrefly check`, and `uv run python -m pytest`. The first four also run on commit and in CI. The fast tests cover all recipe imports, each current family's first frame and preview path, independent geometry, and the merchant and backdrop exports against their committed PNGs. Also run `just check` for the main project.
- To check an export, run it with `output=Path("target/art-check")` and compare the PNGs it writes with the committed ones.

## Misc

- Sometimes requests will be in French. In those cases, answer in French, but implement everything in English.
