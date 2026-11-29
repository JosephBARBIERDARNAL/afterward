use super::super::{SpriteSheetSpec, UVec2};

/// Loose effect sheets: pixel art that is drawn beside a body rather than
/// being one, so it belongs to no character's clip list. They are cut from
/// the same packs as the player's sheets (`player/LICENSE.txt`), but for the
/// three a landed blow plays, which come from the pack of
/// `effects/LICENSE.txt`.
pub(super) fn sprites() -> Vec<SpriteSheetSpec> {
    [
        ("effect_portal", "effects/portal.png", 128, 17, 24.0),
        (
            "effect_health_regeneration",
            "effects/health_regeneration.png",
            64,
            6,
            12.0,
        ),
        ("effect_hit_spark", "effects/hit_spark.png", 32, 6, 30.0),
        // The sci-fi pack's explosion (`packs/sci_fi/`): how its robots die.
        (
            "effect_sci_fi_explosion",
            "effects/sci_fi/explosion.png",
            48,
            9,
            18.0,
        ),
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
    // What the bonuses and the powers show themselves with, cut out of the
    // VFX packs by `scripts/cut_vfx.py` (`just vfx`): name, frame size,
    // frames, pace.
    .chain(
        [
            ("charge_flare", UVec2::splat(56), 7, 18.0),
            ("air_burst", UVec2::new(120, 52), 10, 28.0),
            ("shadow_tendrils", UVec2::new(64, 56), 20, 14.0),
            ("poisoned", UVec2::new(32, 48), 18, 15.0),
            ("frozen", UVec2::new(24, 32), 8, 10.0),
            ("freeze_snap", UVec2::splat(32), 5, 18.0),
            ("lightning_arc", UVec2::new(90, 36), 18, 40.0),
            ("lightning_strike", UVec2::new(40, 96), 15, 30.0),
            ("electric_burst", UVec2::splat(64), 18, 30.0),
            ("fire_tornado", UVec2::new(48, 75), 16, 14.0),
            ("mech_explosion", UVec2::new(120, 120), 19, 14.0),
            ("lava_burst", UVec2::new(64, 63), 23, 14.0),
            ("flamethrower", UVec2::new(128, 48), 16, 16.0),
            ("fireball", UVec2::new(72, 32), 6, 14.0),
            ("level_up", UVec2::new(64, 89), 20, 14.0),
            ("time_stop", UVec2::splat(144), 28, 16.0),
            ("toxic_burst", UVec2::new(72, 52), 23, 30.0),
            ("poison_splash", UVec2::new(62, 42), 18, 30.0),
            ("ice_shatter", UVec2::splat(56), 7, 16.0),
            ("ice_wave", UVec2::new(120, 52), 11, 20.0),
            ("parry", UVec2::splat(48), 5, 16.0),
            ("stunned", UVec2::new(64, 32), 18, 18.0),
            ("toxic_cloud", UVec2::new(24, 48), 18, 12.0),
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
