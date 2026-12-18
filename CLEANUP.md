# Cleanup PR: checklist

Surveyed on `main` at `d4524e2c` (0.0.10). Numbers are from that tree.

Done so far: `957f782e` (every device but the merchant and the two training
targets, ladder climbing included) and `99b4524d` (art pixel-parity checks).
Rust: 90.8k lines in 267 files, of which ~22k are `src/game/tests/` and ~4.5k
inline `mod tests`, so ~64k of game code. Python `art/`: 226 modules, 77.7k
lines. Tracked assets outside `packs/`: 1,292 files.

Items marked **(decide)** need your call before they are done.

Order matters: do 1 → 2 → 3 → 4 first (deletions, mechanical, low risk; each
its own commit), then 5 (refactor, one commit per item), then 6 (docs, last,
so it describes the end state).

---

## 1. Asset browser and Zensical

- [ ] Delete `zensical.toml`, `src/assets/index.md` (392 KB),
      `scripts/asset_browser.py`, `scripts/unused_assets.py`.
- [ ] Delete the `assets` recipe in `justfile`.
- [ ] Delete the Rust side: the `write_sheet_specs_for_the_asset_browser` test
      and `ASSET_BROWSER_SHEETS` in `src/game/assets.rs` (~l. 370), and the
      doc comment on `sheet_specs` that names the browser.
- [ ] `.gitignore`: drop the `/src/assets/unused/` entry; delete the local
      `src/assets/unused/` folder.
- [ ] `AGENTS.md`: remove both "asset browser index" lines (Assets section and
      Python art workflow).

## 2. Unused assets

Release copies `src/assets/` whole (minus `packs/`) into the archive, so all of
this currently ships.

Found by dumping every path `sheet_specs()` loads (743 sheets) and grepping
the rest against all Rust + YAML. Re-check with the same method after
section 4, since deleting dead Rust/YAML frees more.

**Delete outright**
- [ ] `src/assets/unused_enemies/` (61 files): out of the game by design.
- [ ] Audio never referenced (11): `audio/death-enemy-chapter-2.wav`,
      `elecitric-burst-2.mp3`, `electricity-blast.mp3`, `kill-1.mp3`,
      `magic-burst.mp3`, `metal-crack.mp3` (the `.wav` is used),
      `metal-explode-3.mp3`, `sfx/clock-tick.wav`, `sfx/metal-explode-2.wav`,
      `sfx/metal-explode-3.wav`, `sfx/slow-time-out.wav`.
