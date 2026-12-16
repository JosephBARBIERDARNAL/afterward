use super::super::{SpriteSheetSpec, UVec2};

/// The clips the Cobalt Quarry's golems are played from: sheets named
/// `<type>_<clip>`, which is how `set_enemy_animation` finds the clip of an
/// action and how an attack of `enemies/enemy_types.yaml` names the one it
/// plays. All of them are drawn facing right.
pub(super) fn sprites() -> Vec<SpriteSheetSpec> {
    type Clips = &'static [(&'static str, u32, usize, f32)];
    // Chapter 4's four bodies, drawn by the rigs in
    // `art/quarry/` and written out by `art.assets.export_quarry()`,
    // which prints exactly the lines below. Each is one sheet per clip, a
    // row of cells with the body standing on the middle of each, at the
    // hero's own 68 px to the H. A clip's cell is only as wide as that clip
    // needs — the Knapper's death throws it a body's length forward while
    // its hurt keeps to 82 px — but every clip of a body is the same
    // height, because the game reads a type's padding off its idle sheet
    // when it spawns and never looks again.
    //
    // Only the two bodies that leave the floor carry `jump` and `fall`: the
    // Anvil is too heavy to jump and the Geode keeps its distance instead.
    let golems: [(&str, u32, Clips); 4] = [
        (
            "knapper",
            90,
            &[
                ("idle", 86, 48, 24.0),
                ("walk", 86, 32, 24.0),
                ("attack", 104, 18, 24.0),
                ("jump", 92, 8, 24.0),
                ("fall", 92, 8, 24.0),
                ("hurt", 82, 6, 24.0),
                ("dead", 110, 26, 24.0),
            ],
        ),
        (
            "anvil",
            107,
            &[
                ("idle", 96, 60, 24.0),
                ("walk", 96, 40, 24.0),
                ("attack", 136, 26, 24.0),
                ("hurt", 90, 6, 24.0),
                ("dead", 112, 32, 24.0),
            ],
        ),
        (
            "geode",
            86,
            &[
                ("idle", 56, 56, 24.0),
                ("walk", 60, 36, 24.0),
                ("attack", 104, 22, 24.0),
                ("hurt", 64, 6, 24.0),
                ("dead", 60, 30, 24.0),
            ],
        ),
        (
            "splinter",
            59,
            &[
                ("idle", 58, 32, 24.0),
                ("walk", 62, 24, 24.0),
                ("attack", 74, 14, 24.0),
                ("jump", 60, 6, 24.0),
                ("fall", 60, 6, 24.0),
                ("hurt", 56, 5, 24.0),
                ("dead", 88, 20, 24.0),
                ("turn_in", 58, 8, 24.0),
                ("turn_out", 66, 8, 24.0),
            ],
        ),
    ];
    // The chapter's boss, from `art/quarry/e_lode.py`. It has
    // no `hurt` — every path that sets a flinch skips a boss — and no jump
    // or fall, since it never leaves the floor. `buff` is the phase turn,
    // and `enemies/enemy_types.yaml` names `sweep`, `quake` and `shards` on
    // its attacks.
    let boss: (&str, u32, Clips) = (
        "lode",
        173,
        &[
            ("idle", 208, 36, 16.0),
            ("walk", 210, 20, 14.0),
            ("sweep", 232, 20, 24.0),
            ("quake", 220, 22, 24.0),
            ("shards", 204, 18, 24.0),
            ("buff", 208, 16, 20.0),
            ("dead", 222, 30, 14.0),
        ],
    );
    // Each of the four is cut twice: once in the chapter's cobalt and once
    // in the golem pack's Orange, which is what its stronger type wears.
    // Same rig, same clips, same frames — `art.assets.export_quarry()` writes both
    // off one body, so the sizes below hold for either.
    let veins = ["", "ember_"];
    golems
        .iter()
        .flat_map(move |&(enemy, height, clips)| {
            veins.into_iter().flat_map(move |vein| {
                clips
                    .iter()
                    .map(move |&(clip, width, frames, fps)| SpriteSheetSpec {
                        key: format!("{vein}{enemy}_{clip}"),
                        path: format!("enemies/{vein}{enemy}/{clip}.png"),
                        frame_width: width,
                        frame_height: height,
                        frames,
                        fps,
                        first_cell: UVec2::ZERO,
                    })
            })
        })
        .chain(
            boss.2
                .iter()
                .map(move |&(clip, width, frames, fps)| SpriteSheetSpec {
                    key: format!("{}_{clip}", boss.0),
                    path: format!("enemies/{}/{clip}.png", boss.0),
                    frame_width: width,
                    frame_height: boss.1,
                    frames,
                    fps,
                    first_cell: UVec2::ZERO,
                }),
        )
        // What the Geode throws, and what is left of it where it lands,
        // cut from the same crystal as the bodies by the same export. A
        // chapter that borrows another chapter's bolt reads as a chapter
        // that borrowed one.
        .chain(
            [
                (
                    "quarry_shard",
                    "effects/quarry/quarry_shard.png",
                    24,
                    24,
                    12,
                ),
                (
                    "quarry_shard_burst",
                    "effects/quarry/quarry_shard_burst.png",
                    28,
                    28,
                    8,
                ),
                ("ember_shard", "effects/quarry/ember_shard.png", 24, 24, 12),
                (
                    "ember_shard_burst",
                    "effects/quarry/ember_shard_burst.png",
                    28,
                    28,
                    8,
                ),
                // The Knapper's shrapnel, and what the Anvil's slam shakes
                // loose: grit trickling onto the spot, the block, its break.
                (
                    "quarry_shrapnel",
                    "effects/quarry/quarry_shrapnel.png",
                    20,
                    20,
                    8,
                ),
                (
                    "ember_shrapnel",
                    "effects/quarry/ember_shrapnel.png",
                    20,
                    20,
                    8,
                ),
                ("quarry_rock", "effects/quarry/quarry_rock.png", 28, 28, 8),
                (
                    "quarry_rock_burst",
                    "effects/quarry/quarry_rock_burst.png",
                    40,
                    28,
                    8,
                ),
                (
                    "quarry_rock_mark",
                    "effects/quarry/quarry_rock_mark.png",
                    24,
                    64,
                    12,
                ),
                // An ember golem's fuse, sized by the game to its blast.
                ("ember_fuse", "effects/quarry/ember_fuse.png", 64, 64, 16),
            ]
            .map(|(key, path, width, height, frames)| SpriteSheetSpec {
                key: key.to_owned(),
                path: path.to_owned(),
                frame_width: width,
                frame_height: height,
                frames,
                fps: 24.0,
                first_cell: UVec2::ZERO,
            }),
        )
        .collect()
}
