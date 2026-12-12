use super::super::{SpriteSheetSpec, UVec2};

/// The monsters: sheets named `<type>_<clip>`, which is how
/// `set_enemy_animation` finds the clip of an action and how an attack of
/// `enemies/enemy_types.yaml` names the one it plays. All of them are drawn
/// facing right.
pub(super) fn sprites() -> Vec<SpriteSheetSpec> {
    // The four monsters of chapter 2 and up, drawn by the rigs in
    // `art/monsters/` and written out by `art.assets.export_monsters()`,
    // which prints exactly the lines below. Each is one sheet per clip, a
    // row of cells with the body standing on the middle of each, at the
    // hero's own 68 px to the H. A clip's cell is only as wide as that clip
    // needs — the sprite is anchored on the middle of its frame, so the
    // abomination's lash may have 348 px to reach across while its idle
    // keeps to 130 — but every clip of a monster is the same height, because
    // the game reads a type's padding off its idle sheet when it spawns and
    // never looks again.
    [
        (
            "abomination",
            102,
            [
                ("idle", 130, 32, 12.0),
                ("walk", 174, 12, 16.0),
                ("attack", 348, 28, 20.0),
                ("hurt", 130, 6, 24.0),
                ("dead", 170, 24, 18.0),
                ("climb", 130, 16, 16.0),
            ]
            .as_slice(),
        ),
        (
            "mage",
            74,
            [
                ("idle", 48, 48, 24.0),
                ("walk", 54, 32, 24.0),
                // One cast for each attack: the pillar is summoned overhead
                // and dragged down at the floor, the wisp is shoved out.
                ("summon", 58, 25, 24.0),
                ("throw", 68, 23, 24.0),
                ("hurt", 48, 6, 24.0),
                ("dead", 64, 20, 24.0),
            ]
            .as_slice(),
        ),
        (
            "catto",
            34,
            [
                ("idle", 74, 32, 12.0),
                // A gallop: at 4 H a second, that is how an animal this
                // size moves. Its pace keeps a planted paw near the speed
                // the floor goes by.
                ("walk", 80, 12, 36.0),
                ("attack", 78, 16, 24.0),
                // The leap it opens with, and the air it spends. The wind-up
                // is all `pounce` is: `update_enemy_ai` throws it into
                // `jump` the instant the telegraph ends.
                ("pounce", 74, 10, 24.0),
                ("jump", 86, 8, 24.0),
                ("fall", 86, 6, 18.0),
                ("hurt", 74, 6, 24.0),
                ("dead", 88, 24, 24.0),
            ]
            .as_slice(),
        ),
        (
            "mad_ghost",
            93,
            [
                ("idle", 56, 32, 16.0),
                ("walk", 74, 20, 16.0),
                ("attack", 110, 24, 24.0),
                // The blink's wind-up twists it into threads; the frames
                // after its last are it winding back together where it lands.
                ("blink", 56, 20, 24.0),
                ("hurt", 52, 6, 24.0),
                ("dead", 76, 24, 20.0),
            ]
            .as_slice(),
        ),
    ]
    .into_iter()
    .flat_map(|(monster, height, clips)| {
        // Each monster twice: the one a room holds, and the forged one it
        // now and then holds instead, which is the same body recoloured by
        // the same export and so shares its cells frame for frame.
        ["", "dark_"].into_iter().flat_map(move |variant| {
            clips
                .iter()
                .map(move |&(clip, width, frames, fps)| SpriteSheetSpec {
                    key: format!("{variant}{monster}_{clip}"),
                    path: format!("enemies/{variant}{monster}/{clip}.png"),
                    frame_width: width,
                    frame_height: height,
                    frames,
                    fps,
                    first_cell: UVec2::ZERO,
                })
        })
    })
    .chain(belfry())
    .collect()
}

/// Chapter 2's boss, the Belfry, from `art/monsters/boss_belfry.py`, written
/// out by `art.assets.export_belfry()`, which prints exactly the lines below.
/// Every clip is the same height, its foot on the bottom row and the tower
/// on the middle column of every cell, so the sweep's cell is padded behind
/// it as far as the arm reaches in front. It has no `hurt` (a boss never
/// flinches) and no walk, jump or fall: it never moves but by its blink.
/// `buff` is the phase turn; `enemies/enemy_types.yaml` names `call`,
/// `sweep` and `blink` on its attacks. `lamp`, `lamp_burst` and `mark` are
/// what its rain brings down, breaks into and warns with.
fn belfry() -> Vec<SpriteSheetSpec> {
    const HEIGHT: u32 = 363;
    [
        ("idle", 238, HEIGHT, 48, 20.0),
        ("blink", 238, HEIGHT, 36, 24.0),
        ("call", 292, HEIGHT, 29, 24.0),
        ("sweep", 358, HEIGHT, 24, 24.0),
        ("buff", 300, HEIGHT, 26, 24.0),
        ("dead", 238, HEIGHT, 36, 24.0),
        ("lamp", 44, 72, 8, 12.0),
        ("lamp_burst", 112, 72, 12, 24.0),
        ("mark", 100, 28, 10, 24.0),
    ]
    .map(|(clip, width, height, frames, fps)| SpriteSheetSpec {
        key: format!("belfry_{clip}"),
        path: format!("enemies/belfry/{clip}.png"),
        frame_width: width,
        frame_height: height,
        frames,
        fps,
        first_cell: UVec2::ZERO,
    })
    .into()
}
