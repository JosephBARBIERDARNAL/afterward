use super::super::{SpriteSheetSpec, UVec2};

/// The clips Lantern Marsh's bodies are played from: sheets named
/// `<type>_<clip>`, which is how `set_enemy_animation` finds the clip of an
/// action and how an attack of `enemies/enemy_types.yaml` names the one it
/// plays. All of them are drawn facing right.
pub(super) fn sprites() -> Vec<SpriteSheetSpec> {
    type Clips = &'static [(&'static str, u32, usize, f32)];
    // The chapter's own bodies, drawn by the rigs in
    // `scripts/marsh_concepts/` and written out by `just marsh-export`,
    // which prints exactly the lines below. Each is one sheet per clip, a row
    // of cells with the body standing on the middle of each, at the hero's
    // own 68 px to the H. A clip's cell is only as wide as that clip needs —
    // the sprite is anchored on the middle of its frame, so the duelist's
    // lunge has 308 px to throw its blade across while its empty-handed
    // stance keeps to 50 — but every clip of a body is the same height,
    // because the game reads a type's padding off its idle sheet when it
    // spawns and never looks again.
    let rigged: [(&str, u32, Clips); 4] = [
        (
            "hooded_warden",
            69,
            &[
                ("idle", 54, 48, 24.0),
                ("walk", 58, 32, 24.0),
                ("attack", 56, 24, 24.0),
                ("hurt", 52, 6, 24.0),
                ("dead", 56, 24, 24.0),
            ],
        ),
        (
            "jade_swordsman",
            89,
            &[
                // It stands with the blade sheathed until it notices anyone,
                // which is the one stance narrow enough to be the body alone.
                ("unarmed_idle", 48, 48, 24.0),
                ("draw", 166, 18, 24.0),
                ("idle", 164, 48, 24.0),
                ("walk", 166, 32, 24.0),
                ("attack", 166, 14, 24.0),
                ("thrust", 166, 16, 24.0),
                ("sweep", 166, 16, 24.0),
                ("heavy", 164, 16, 24.0),
                ("roll", 148, 12, 24.0),
                ("hurt", 164, 6, 24.0),
                ("dead", 166, 24, 24.0),
            ],
        ),
        (
            "crimson_duelist",
            135,
            &[
                ("unarmed_idle", 50, 48, 24.0),
                ("draw", 254, 18, 24.0),
                ("idle", 254, 40, 24.0),
                ("walk", 254, 32, 24.0),
                ("attack", 308, 18, 24.0),
                // The parry: the guard going up, and the answer it gives a
                // blow that lands on it.
                ("guard", 252, 10, 24.0),
                ("counter", 278, 8, 24.0),
                ("hurt", 252, 6, 24.0),
                ("dead", 252, 24, 24.0),
            ],
        ),
        (
            // It carries nothing, so it has no empty-handed stance to draw
            // from: it fights with the head on the end of its neck, and
            // `jump` and `fall` are how it crosses what is in its way.
            "reed_stilt",
            84,
            &[
                ("idle", 74, 40, 24.0),
                ("walk", 74, 28, 24.0),
                ("jump", 60, 6, 24.0),
                ("fall", 60, 6, 24.0),
                ("attack", 92, 14, 24.0),
                ("hurt", 60, 6, 24.0),
                ("dead", 84, 20, 24.0),
            ],
        ),
    ];
    // Still cut from the character pack (`scripts/cut_enemy_packs.py`), which
    // keeps one cell for every clip of a body.
    type PackClips = &'static [(&'static str, usize, f32)];
    let pack: [(&str, UVec2, PackClips); 1] = [(
        "wetlands_boss",
        UVec2::new(236, 87),
        &[
            ("idle", 14, 10.0),
            ("walk", 14, 12.0),
            ("attack", 10, 12.0),
            ("roll_attack", 14, 14.0),
            ("hurt", 1, 8.0),
            ("dead", 33, 14.0),
        ],
    )];
    rigged
        .into_iter()
        .flat_map(|(enemy, height, clips)| {
            clips
                .iter()
                .map(move |&(clip, width, frames, fps)| SpriteSheetSpec {
                    key: format!("{enemy}_{clip}"),
                    path: format!("enemies/{enemy}/{clip}.png"),
                    frame_width: width,
                    frame_height: height,
                    frames,
                    fps,
                    first_cell: UVec2::ZERO,
                })
        })
        .chain(pack.into_iter().flat_map(|(enemy, frame, clips)| {
            clips
                .iter()
                .map(move |&(clip, frames, fps)| SpriteSheetSpec {
                    key: format!("{enemy}_{clip}"),
                    path: format!("enemies/{enemy}/{clip}.png"),
                    frame_width: frame.x,
                    frame_height: frame.y,
                    frames,
                    fps,
                    first_cell: UVec2::ZERO,
                })
        }))
        .collect()
}
