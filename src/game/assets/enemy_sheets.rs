use super::super::{SpriteSheetSpec, UVec2};

pub(super) fn sprites() -> Vec<SpriteSheetSpec> {
    let mut sheets = vec![
        // The shield above a metal enemy's health bar: frame 0 holds while it
        // is up, frames 1-5 are the break (art/ui/enemy_shield.typ).
        SpriteSheetSpec {
            key: "enemy_shield".into(),
            path: "ui/enemy_shield.png".into(),
            frame_width: 21,
            frame_height: 16,
            frames: 6,
            fps: 30.0,
            first_cell: UVec2::ZERO,
        },
    ];
    // The chapter 1 robots, drawn by the rigs in `scripts/robot_concepts/`
    // (`cutter.py`, `riveter.py`, `hauler.py`) and written out by
    // `just robot-export`, which prints exactly the lines below. Each is one
    // sheet per clip named `<type>_<clip>`, a row of cells with the body
    // standing on the middle of each, at the hero's own 68 px to the H. A
    // clip's cell is only as wide as that clip needs, but every clip of a
    // robot is the same height, because the game reads a type's padding off
    // its idle sheet when it spawns. The dark robots are the same bodies
    // recoloured, so they share their ordinary robot's cells.
    let robots = [
        (
            "blade_unit",
            65,
            [
                ("idle", 96, 24, 12.0),
                ("walk", 102, 12, 20.0),
                ("attack", 138, 10, 24.0),
                ("lunge", 150, 12, 24.0),
                ("jump", 90, 4, 16.0),
                ("fall", 98, 4, 16.0),
                ("hurt", 96, 5, 24.0),
                ("dead", 136, 16, 20.0),
            ]
            .as_slice(),
        ),
        (
            "rifle_unit",
            78,
            [
                ("idle", 80, 24, 12.0),
                ("walk", 80, 16, 20.0),
                ("attack", 82, 12, 24.0),
                ("hurt", 80, 5, 24.0),
                ("dead", 86, 16, 20.0),
            ]
            .as_slice(),
        ),
        (
            "heavy_unit",
            74,
            [
                ("idle", 86, 24, 12.0),
                ("walk", 86, 16, 12.0),
                ("attack", 90, 16, 24.0),
                ("hurt", 86, 5, 24.0),
                ("dead", 90, 18, 18.0),
            ]
            .as_slice(),
        ),
    ];
    sheets.extend(robots.into_iter().flat_map(|(robot, height, clips)| {
        ["", "dark_"].into_iter().flat_map(move |variant| {
            clips
                .iter()
                .map(move |&(clip, width, frames, fps)| SpriteSheetSpec {
                    key: format!("{variant}{robot}_{clip}"),
                    path: format!("enemies/{variant}{robot}/{clip}.png"),
                    frame_width: width,
                    frame_height: height,
                    frames,
                    fps,
                    first_cell: UVec2::ZERO,
                })
        })
    }));
    sheets
}
