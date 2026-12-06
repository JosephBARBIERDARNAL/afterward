use super::super::{SpriteSheetSpec, UVec2};

/// The clips Lantern Marsh's bodies are played from. The warden is rigged in
/// `scripts/marsh_concepts/` and exported by its `export.py`, which prints
/// these lines; the rest are still pack cuts described in
/// `scripts/cut_enemy_packs.py`. Every body keeps the same cell per clip.
pub(super) fn sprites() -> Vec<SpriteSheetSpec> {
    type Clips = &'static [(&'static str, usize, f32)];
    let packs: [(&str, UVec2, Clips); 4] = [
        (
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
        ),
        (
            "crimson_duelist",
            UVec2::new(92, 35),
            &[
                ("unarmed_idle", 8, 10.0),
                ("idle", 5, 10.0),
                ("walk", 8, 12.0),
                ("attack", 21, 16.0),
                ("guard", 5, 14.0),
                ("counter", 5, 14.0),
                ("hurt", 9, 14.0),
                ("dead", 7, 12.0),
            ],
        ),
        (
            "jade_swordsman",
            UVec2::new(166, 89),
            &[
                ("unarmed_idle", 48, 24.0),
                ("draw", 18, 24.0),
                ("idle", 48, 24.0),
                ("walk", 32, 24.0),
                ("attack", 14, 24.0),
                ("thrust", 16, 24.0),
                ("sweep", 16, 24.0),
                ("heavy", 16, 24.0),
                ("roll", 12, 24.0),
                ("hurt", 6, 24.0),
                ("dead", 24, 24.0),
            ],
        ),
        (
            "hooded_warden",
            UVec2::new(58, 69),
            &[
                ("idle", 48, 24.0),
                ("walk", 32, 24.0),
                ("attack", 24, 24.0),
                ("hurt", 6, 24.0),
                ("dead", 24, 24.0),
            ],
        ),
    ];
    packs
        .into_iter()
        .flat_map(|(enemy, frame, clips)| {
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
        })
        .collect()
}
