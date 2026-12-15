use super::super::{SpriteSheetSpec, UVec2};

/// Chapter 9's glass enemies and their effects. The frame counts and rates
/// are authored in `art/mirror/enemies/`; a stronger (`silvered_`) form
/// plays the same poses in mirror glass.
pub(super) fn sprites() -> impl Iterator<Item = SpriteSheetSpec> {
    let common = [
        ("walk", 12, 16.0),
        ("fall", 6, 12.0),
        ("hurt", 6, 24.0),
        ("dead", 16, 24.0),
    ];
    [
        (
            "glint",
            [
                ("idle", 24, 12.0),
                ("attack", 14, 24.0),
                ("pounce", 16, 24.0),
                ("jump", 8, 24.0),
            ]
            .as_slice(),
        ),
        (
            "lensbearer",
            [
                ("idle", 24, 12.0),
                ("attack", 22, 24.0),
                ("blink", 18, 24.0),
            ]
            .as_slice(),
        ),
        (
            "quickmere",
            [("idle", 24, 12.0), ("attack", 16, 24.0)].as_slice(),
        ),
        (
            "framewarden",
            [
                ("idle", 24, 12.0),
                ("attack", 24, 24.0),
                ("guard", 8, 24.0),
                ("counter", 10, 24.0),
            ]
            .as_slice(),
        ),
    ]
    .into_iter()
    .flat_map(move |(enemy, clips)| {
        clips
            .iter()
            .copied()
            .chain(common)
            .flat_map(move |(clip, frames, fps)| {
                ["", "silvered_"]
                    .into_iter()
                    .map(move |prefix| SpriteSheetSpec {
                        key: format!("{prefix}{enemy}_{clip}"),
                        path: format!("enemies/{prefix}{enemy}/{clip}.png"),
                        frame_width: 144,
                        frame_height: 104,
                        frames,
                        fps,
                        first_cell: UVec2::ZERO,
                    })
            })
    })
    .chain(
        [
            ("shard", 16, 16, 6, 18.0),
            ("shard_burst", 16, 16, 8, 24.0),
            ("ripple", 28, 20, 12, 24.0),
            ("rift", 32, 40, 12, 24.0),
        ]
        .into_iter()
        .map(
            |(effect, frame_width, frame_height, frames, fps)| SpriteSheetSpec {
                key: format!("mirror_{effect}"),
                path: format!("effects/mirror/{effect}.png"),
                frame_width,
                frame_height,
                frames,
                fps,
                first_cell: UVec2::ZERO,
            },
        ),
    )
}
