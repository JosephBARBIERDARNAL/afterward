use super::super::{SpriteSheetSpec, UVec2};

pub(super) fn sprites() -> Vec<SpriteSheetSpec> {
    // The Black Knight's clips, cut out of the pack's atlas by
    // `scripts/slice_black_knight.py` into one strip each: its name, its
    // frames, and the pace it plays at. Each is the sheet `black_knight_<clip>`,
    // which is how `set_enemy_animation` finds the clip of an action and how
    // an attack of `enemies/enemy_types.yaml` names the one it plays. An
    // attack's clip is not played at this pace until its strike has landed:
    // the frames before its `strike_frame` are spread over its wind-up. The
    // roll is spread over its own length the same way.
    [
        ("unarmed_idle", 6, 8.0),
        ("draw", 18, 18.0),
        ("idle", 6, 8.0),
        ("walk", 12, 14.0),
        ("jump", 7, 12.0),
        ("fall", 6, 10.0),
        ("land", 6, 14.0),
        ("combo", 21, 16.0),
        ("lunge", 13, 16.0),
        ("guard", 6, 12.0),
        ("counter", 15, 16.0),
        ("guard_miss", 3, 10.0),
        ("roll", 12, 20.0),
        ("buff", 12, 14.0),
        ("hurt", 5, 14.0),
        ("dead", 9, 10.0),
    ]
    .map(|(clip, frames, fps)| SpriteSheetSpec {
        key: format!("black_knight_{clip}"),
        path: format!("enemies/black_knight/{clip}.png"),
        frame_width: 150,
        frame_height: 62,
        frames,
        fps,
        first_cell: UVec2::ZERO,
    })
    .into_iter()
    .chain(foreman())
    .chain(drowned_bell())
    .collect()
}

/// The Foreman's clips, drawn the way the hero's are: posed on the rig in
/// `art/foreman/d_rig.py`, keyed in `d_moves.py` and written out
/// by `art.assets.export_foreman()`, which prints exactly the lines below. Each is
/// the sheet `foreman_<clip>`, a row of 224 px cells with the body standing
/// on the middle of each. `combat::set_enemy_animation` asks for `idle`,
/// `walk`, `jump`, `fall`, `land`, `dead` and `buff` by those names — not
/// `hurt`, since every path that sets a flinch skips a boss — and
/// `enemies/enemy_types.yaml` names `ram`, `pull`, `volley` and `discharge`
/// on its attacks;
/// the frames before an attack's `strike_frame` are spread over its wind-up,
/// so the blow lands on the frame it is drawn landing on.
fn foreman() -> Vec<SpriteSheetSpec> {
    [
        ("idle", 24, 12.0),
        ("walk", 16, 14.0),
        ("ram", 18, 24.0),
        ("volley", 14, 24.0),
        ("discharge", 17, 24.0),
        ("jump", 12, 20.0),
        ("fall", 6, 14.0),
        ("buff", 14, 20.0),
        ("dead", 24, 14.0),
    ]
    .map(|(clip, frames, fps)| SpriteSheetSpec {
        key: format!("foreman_{clip}"),
        path: format!("enemies/foreman/{clip}.png"),
        frame_width: 224,
        frame_height: 224,
        frames,
        fps,
        first_cell: UVec2::ZERO,
    })
    .into()
}

/// The Drowned Bell's clips, posed on the rig in `art/marsh/drowned_bell.py`
/// and written out by `art.assets.export_drowned_bell()`, which prints exactly
/// the lines below. Each is the sheet `drowned_bell_<clip>`, a row of 296 px
/// cells with the bell standing on the middle of each. It has no `hurt`,
/// `jump` or `fall`: a boss is never flinched, and it never leaves the floor.
/// `enemies/enemy_types.yaml` names `fling`, `sweep` and `toll` on its
/// attacks.
fn drowned_bell() -> Vec<SpriteSheetSpec> {
    [
        ("idle", 44, 12.0),
        ("walk", 16, 12.0),
        ("fling", 18, 24.0),
        ("toll", 22, 24.0),
        ("sweep", 20, 24.0),
        ("dead", 30, 14.0),
    ]
    .map(|(clip, frames, fps)| SpriteSheetSpec {
        key: format!("drowned_bell_{clip}"),
        path: format!("enemies/drowned_bell/{clip}.png"),
        frame_width: 296,
        frame_height: 255,
        frames,
        fps,
        first_cell: UVec2::ZERO,
    })
    .into()
}
