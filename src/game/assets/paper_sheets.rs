use super::super::{SpriteSheetSpec, UVec2};

/// The clips Chapter 6's paper bodies are played from: sheets named
/// `<type>_<clip>`, which is how `set_enemy_animation` finds the clip of an
/// action and how an attack of `enemies/enemy_types.yaml` names the one it
/// plays. All of them are drawn facing right.
pub(super) fn sprites() -> Vec<SpriteSheetSpec> {
    type Clips = &'static [(&'static str, u32, usize, f32)];
    // Drawn by the rigs in `art/paper/` and written out by
    // `art.assets.export_paper()`, which prints exactly the lines below: one
    // sheet per clip at the hero's own 68 px to the H, a clip's cell only as
    // wide as that clip needs and every clip of a body the same height. None
    // has a `jump` or `fall`: `set_enemy_animation` holds the walk on a hop.
    let bodies: [(&str, u32, Clips); 3] = [
        (
            "inkclaw",
            68,
            &[
                ("idle", 134, 40, 20.0),
                ("walk", 134, 16, 24.0),
                ("attack", 208, 26, 24.0),
                ("hurt", 142, 6, 24.0),
                ("dead", 160, 30, 24.0),
                ("fold", 220, 25, 30.0),
                // Paced by the game, over its type's `fold`.
                ("edge", 134, 7, 24.0),
            ],
        ),
        (
            "scribe",
            130,
            &[
                ("idle", 136, 40, 24.0),
                ("walk", 116, 32, 24.0),
                ("attack", 152, 36, 24.0),
                ("redraw", 140, 24, 24.0),
                ("hurt", 116, 6, 24.0),
                ("dead", 200, 40, 24.0),
                ("fold", 216, 25, 30.0),
            ],
        ),
        (
            "inkwing",
            142,
            &[
                ("idle", 108, 40, 24.0),
                ("walk", 112, 16, 24.0),
                ("attack", 104, 13, 24.0),
                ("dive", 140, 6, 24.0),
                ("glide", 106, 24, 24.0),
                ("hurt", 106, 6, 24.0),
                ("dead", 130, 34, 24.0),
                ("fold", 152, 25, 30.0),
            ],
        ),
    ];
    bodies
        .iter()
        .flat_map(|&(enemy, height, clips)| {
            ["", "vermilion_"].into_iter().flat_map(move |palette| {
                clips
                    .iter()
                    .map(move |&(clip, width, frames, fps)| SpriteSheetSpec {
                        key: format!("{palette}{enemy}_{clip}"),
                        path: format!("enemies/{palette}{enemy}/{clip}.png"),
                        frame_width: width,
                        frame_height: height,
                        frames,
                        fps,
                        first_cell: UVec2::ZERO,
                    })
            })
        })
        .chain(
            [
                ("ink_shot", 32, 32, 8),
                ("ink_splat", 64, 64, 9),
                ("ink_pool", 112, 20, 10),
            ]
            .map(
                |(effect, frame_width, frame_height, frames)| SpriteSheetSpec {
                    key: format!("paper_{effect}"),
                    path: format!("effects/paper/{effect}.png"),
                    frame_width,
                    frame_height,
                    frames,
                    fps: 24.0,
                    first_cell: UVec2::ZERO,
                },
            ),
        )
        .collect()
}
