use super::super::{SpriteSheetSpec, UVec2};

pub(super) fn sprites() -> impl Iterator<Item = SpriteSheetSpec> {
    // These frame counts, rates and the common foot anchor are authored in
    // art/bloom/enemies/. An elder plays the same poses in its own palette.
    let common = [
        ("walk", 12, 16.0),
        ("fall", 6, 12.0),
        ("hurt", 6, 24.0),
        ("dead", 16, 24.0),
    ];
    [
        (
            "ash_hare",
            [
                ("idle", 30, 12.0),
                ("attack", 16, 24.0),
                ("pounce", 16, 24.0),
                ("jump", 8, 24.0),
            ]
            .as_slice(),
        ),
        (
            "ash_censer",
            [("idle", 28, 12.0), ("attack", 26, 24.0)].as_slice(),
        ),
        (
            "shrineback",
            [
                ("idle", 40, 15.0),
                ("tuck", 10, 24.0),
                ("roll", 8, 24.0),
                ("uncurl", 8, 24.0),
            ]
            .as_slice(),
        ),
        (
            "gravebough",
            [
                ("idle", 36, 12.0),
                ("attack", 25, 24.0),
                ("climb", 14, 24.0),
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
                ["", "elder_"]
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
            ("seed", 16, 16, 6, 18.0),
            ("seed_burst", 16, 16, 8, 24.0),
            ("root_wave", 28, 20, 12, 24.0),
            ("smoke", 64, 40, 12, 10.0),
            ("hourglass", 12, 16, 9, 12.0),
            ("ripen", 48, 48, 12, 24.0),
            ("roots", 16, 20, 16, 12.0),
        ]
        .into_iter()
        .map(
            |(effect, frame_width, frame_height, frames, fps)| SpriteSheetSpec {
                key: format!("bloom_{effect}"),
                path: format!("effects/bloom/{effect}.png"),
                frame_width,
                frame_height,
                frames,
                fps,
                first_cell: UVec2::ZERO,
            },
        ),
    )
}
