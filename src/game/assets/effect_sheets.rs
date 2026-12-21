use super::super::{SpriteSheetSpec, UVec2};

/// Loose effect sheets: pixel art that is drawn beside a body rather than
/// being one, so it belongs to no character's clip list. They are cut from
/// the same packs as the player's sheets (`player/LICENSE.txt`), but for the
/// three a landed blow plays, which come from the pack of
/// `effects/LICENSE.txt`.
pub(super) fn sprites() -> Vec<SpriteSheetSpec> {
    [
        ("effect_hit_spark", "effects/hit_spark.png", 32, 6, 30.0),
        // What a boss drops (`boss_drops.rs`), a frame each.
        ("pickup_shard", "pickups/shard.png", 24, 1, 1.0),
        ("effect_kill_ring", "effects/kill_ring.png", 32, 6, 24.0),
        (
            "effect_light_charge",
            "effects/light_charge.png",
            64,
            4,
            14.0,
        ),
    ]
    .into_iter()
    .map(|(key, path, size, frames, fps)| {
        (
            key.to_owned(),
            path.to_owned(),
            UVec2::splat(size),
            frames,
            fps,
        )
    })
    // The Sword's blade, drawn by `art/hero/blade.py` and stretched over a
    // blow's area as it connects.
    .chain([
        (
            String::from("effect_blade_sweep"),
            String::from("effects/blade_sweep.png"),
            UVec2::new(96, 80),
            6,
            30.0,
        ),
        (
            String::from("effect_blade_thrust"),
            String::from("effects/blade_thrust.png"),
            UVec2::new(96, 24),
            5,
            30.0,
        ),
    ])
    // What the bonuses and the powers show themselves with, cut out of the
    // VFX packs by `scripts/cut_vfx.py` (`just vfx`): name, frame size,
    // frames, pace.
    .chain(
        [
            ("charge_flare", UVec2::splat(56), 7, 18.0),
            ("air_burst", UVec2::new(120, 52), 10, 28.0),
            ("shadow_tendrils", UVec2::new(64, 56), 20, 14.0),
            ("lightning_arc", UVec2::new(90, 36), 18, 40.0),
            ("lightning_strike", UVec2::new(40, 96), 15, 30.0),
            ("electric_burst", UVec2::splat(64), 18, 30.0),
            // The Foreman's charge, cut from PVFX's lightning and sci-fi
            // families: cold where the three above read warm.
            ("lightning_cast", UVec2::splat(64), 15, 18.0),
            ("emp_pulse", UVec2::splat(120), 14, 20.0),
            ("arc_discharge", UVec2::new(100, 66), 14, 22.0),
            ("ball_lightning", UVec2::new(96, 48), 20, 20.0),
            ("static_burst", UVec2::splat(112), 13, 24.0),
            ("plasma_impact", UVec2::new(88, 64), 18, 24.0),
            ("thunderclap", UVec2::new(128, 112), 11, 18.0),
            ("storm_field", UVec2::new(124, 129), 24, 16.0),
            // The chapter 1 robots' charge, blue with yellow-hot cores.
            ("robot_bolt", UVec2::new(72, 32), 10, 20.0),
            ("robot_bolt_hit", UVec2::splat(64), 10, 24.0),
            ("robot_plasma", UVec2::new(72, 28), 8, 16.0),
            ("robot_dash", UVec2::new(126, 60), 11, 24.0),
            ("robot_arc", UVec2::new(100, 66), 14, 24.0),
            ("fire_tornado", UVec2::new(48, 75), 16, 14.0),
            ("mech_explosion", UVec2::new(120, 120), 19, 14.0),
            ("lava_burst", UVec2::new(64, 63), 23, 14.0),
            ("lava_wave", UVec2::new(64, 63), 20, 18.0),
            ("flamethrower", UVec2::new(128, 48), 16, 16.0),
            ("fireball", UVec2::new(72, 32), 6, 14.0),
            ("stunned", UVec2::new(64, 32), 18, 18.0),
            ("dust_land", UVec2::new(48, 12), 18, 30.0),
            ("dust_jump", UVec2::new(44, 16), 17, 30.0),
            ("dust_dash", UVec2::new(52, 14), 18, 30.0),
            ("ground_slam", UVec2::new(128, 47), 17, 14.0),
            ("hammer_smash", UVec2::new(84, 47), 14, 16.0),
            ("fissure", UVec2::new(112, 30), 20, 16.0),
            ("implosion", UVec2::splat(96), 28, 14.0),
            ("crater_impact", UVec2::new(96, 44), 17, 14.0),
            ("berserk", UVec2::new(56, 62), 16, 14.0),
            ("alert", UVec2::splat(28), 10, 14.0),
            ("dark_rift_hand", UVec2::new(64, 48), 16, 18.0),
            ("dark_spirit", UVec2::new(48, 56), 31, 14.0),
            ("dark_wisp_start", UVec2::splat(48), 5, 14.0),
            ("dark_wisp", UVec2::splat(48), 10, 14.0),
            ("dark_wisp_hit", UVec2::splat(48), 7, 18.0),
            ("dark_rift", UVec2::new(48, 64), 16, 20.0),
            ("dark_rift_diagonal", UVec2::new(48, 64), 16, 20.0),
            ("dark_orb", UVec2::splat(48), 12, 12.0),
            ("dark_orb_end", UVec2::splat(48), 17, 18.0),
            ("dark_streak", UVec2::new(72, 32), 16, 24.0),
            ("dark_thorns", UVec2::new(48, 56), 16, 18.0),
            ("dark_eye", UVec2::splat(48), 26, 16.0),
            ("dark_pillar", UVec2::new(32, 48), 14, 16.0),
            ("dark_crescent", UVec2::splat(48), 13, 20.0),
        ]
        .map(|(name, size, frames, fps)| {
            (
                format!("vfx_{name}"),
                format!("effects/vfx/{name}.png"),
                size,
                frames,
                fps,
            )
        }),
    )
    // The Welder's surge out of the floor, drawn by `art/robots/surge.py`.
    .chain([(
        String::from("welder_surge"),
        String::from("effects/robots/welder_surge.png"),
        UVec2::new(128, 64),
        16,
        16.0,
    )])
    .map(|(key, path, size, frames, fps)| SpriteSheetSpec {
        key,
        path,
        frame_width: size.x,
        frame_height: size.y,
        frames,
        fps,
        first_cell: UVec2::ZERO,
    })
    .collect()
}
