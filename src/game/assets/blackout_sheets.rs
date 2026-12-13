use super::super::{SpriteSheetSpec, UVec2};

pub(super) fn sprites() -> impl Iterator<Item = SpriteSheetSpec> {
    [
        ("coilback", 32),
        ("puffskull", 20),
        ("splitjaw", 29),
        ("bellows_snail", 28),
    ]
    .into_iter()
    .flat_map(|(enemy, idle_frames)| {
        [
            ("idle", idle_frames, 10.0),
            ("walk", 12, 16.0),
            ("attack", 24, 24.0),
            ("hurt", 6, 24.0),
            ("dead", 12, 24.0),
        ]
        .into_iter()
        .flat_map(move |(clip, frames, fps)| {
            ["", "greater_"]
                .into_iter()
                .map(move |prefix| SpriteSheetSpec {
                    key: format!("{prefix}{enemy}_{clip}"),
                    path: format!("enemies/{enemy}/{clip}.png"),
                    frame_width: 96,
                    frame_height: 64,
                    frames,
                    fps,
                    first_cell: UVec2::ZERO,
                })
        })
    })
    .chain([SpriteSheetSpec {
        key: "pressure_pellet".into(),
        path: "effects/chapter_seven/pressure_pellet.png".into(),
        frame_width: 16,
        frame_height: 16,
        frames: 6,
        fps: 12.0,
        first_cell: UVec2::ZERO,
    }])
}
