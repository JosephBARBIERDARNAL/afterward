use super::super::{SpriteSheetSpec, UVec2};

/// The monsters: sheets named `<type>_<clip>`, which is how
/// `set_enemy_animation` finds the clip of an action and how an attack of
/// `enemies/enemy_types.yaml` names the one it plays. All of them are drawn
/// facing right.
pub(super) fn sprites() -> Vec<SpriteSheetSpec> {
    // The four monsters of chapter 2 and up, drawn by the rigs in
    // `scripts/monster_concepts/` and written out by `just monster-export`,
    // which prints exactly the lines below. Each is one sheet per clip, a
    // row of cells with the body standing on the middle of each, at the
    // hero's own 68 px to the H. A clip's cell is only as wide as that clip
    // needs — the sprite is anchored on the middle of its frame, so the
    // abomination's lash may have 348 px to reach across while its idle
    // keeps to 130 — but every clip of a monster is the same height, because
    // the game reads a type's padding off its idle sheet when it spawns and
    // never looks again.
    let drawn = [
        (
            "abomination",
            102,
            [
                ("idle", 130, 32, 12.0),
                ("walk", 174, 12, 16.0),
                ("attack", 348, 28, 20.0),
                ("hurt", 130, 6, 24.0),
                ("dead", 170, 24, 18.0),
            ]
            .as_slice(),
        ),
        (
            "mage",
            74,
            [
                ("idle", 48, 48, 24.0),
                ("walk", 54, 32, 24.0),
                // One cast for each attack: the pillar is summoned overhead
                // and dragged down at the floor, the wisp is shoved out.
                ("summon", 58, 25, 24.0),
                ("throw", 68, 23, 24.0),
                ("hurt", 48, 6, 24.0),
                ("dead", 64, 20, 24.0),
            ]
            .as_slice(),
        ),
        (
            "catto",
            34,
            [
                ("idle", 74, 32, 12.0),
                // A gallop: at 4 H a second, that is how an animal this
                // size moves. Its pace keeps a planted paw near the speed
                // the floor goes by.
                ("walk", 80, 12, 36.0),
                ("attack", 78, 16, 24.0),
                // The leap it opens with, and the air it spends. The wind-up
                // is all `pounce` is: `update_enemy_ai` throws it into
                // `jump` the instant the telegraph ends.
                ("pounce", 74, 10, 24.0),
                ("jump", 86, 8, 24.0),
                ("fall", 86, 6, 18.0),
                ("hurt", 74, 6, 24.0),
                ("dead", 88, 24, 24.0),
            ]
            .as_slice(),
        ),
        (
            "mad_ghost",
            93,
            [
                ("idle", 56, 32, 16.0),
                ("walk", 74, 20, 16.0),
                ("attack", 110, 24, 24.0),
                // The blink's wind-up twists it into threads; the frames
                // after its last are it winding back together where it lands.
                ("blink", 56, 20, 24.0),
                ("hurt", 52, 6, 24.0),
                ("dead", 76, 24, 20.0),
            ]
            .as_slice(),
        ),
    ]
    .into_iter()
    .flat_map(|(monster, height, clips)| {
        clips
            .iter()
            .map(move |&(clip, width, frames, fps)| SpriteSheetSpec {
                key: format!("{monster}_{clip}"),
                path: format!("enemies/{monster}/{clip}.png"),
                frame_width: width,
                frame_height: height,
                frames,
                fps,
                first_cell: UVec2::ZERO,
            })
    });
    // The horror pack (`enemies/horror/`, its ReadMe beside them) ships one
    // row of frames per monster, every clip after the other: each clip here
    // is its name, the cell it starts on, its frames and its pace. Only the
    // three recoloured palettes are still read off it — the black monsters
    // above replaced the pack's own, and `scripts/recolour_monsters.py`
    // swaps two flat colours, which a drawn body with a ramp has not got.
    let horror = [
        (
            "abomination",
            UVec2::new(176, 48),
            [
                ("idle", 0, 4, 6.0),
                ("walk", 4, 4, 7.0),
                ("attack", 8, 10, 12.0),
                ("hurt", 18, 2, 10.0),
                ("dead", 20, 9, 10.0),
            ],
        ),
        (
            "mage",
            UVec2::new(112, 48),
            [
                ("idle", 0, 4, 6.0),
                ("walk", 4, 4, 7.0),
                ("attack", 8, 10, 12.0),
                ("hurt", 18, 2, 10.0),
                ("dead", 20, 9, 10.0),
            ],
        ),
        (
            "catto",
            UVec2::new(48, 32),
            [
                ("idle", 14, 4, 5.0),
                ("walk", 3, 4, 10.0),
                ("attack", 18, 6, 12.0),
                ("hurt", 24, 2, 10.0),
                ("dead", 26, 9, 10.0),
            ],
        ),
        // Its attack is three of the pack's clips on end: the claws drawn,
        // the slash, the claws put away.
        (
            "mad_ghost",
            UVec2::new(64, 64),
            [
                ("idle", 0, 4, 6.0),
                ("walk", 4, 4, 8.0),
                ("attack", 8, 12, 12.0),
                ("hurt", 20, 2, 10.0),
                ("dead", 22, 9, 10.0),
            ],
        ),
    ]
    .into_iter()
    .flat_map(|(monster, frame, clips)| {
        // Each is drawn three times over, in the palettes
        // scripts/recolour_monsters.py writes beside the pack's own sheets:
        // the types `<monster>_rust`, `<monster>_gold` and
        // `<monster>_purple`.
        [
            ("_rust", "rust/"),
            ("_gold", "gold/"),
            ("_purple", "purple/"),
        ]
        .into_iter()
        .flat_map(move |(suffix, folder)| {
            clips
                .into_iter()
                .map(move |(clip, first, frames, fps)| SpriteSheetSpec {
                    key: format!("{monster}{suffix}_{clip}"),
                    path: format!("enemies/horror/{folder}{monster}.png"),
                    frame_width: frame.x,
                    frame_height: frame.y,
                    frames,
                    fps,
                    first_cell: UVec2::new(first, 0),
                })
        })
    });
    // The eye beast (`enemies/eye_beast/`) ships one image per frame, looking
    // left: each clip is those frames mirrored and laid in a row, the body's
    // widened by 13 px on the left so the eye sits in the middle. `shot` is
    // the void ball it fires.
    let eye_beast = [
        ("idle", 73, 20, 10.0),
        ("walk", 73, 13, 12.0),
        ("attack", 73, 13, 12.0),
        ("hurt", 73, 4, 12.0),
        ("dead", 73, 15, 12.0),
        ("shot", 60, 3, 10.0),
    ]
    .map(|(clip, frame_width, frames, fps)| SpriteSheetSpec {
        key: format!("eye_beast_{clip}"),
        path: format!("enemies/eye_beast/{clip}.png"),
        frame_width,
        frame_height: 57,
        frames,
        fps,
        first_cell: UVec2::ZERO,
    });
    // The sci-fi pack's robots (`enemies/sci_fi/`, cut by `just sci-fi`): one
    // strip of 48 px frames per clip, and a 16 px shot. They have no hurt or
    // death clips of their own: a hurt one shows its first frames, a dead one
    // its first while the pack's explosion goes off over it.
    let sci_fi = [
        (
            "sci_fi_walker",
            "idle",
            "enemies/sci_fi/walker_idle.png",
            48,
            5,
            8.0,
        ),
        (
            "sci_fi_walker",
            "walk",
            "enemies/sci_fi/walker_walk.png",
            48,
            6,
            10.0,
        ),
        (
            "sci_fi_walker",
            "attack",
            "enemies/sci_fi/walker_shoot.png",
            48,
            6,
            12.0,
        ),
        (
            "sci_fi_walker",
            "hurt",
            "enemies/sci_fi/walker_idle.png",
            48,
            2,
            10.0,
        ),
        (
            "sci_fi_walker",
            "dead",
            "enemies/sci_fi/walker_idle.png",
            48,
            1,
            1.0,
        ),
        (
            "sci_fi_walker",
            "shot",
            "effects/sci_fi/shot_blue.png",
            16,
            4,
            12.0,
        ),
        (
            "sci_fi_orb",
            "idle",
            "enemies/sci_fi/orb_idle.png",
            48,
            5,
            10.0,
        ),
        (
            "sci_fi_orb",
            "walk",
            "enemies/sci_fi/orb_idle.png",
            48,
            5,
            14.0,
        ),
        (
            "sci_fi_orb",
            "hurt",
            "enemies/sci_fi/orb_idle.png",
            48,
            2,
            10.0,
        ),
        (
            "sci_fi_orb",
            "dead",
            "enemies/sci_fi/orb_idle.png",
            48,
            1,
            1.0,
        ),
        (
            "sci_fi_drone",
            "idle",
            "enemies/sci_fi/drone_fly.png",
            48,
            4,
            12.0,
        ),
        (
            "sci_fi_drone",
            "walk",
            "enemies/sci_fi/drone_fly.png",
            48,
            4,
            14.0,
        ),
        (
            "sci_fi_drone",
            "attack",
            "enemies/sci_fi/drone_shoot.png",
            48,
            4,
            10.0,
        ),
        (
            "sci_fi_drone",
            "hurt",
            "enemies/sci_fi/drone_fly.png",
            48,
            2,
            10.0,
        ),
        (
            "sci_fi_drone",
            "dead",
            "enemies/sci_fi/drone_fly.png",
            48,
            1,
            1.0,
        ),
        (
            "sci_fi_drone",
            "shot",
            "effects/sci_fi/ball_blue.png",
            16,
            4,
            12.0,
        ),
    ]
    .map(|(robot, clip, path, size, frames, fps)| SpriteSheetSpec {
        key: format!("{robot}_{clip}"),
        path: path.into(),
        frame_width: size,
        frame_height: size,
        frames,
        fps,
        first_cell: UVec2::ZERO,
    });
    // The character packs `scripts/cut_enemy_packs.py` cuts (`just
    // enemy-packs`): one strip per clip in `enemies/<type>/`, every frame of
    // a type the size given here, its body in the middle. Each clip is its
    // name, its frames and its pace.
    type Clips = &'static [(&'static str, usize, f32)];
    let packs: [(&str, UVec2, Clips); 11] = [
        (
            "horned_brute",
            UVec2::new(62, 44),
            &[
                ("idle", 16, 8.0),
                ("walk", 16, 10.0),
                ("attack", 16, 12.0),
                ("hurt", 3, 10.0),
                ("dead", 16, 10.0),
            ],
        ),
        (
            "wetlands_boss",
            UVec2::new(236, 87),
            &[
                ("idle", 14, 10.0),
                ("walk", 14, 12.0),
                ("attack", 10, 12.0),
                ("roll_attack", 14, 14.0),
                ("hurt", 1, 8.0),
                ("dead", 33, 14.0),
            ],
        ),
        (
            "hallokin",
            UVec2::new(72, 30),
            &[
                ("idle", 6, 8.0),
                ("walk", 4, 10.0),
                ("jump", 3, 10.0),
                ("fall", 3, 10.0),
                ("attack", 7, 12.0),
                ("pounce", 5, 12.0),
                ("hurt", 1, 8.0),
                ("dead", 12, 12.0),
            ],
        ),
        (
            "blind_huntress",
            UVec2::new(178, 48),
            &[
                ("idle", 12, 10.0),
                ("walk", 8, 12.0),
                ("jump", 4, 10.0),
                ("fall", 4, 10.0),
                ("attack", 4, 12.0),
                ("combo", 5, 12.0),
                ("dash_attack", 3, 12.0),
                ("roll", 4, 14.0),
                ("hurt", 1, 8.0),
                ("dead", 10, 10.0),
            ],
        ),
        (
            "crimson_duelist",
            UVec2::new(92, 35),
            &[
                ("unarmed_idle", 8, 10.0),
                ("idle", 5, 10.0),
                ("walk", 8, 12.0),
                ("attack", 21, 16.0),
                ("guard", 5, 14.0),
                ("counter", 5, 14.0),
                ("hurt", 9, 14.0),
                ("dead", 7, 12.0),
            ],
        ),
        (
            "glyph_gunner",
            UVec2::new(64, 61),
            &[
                ("idle", 8, 10.0),
                ("walk", 8, 12.0),
                ("attack", 23, 14.0),
                ("hurt", 3, 12.0),
                ("dead", 7, 12.0),
            ],
        ),
        (
            "moon_blade",
            UVec2::new(194, 81),
            &[
                ("idle", 16, 12.0),
                ("walk", 10, 14.0),
                ("jump", 6, 12.0),
                ("fall", 6, 12.0),
                ("attack", 12, 16.0),
                ("shoot", 14, 16.0),
                ("hurt", 2, 10.0),
                ("dead", 6, 10.0),
            ],
        ),
        (
            "antler_wisp",
            UVec2::new(132, 89),
            &[
                ("idle", 8, 12.0),
                ("walk", 8, 16.0),
                ("attack", 18, 20.0),
                ("cast", 21, 20.0),
                ("burst", 26, 20.0),
                ("hurt", 2, 10.0),
                ("dead", 34, 20.0),
            ],
        ),
        (
            "jade_swordsman",
            UVec2::new(102, 76),
            &[
                ("unarmed_idle", 8, 10.0),
                ("draw", 16, 20.0),
                ("idle", 4, 8.0),
                ("walk", 8, 12.0),
                ("attack", 12, 16.0),
                ("thrust", 14, 16.0),
                ("sweep", 13, 16.0),
                ("heavy", 10, 14.0),
                ("guard", 5, 14.0),
                ("counter", 5, 14.0),
                ("roll", 11, 20.0),
                ("hurt", 9, 14.0),
                ("dead", 17, 12.0),
            ],
        ),
        (
            "shadeflit",
            UVec2::new(122, 42),
            &[
                ("idle", 6, 8.0),
                ("walk", 6, 12.0),
                ("attack", 7, 14.0),
                ("hurt", 1, 8.0),
                ("dead", 1, 1.0),
            ],
        ),
        (
            "hooded_warden",
            UVec2::new(52, 54),
            &[
                ("idle", 16, 10.0),
                ("walk", 16, 10.0),
                ("attack", 16, 16.0),
                ("hurt", 1, 8.0),
                ("dead", 1, 1.0),
            ],
        ),
    ];
    let packs = packs
        .into_iter()
        .flat_map(|(enemy, frame, clips)| {
            clips
                .iter()
                .map(move |&(clip, frames, fps)| SpriteSheetSpec {
                    key: format!("{enemy}_{clip}"),
                    path: format!("enemies/{enemy}/{clip}.png"),
                    frame_width: frame.x,
                    frame_height: frame.y,
                    frames,
                    fps,
                    first_cell: UVec2::ZERO,
                })
        })
        // What the script cuts that is not a body: the gunner's bullet, the
        // brute's spikes (spread over its hazard rather than played at this
        // pace), and the warden's shield, thrown and worn.
        .chain(
            [
                (
                    "glyph_gunner_shot",
                    "glyph_gunner/shot",
                    UVec2::new(20, 11),
                    1,
                    1.0,
                ),
                (
                    "horned_brute_spikes",
                    "horned_brute/spikes",
                    UVec2::new(104, 48),
                    16,
                    12.0,
                ),
                (
                    "hooded_warden_shot",
                    "hooded_warden/shot",
                    UVec2::new(32, 31),
                    8,
                    12.0,
                ),
                (
                    "hooded_warden_shield",
                    "hooded_warden/shield",
                    UVec2::new(32, 31),
                    11,
                    20.0,
                ),
            ]
            .map(|(key, path, frame, frames, fps)| SpriteSheetSpec {
                key: key.into(),
                path: format!("enemies/{path}.png"),
                frame_width: frame.x,
                frame_height: frame.y,
                frames,
                fps,
                first_cell: UVec2::ZERO,
            }),
        );
    drawn
        .chain(horror)
        .chain(eye_beast)
        .chain(sci_fi)
        .chain(packs)
        .collect()
}
