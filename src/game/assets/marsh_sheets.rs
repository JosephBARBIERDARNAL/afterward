use super::super::{SpriteSheetSpec, UVec2};

/// The character-pack clips used by Lantern Marsh. Source cuts are described
/// in `scripts/cut_enemy_packs.py`; every body keeps the same cell per clip.
pub(super) fn sprites() -> Vec<SpriteSheetSpec> {
    type Clips = &'static [(&'static str, usize, f32)];
    let packs: [(&str, UVec2, Clips); 6] = [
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
            "blind_huntress",
            UVec2::new(178, 48),
            &[
                ("idle", 12, 10.0),
                ("walk", 8, 12.0),
                ("jump", 4, 10.0),
                ("fall", 4, 10.0),
                ("attack", 4, 12.0),
                ("combo", 5, 12.0),
                ("dash_attack", 3, 12.0),
                ("roll", 4, 14.0),
                ("hurt", 1, 8.0),
                ("dead", 10, 10.0),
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
            UVec2::new(102, 76),
            &[
                ("unarmed_idle", 8, 10.0),
                ("draw", 16, 20.0),
                ("idle", 4, 8.0),
                ("walk", 8, 12.0),
                ("attack", 12, 16.0),
                ("thrust", 14, 16.0),
                ("sweep", 13, 16.0),
                ("heavy", 10, 14.0),
                ("guard", 5, 14.0),
                ("counter", 5, 14.0),
                ("roll", 11, 20.0),
                ("hurt", 9, 14.0),
                ("dead", 17, 12.0),
            ],
        ),
        (
            "shadeflit",
            UVec2::new(122, 42),
            &[
                ("idle", 6, 8.0),
                ("walk", 6, 12.0),
                ("attack", 7, 14.0),
                ("hurt", 1, 8.0),
                ("dead", 1, 1.0),
            ],
        ),
        (
            "hooded_warden",
            UVec2::new(52, 54),
            &[
                ("idle", 16, 10.0),
                ("walk", 16, 10.0),
                ("attack", 16, 16.0),
                ("hurt", 1, 8.0),
                ("dead", 1, 1.0),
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
