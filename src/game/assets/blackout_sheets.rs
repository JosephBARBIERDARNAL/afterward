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
    .chain(
        [
            ("heard", UVec2::splat(40), 8, 16.0),
            ("lost", UVec2::splat(28), 10, 10.0),
            ("gust", UVec2::new(96, 32), 8, 20.0),
            ("flare", UVec2::splat(16), 6, 12.0),
            ("flare_burst", UVec2::splat(64), 8, 16.0),
        ]
        .map(|(name, size, frames, fps)| SpriteSheetSpec {
            key: format!("chapter_seven_{name}"),
            path: format!("effects/chapter_seven/{name}.png"),
            frame_width: size.x,
            frame_height: size.y,
            frames,
            fps,
            first_cell: UVec2::ZERO,
        }),
    )
}
