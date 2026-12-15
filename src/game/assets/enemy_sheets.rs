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
        // The ring of a marker at the screen's edge (`enemy_markers.rs`):
        // frame 0 is the plain ring, frame 1 the one an armored body wears
        // (art/ui/enemy_marker.typ). Neither is played, so the rate is idle.
        SpriteSheetSpec {
            key: "enemy_marker".into(),
            path: "ui/enemy_marker.png".into(),
            frame_width: 27,
            frame_height: 27,
            frames: 2,
            fps: 1.0,
            first_cell: UVec2::ZERO,
        },
        // The arrowhead on that ring's rim, pointing right before the marker
        // turns it (art/ui/enemy_pointer.typ).
        SpriteSheetSpec {
            key: "enemy_pointer".into(),
            path: "ui/enemy_pointer.png".into(),
            frame_width: 11,
            frame_height: 11,
            frames: 1,
            fps: 1.0,
            first_cell: UVec2::ZERO,
        },
    ];
    // The chapter 1 robots, drawn by the rigs in `art/robots/`
    // (`cutter.py`, `riveter.py`, `hauler.py`, `welder.py`) and written out by
    // `art.assets.export_robots()`, which prints exactly the lines below. Each is one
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
                ("attack", 142, 10, 24.0),
                ("lunge", 156, 12, 24.0),
                ("jump", 90, 4, 16.0),
                ("fall", 98, 4, 16.0),
                ("hurt", 96, 5, 24.0),
                ("dead", 16, 8, 24.0),
            ]
            .as_slice(),
        ),
        (
            "rifle_unit",
            77,
            [
                ("idle", 80, 24, 12.0),
                ("walk", 80, 16, 20.0),
                ("attack", 88, 12, 24.0),
                ("hurt", 80, 5, 24.0),
                ("dead", 20, 8, 24.0),
            ]
            .as_slice(),
        ),
        (
            "heavy_unit",
            78,
            [
                ("idle", 86, 24, 12.0),
                ("walk", 88, 16, 12.0),
                ("attack", 88, 16, 24.0),
                ("hurt", 86, 5, 24.0),
                ("dead", 20, 8, 24.0),
            ]
            .as_slice(),
        ),
        (
            "welder_unit",
            67,
            [
                ("idle", 104, 24, 12.0),
                ("walk", 104, 16, 12.0),
                ("attack", 112, 16, 24.0),
                ("hurt", 104, 5, 24.0),
                ("dead", 16, 8, 24.0),
            ]
            .as_slice(),
        ),
    ];
    // The training targets (`training.rs`), drawn by `art/robots/
    // sparring_post.py` and `hanged_hull.py` and written out by
    // `art.assets.export_training()`, which prints the lines below: one
    // sheet per clip, as the robots', and the hull's chain link.
    let targets = [
        (
            "sparring_post",
            108,
            [
                ("idle", 56, 24, 12.0),
                ("hurt", 68, 6, 24.0),
                ("hurt_heavy", 94, 10, 24.0),
                ("hurt_up", 60, 8, 24.0),
                ("hurt_crit", 94, 10, 24.0),
            ]
            .as_slice(),
        ),
        (
            "hanged_hull",
            75,
            [
                ("idle", 48, 24, 12.0),
                ("spin", 52, 8, 16.0),
                ("hurt", 52, 3, 24.0),
                ("rattle", 48, 8, 24.0),
            ]
            .as_slice(),
        ),
    ];
    sheets.extend(targets.into_iter().flat_map(|(target, height, clips)| {
        clips
            .iter()
            .map(move |&(clip, width, frames, fps)| SpriteSheetSpec {
                key: format!("{target}_{clip}"),
                path: format!("enemies/{target}/{clip}.png"),
                frame_width: width,
                frame_height: height,
                frames,
                fps,
                first_cell: UVec2::ZERO,
            })
    }));
    sheets.push(SpriteSheetSpec {
        key: "hanged_hull_chain".into(),
        path: "enemies/hanged_hull/chain.png".into(),
        frame_width: 10,
        frame_height: 12,
        frames: 1,
        fps: 1.0,
        first_cell: UVec2::ZERO,
    });
    // What each robot breaks into as it dies, one piece a square cell, cut
    // out of its body by the same export: (robot, cell, pieces).
    let pieces = [
        ("blade_unit", 32, 14),
        ("rifle_unit", 34, 12),
        ("heavy_unit", 32, 15),
        ("welder_unit", 32, 15),
    ];
    sheets.extend(pieces.into_iter().flat_map(|(robot, side, count)| {
        ["", "dark_"].map(|variant| SpriteSheetSpec {
            key: format!("{variant}{robot}_pieces"),
            path: format!("enemies/{variant}{robot}/pieces.png"),
            frame_width: side,
            frame_height: side,
            frames: count,
            fps: 1.0,
            first_cell: UVec2::ZERO,
        })
    }));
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