- [x] `effects/sci_fi/` (gone with the turret in `957f782e`).
- [ ] Effects never loaded: `effects/vfx/{freeze_snap,frozen,ice_shatter,ice_wave,poison_splash,poisoned,time_stop,toxic_burst,toxic_cloud}.png`
      (and their entries in `scripts/cut_vfx.py`'s `CLIPS`).
- [ ] `ui/round.png` and its source `art/ui/round.typ`.
- [ ] `background/*/preview.png` (10 files): pack previews, not loaded.
- [ ] Rename `audio/aaa.mp3` (used by `dust_unit_filled`) to a real name.
- [ ] `art/audio/` (`jump-land.mp3`, `shotgun.mp3`): not referenced and
      differ from the `sfx/` copies. **(decide)** delete, or are they masters?
- [ ] `art/previews/enemy_shield.gif` + `scripts/preview_animated_art.sh` +
      the `!art/previews/*.gif` exception in `.gitignore` (superseded by
      `art.assets.preview()`).
- [ ] `scripts/__pycache__/cut_vfx.cpython-314.pyc` is tracked despite
      `.gitignore`: `git rm --cached`.

**Data entries nothing uses**
- [ ] `background/background_profiles.yaml`: 6 profiles no chapter/room/code
      picks: `city_night_stars`, `city_peach_sunset`, `city_neon_pink`,
      `city_plum_dusk`, `city_teal_evening`, `sci_fi_industrial`.
- [x] Devices: `devices/sci_fi/`, their `devices.yaml` entries, their
      lights, the typing sound, the italic display font (`957f782e`).

**Art sources that are not game assets** **(decide)**
- [ ] `background/city/` (52 files) and `background/sci_fi/` are read only by
      the Python backdrops (`art/ruins|haunted|dunes|lantern_marsh/backdrop.py`,
      `art/chapter_seven/hall.py`). Move them next to the other pack sources
      (e.g. `art/sources/`) so `src/assets/` only holds what the game loads,
      or keep in `packs/` (which release already strips).
- [ ] `src/assets/packs/`: tracked sources for cut scripts. After section 3:
      - drop `character_pack/`, `pixel_art_05/`, `pixel_art_09/`,
        `shadow_series/`, `dark_fantasy_boss/` (only fed `unused_enemies/`);
      - prune `aw_vfx/`, `pvfx_foundry/`, `dark_vfx/` to the sheets the
        remaining `CLIPS` read (+ licences);
      - keep `kenney_ui_audio/` licence + used sources, `sci_fi/` as needed.

## 3. Python, Typst, scripts

**Scripts**
- [ ] Delete `scripts/cut_enemy_packs.py` and `scripts/recolour_monsters.py`
      (write only to `unused_enemies/`) and their `justfile` recipes
      (`enemy-packs`, `monsters`).
- [ ] Delete `scripts/validate_yaml.rb`, `scripts/validate_yaml_lsp.mjs` and
      `.github/workflows/validate-yaml.yml`: `GameData::load` in `cargo test`
      already parses and validates every YAML, and prek runs `check-yaml`.
- [x] `scripts/slice_sci_fi.py`: device and effect strips dropped. What is
      left cuts props, materials, the backdrop and `unused_enemies/`; trim
      the last when `unused_enemies/` goes.
- [ ] `scripts/cut_vfx.py`: drop the 9 unused clips above.

**Python art: modules unreachable from `art/assets.py`** (83 modules,
~25k lines; import graph walked from `art.assets`, counting the recipe names
its exporters resolve with `importlib`)
- [ ] `art/hero/`: concept rounds `a_saint` … `t_broken`, `r_ember`, `s_tall`,
      `u_swarm`, `v_shroud`, `w2_cowl`, `w2_peak`, `w3_heroic`, `w3_onepiece`
      (27 files, ~11k lines), and `render.ROUNDS`. Live chain is `q_export`,
      `q_moves`, `q_preview`, `q_rig`, `q_shedding`, `l_rig`, `flow`,
      `w2_mantle`, `w_driftash`, `w3_lean`, `space`, `render` (`save_gif`,
      `bloom_over`). Then fold `w2_mantle`/`w_driftash`/`w3_lean`/`flow` into
      the live rig if only a few things are borrowed.
- [ ] `art/marsh/`: `a_leaper`, `b_stiltwalker`, `c_lantern_bearer`,
      `d_swordsman`, `e_duelist`, `f_warden`, `g_lamplighter{,_v1,_v2,_v3}`,
      `h_heron`, `i_bellow{,_v1,_v2,_v3}`, `clips`, `export`, `preview`,
      `ninja_design_preview`. Check `ninja_designs`/`ninja_experiment`/
      `ninja_energy_preview` too (reached only through `chapter_three_rework`):
      inline what the approved actors use.
- [ ] `art/merchant/`: concepts `f_…` to `p_…` except `k_ceiling_oracle`
      (10 files) and `preview.py`.
- [ ] `art/robots/`: concepts `a_cutter_torch` … `g_welder_arcfence` (7),
      `moves.py`, `preview.py`.
- [ ] `art/foreman/`: `a_dockhand`, `b_gantry`, `c_clamp`, `d_stoker`,
      `d_preview`, `preview`.
- [ ] `art/monsters/`: `boss_lamplighter` (1.6k lines), `boss_matriarch`,
      `clips`, `preview`.
- [ ] `art/dunes/`: `boss_sundial`, `preview`. `art/quarry/`: `clips`,
      `preview`, `veins`. `art/paper/`: `d_blotter`.
- [ ] Per-family `preview.py` / `clips.py` duplicate `art.assets.preview()`:
      all go.
- [x] Migration parity: `art/verify.py` and its fixtures deleted, tests
      rewritten (`99b4524d`). `test_every_recipe_can_be_imported` still
      imports every concept module: narrow it to `art.assets`' recipes when
      the concepts go.
- [ ] After deletions: `uv run ruff check`, `ruff format --check`, `ty check`,
      `pyrefly check`, `pytest`, and `export_all(output=target/art-check)`
      diffed against `src/assets/` must be byte-identical.

**Typst**
- [ ] Delete `art/ui/round.typ` (above). Every other `.typ` output is used.
- [ ] Unify the family entry point list: `FAMILIES` in `art/assets.py` omits
      `dunes`/`bloom`/`mirror`/`chapter_seven`, which are special-cased below
      it; one table.

## 4. Rust code not used in practice

Rustc already rejects dead items (no `allow`/`expect` anywhere), so what is
left is code only data could reach, and no data does.

**4.1 Devices no room places** — [x] done in `957f782e`: only the
merchant, sparring post and hanged hull are left.

**4.2 Enemy config never set by any enemy type** (all in
`src/data/enemies.rs` + the code that reads them)
- [ ] `EnemyAttackConfig.guard` / `EnemyGuardConfig` (counter clip, windup,
      strike frame) and `Stance::Guard` / `countering` in `combat/blows.rs`,
      `enemy_body.rs`, `enemy_ai.rs`: the framewarden's counter was removed,
      its guard is now `habits`.
- [ ] `EnemyTypeConfig.procedural_movement` / `ProceduralMovementConfig` /
      `ProceduralMovementState` and its branches in `enemy_ai.rs` (l. 261,
      649, 709, 2124), `world.rs`, plus `tests/procedural_movement.rs`.
- [ ] `EnemyTypeConfig.roll` / `EnemyRollConfig.after_wounds` and the `roll`
      clip branches in `enemy_ai.rs`.
- [ ] `EnemyTypeConfig.split` / `EnemySplitConfig` / `EnemyBody.splits`.
- [ ] `EnemyTypeConfig.hover_h` / `EnemyBody.hover`.
- [ ] Re-run the check (`scratch` script: every `Deserialize` field whose key
      no YAML writes) after each removal: it cascades.

**4.3 Smaller dead data paths**
- [ ] `FootstepSound::Wood` (no surface uses it).
- [ ] `MeleeStrike::Strike1/Strike2` variants, `AnimationClip.row` /
      `first_frame` in `player_animations.rs`, if every clip is one row.
- [ ] `Placement.rotation_deg` (no room rotates anything) and the rotation
      handling in `collision.rs`, `room_art.rs`, devices, editor inspector.
- [ ] `GameAction::MoveUp/MoveDown` now only aim the uppercut and the slam;
      their control labels read `UP` / `DOWN`. Check the controls screen.
- [ ] `DeviceArt.px_per_h` (32, the sci-fi scale) no longer applies to any
      kind: every one left sets 68. Fold it, and each kind's single
      `default` sheet, into a flatter `devices.yaml`.
- [ ] `#[cfg(test)]`-only helpers in game modules (`session.rs`
      `rooms_in_the_run`, `bloom.rs` `is_full`, `world.rs`, `stats`, the 14
      gated re-exports in `combat/mod.rs`): move into the tests or test helpers.
- [ ] Cargo: `bevy_ui_widgets` feature is enabled but nothing imports it.

## 5. Rust refactor

Ranked by size of the win.

**5.1 Sprite sheet tables → data** (asset that is now code)
- [ ] The 12 `src/game/assets/*_sheets.rs` (~1.4k lines) are frame counts,
      sizes and fps that the Python exporters *print* and someone pastes in.
      Have each exporter write a sidecar (`enemies/<type>/sheets.yaml`, or one
      `sheets.yaml` per family) next to the PNGs, loaded by `GameData` like
      `player/animations.yaml`. `sheet_specs()` becomes one loop.
- [ ] `sprites.rs`: the big `"welder_unit" => "welder_unit_idle"` match is
      `format!("{type}_idle")`; derive it.

**5.2 Stringly-typed data → enums / newtypes** (80 `String` fields in `data/`)
- [ ] `EnemyTypeConfig.behavior: String` (`"boss"`, `"melee_pursuit"`,
      `"ranged_keep_distance"`, `"mirrored"`, `"training"`) compared with
      `==` in `enemy_ai.rs`: make it an enum.
- [ ] Attack `kind: String`, clip names (`"jump_slam"`, `"idle"`, `"hurt"`…)
      passed to `set_enemy_animation`: a `Clip` enum or interned key checked
      at load against the sheets.
- [ ] Sheet keys (`sheet: String`) validated at load into a `SheetKey`
      newtype, so a missing sheet fails in `GameData::load`, not at runtime.

**5.3 `enemy_ai.rs`: one ~2,100-line system** (l. 47-2184)
- [ ] Split into ordered systems in a `SystemSet` chain (sense → decide →
      move → attack → animate), one per mechanic, each querying only the
      components it needs.

**5.4 `EnemyBody`: one component with 62 fields**
- [ ] Split per mechanic into optional components (`Jumping`, `Climbing`,
      `Ambush`, `Lurk`, `Hearing`, `Shell`, `FrontGuard`, `Burrow`, `Fold`,
      `Phases`, `Haul`, `Statuses`, `Attacks`…), inserted at spawn only when the
      type has the config, with `#[require]` for the always-present ones. Then
      mechanic systems filter with `With<…>` instead of `if let Some` on
      `Option` fields, and the chapter modules (`aging`, `hearing`, `habits`,
      `herd`, `retrace`, `erode`, `redraw`, `shatter`, `smoke`…) own their
      components.

**5.5 `data.rs::validate`: one 1,776-line function** (l. 155-1931)
- [ ] Move each check to the config type it validates (`impl Validate`, or
      `TryFrom<Raw>` / newtypes as AGENTS asks), so loading a struct that
      parsed means it is valid. `data.rs` keeps loading + cross-file checks.

**5.6 Plugin per module, no glob hub**
- [ ] `GamePlugin::build` in `game/mod.rs` (922 lines, 93 registrations)
      wires almost every module's resources, messages and systems; only 13
      `Plugin`s exist. Give each module its own `Plugin` that registers its
      own resources/messages/systems; `GamePlugin` becomes a plugin group.
- [ ] 149 of 185 game files start with `use super::*`, pulling in everything
      `mod.rs` imports (and `combat/mod.rs`'s re-export list). Replace with
      explicit imports, then trim `mod.rs`/`combat/mod.rs` to what is shared.
- [ ] Introduce `SystemSet`s (there are none) for the frame order
      (input → player → enemies → combat → effects → UI) instead of 47
      `.chain()` and 23 `.after()` ties.

**5.7 Screen state**
- [ ] `GameScreen` is a flat 22-variant enum mixing in-run screens with
      overlays (`Paused`, `Build`, `Shop`, `Dialogue`, `ConfirmLeave`,
      `Settings`, `Controls`). Use a `ComputedStates` `InRun` (replaces
      `GameScreen::in_room`-style helpers and the 15 repeated
      `in_state(Playing)`), and `SubStates` for overlays.

**5.8 Menus / focus**
- [ ] `MenuFocus`, `ShopFocus`, `BuildFocus` (+ settings, saves, bonus
      screen) each hand-roll focus and directional navigation. Move to
      Bevy's `InputFocus` + `DirectionalNavigation` (`bevy_input_focus`), one
      shared input → navigation system.

**5.9 Events over polling**
- [ ] 3 observers in the whole game; 12 `Message` types. Damage, death,
      room cleared, bonus taken, ware bought, etc. are good observer /
      `EntityEvent` candidates where systems now poll components or flags each
      frame (e.g. `phases_announced`, `boss_dropped`, timers in `Local`s).

**5.10 Constants vs data**
- [ ] 322 `const …: f32` and 68 `const …: Color` in game code. Gameplay
      tuning among them moves to `gameplay.yaml` (AGENTS rule); pure
      layout/drawing constants stay. Conversely, `gameplay.yaml` (1,510
      lines) entries nobody tunes (UI pixel sizes, fixed animation
      offsets) can become `const`s. Do this as a pass per module, not
      wholesale.
- [ ] `room_yaml.rs` (820 lines) hand-writes canonical YAML; check whether
      `#[derive(Serialize)]` + a small post-format keeps the same layout.

**5.11 Tests**
- [ ] 82 test files, ~26k lines. Delete tests of removed features (4.x).
      Merge the unit-test files in `src/game/tests/` that set up the same
      app (e.g. `enemy_*`, `slopes`, `falling`, `platform_movement`) behind one
      shared harness; keep e2e scenarios as AGENTS describes.

## 6. Documentation

- [ ] `AGENTS.md`:
      - "Chapter 1 is the current focus": chapters 1–9 are in; restate scope.
      - "A run spans 70 rooms in ten chapters": there are 9 chapter files,
        no chapter 6 boss, 23 pool rooms. State what is true now and what is
        the target.
      - Python art table: add `export_training`, `export_dunes`,
        `export_dunes_boss`, `export_bloom`, `export_bloom_enemies` (Chapter
        8 is missing entirely), the Typst `art/ui`, `art/foreground`,
        `art/sky`; drop "Historical concepts are preserved beside the active
        recipes" and the parity section if 3 deletes them.
      - Remove asset-browser, `just assets`, `just monsters`,
        `just enemy-packs`, validate-yaml mentions.
      - Room authoring: add the device list that actually exists after 4.1.
- [ ] `design/bonuses.md`: says "Status: implemented" and that bosses drop
      a shard *and a dust orb*; AGENTS says a shard. Fold what is still
      true into AGENTS (or a `docs/` page) and delete the design doc.
- [ ] `docs/story.md`: keep (narrative draft), check against
      `config/dialogue.yaml`.
- [ ] `justfile` comments: the `vfx`/`sci-fi` recipes name packs that 2/3
      remove.
- [ ] CI: `lint.yml` and `release.yml` install nightly while `tests.yml`
      installs stable, and `rust-toolchain.toml` pins `nightly`. Pick one.
- [ ] Doc comments that name removed things (e.g. `scripts/asset_browser.py`
      in `assets.rs`, `unused_enemies/` in `justfile`): grep after each
      deletion.

---

## Verification for the PR

- `just check`, `just e2e`, `just playthrough`.
- `just shot` (all rooms) and `just walkthrough menus` / `1-3` before and
  after, compared.
- Python checks + `export_all(output=target/art-check)` byte-identical to
  `src/assets/`.
- Re-run the unused-asset dump (temporary test printing `sheet_specs()` +
  grep of every other path) at the end: it should list nothing.
