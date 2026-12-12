use super::super::{SpriteSheetSpec, UVec2};

/// The clips the Glass Dunes' bodies are played from: sheets named
/// `<type>_<clip>`, which is how `set_enemy_animation` finds the clip of an
/// action and how an attack of `enemies/enemy_types.yaml` names the one it
/// plays. All of them are drawn facing right.
pub(super) fn sprites() -> Vec<SpriteSheetSpec> {
    type Clips = &'static [(&'static str, u32, usize, f32)];
    // Chapter 5's four bodies, drawn by the rigs in `art/dunes/` and written
    // out by `art.assets.export_dunes()`, which prints exactly the lines
    // below. As the Quarry's, each is one sheet per clip at the hero's own
    // 68 px to the H, a clip's cell only as wide as that clip needs and
    // every clip of a body the same height.
    //
    // The Heliograph and the Lancer have no `jump` or `fall`: the one floats
    // and the other is not drawn leaving the floor, and `set_enemy_animation`
    // holds their walk on the rare hop. The Burrower's `burrow` and
    // `emerge`, the Heliograph's `summon` and the Lancer's `charge_windup`
    // and `charge` are loaded for the moves they are drawn for, which no
    // attack plays yet.
    let bodies: [(&str, u32, Clips); 4] = [
        (
            "burrower",
            89,
            &[
                ("idle", 138, 48, 24.0),
                ("walk", 142, 32, 24.0),
                ("attack", 154, 16, 24.0),
                ("burrow", 150, 18, 24.0),
                ("emerge", 136, 26, 24.0),
                ("jump", 136, 8, 24.0),
                ("fall", 138, 8, 24.0),
                ("hurt", 136, 6, 24.0),
                ("dead", 140, 28, 24.0),
            ],
        ),
        (
            "scarab",
            65,
            &[
                ("idle", 68, 36, 22.0),
                ("walk", 70, 12, 24.0),
                ("attack", 88, 14, 24.0),
                ("jump", 66, 6, 24.0),
                ("fall", 74, 6, 24.0),
                ("hurt", 76, 6, 24.0),
                ("dead", 88, 22, 24.0),
                ("turn_in", 76, 8, 24.0),
                ("turn_out", 76, 8, 24.0),
            ],
        ),
        (
            "heliograph",
            113,
            &[
                ("idle", 84, 48, 22.0),
                ("walk", 84, 24, 22.0),
                ("attack", 100, 22, 24.0),
                ("summon", 118, 26, 24.0),
                ("hurt", 96, 6, 24.0),
                ("dead", 148, 32, 24.0),
            ],
        ),
        (
            "lancer",
            109,
            &[
                ("idle", 230, 48, 24.0),
                ("walk", 230, 32, 24.0),
                ("attack", 322, 30, 24.0),
                ("charge_windup", 236, 18, 24.0),
                ("charge", 236, 12, 24.0),
                ("hurt", 230, 6, 24.0),
                ("dead", 250, 40, 24.0),
            ],
        ),
    ];
    bodies
        .iter()
        .flat_map(|&(enemy, height, clips)| {
            ["", "amethyst_"].into_iter().flat_map(move |palette| {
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
        .chain(boss())
        .chain(
            [("amethyst_shard", 24, 12), ("amethyst_shard_burst", 28, 8)].map(
                |(key, size, frames)| SpriteSheetSpec {
                    key: key.to_owned(),
                    path: format!("effects/dunes/{key}.png"),
                    frame_width: size,
                    frame_height: size,
                    frames,
                    fps: 24.0,
                    first_cell: UVec2::ZERO,
                },
            ),
        )
        .collect()
}

/// The chapter's boss, the Glass Serpent, from `art/dunes/boss_serpent.py`,
/// written out by `art.assets.export_dunes_boss()`, which prints exactly the
/// lines below. Every cell is centred on the reared S's base rather than on
/// the rig's cell, so a clip reaching far in front of it is padded with
/// empty columns behind; a clip too long for one row wraps onto the next, as
/// `atlas_layout` reads it. It has no `hurt` — every path that sets a flinch
/// skips a boss — and no jump or fall, since it never leaves the floor.
/// `buff` is the phase turn, and `enemies/enemy_types.yaml` names `strike`,
/// `sweep`, `spit` and `dive` on its attacks.
fn boss() -> Vec<SpriteSheetSpec> {
    const HEIGHT: u32 = 339;
    [
        ("idle", 386, 64, 20.0),
        ("walk", 354, 32, 20.0),
        ("strike", 686, 28, 20.0),
        ("sweep", 766, 26, 20.0),
        ("spit", 488, 24, 20.0),
        ("dive", 466, 40, 20.0),
        ("buff", 354, 26, 20.0),
        ("dead", 658, 40, 20.0),
    ]
    .map(|(clip, width, frames, fps)| SpriteSheetSpec {
        key: format!("glass_serpent_{clip}"),
        path: format!("enemies/glass_serpent/{clip}.png"),
        frame_width: width,
        frame_height: HEIGHT,
        frames,
        fps,
        first_cell: UVec2::ZERO,
    })
    .into()
}
