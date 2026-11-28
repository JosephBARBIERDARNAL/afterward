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
        ("effect_hit_burst", "effects/hit_burst.png", 32, 5, 26.0),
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
            ("arcane_charge", UVec2::splat(48), 18, 15.0),
            ("charge_flare", UVec2::splat(56), 7, 18.0),
            ("air_burst", UVec2::new(120, 52), 10, 28.0),
            ("shadow_tendrils", UVec2::new(64, 56), 20, 14.0),
            ("burning", UVec2::new(20, 32), 8, 12.0),
            ("poisoned", UVec2::new(32, 48), 18, 15.0),
            ("frozen", UVec2::new(24, 32), 8, 10.0),
            ("freeze_snap", UVec2::splat(32), 5, 18.0),
            ("lightning_arc", UVec2::new(90, 36), 18, 40.0),
            ("lightning_strike", UVec2::new(40, 96), 15, 30.0),
            ("electric_burst", UVec2::splat(64), 18, 30.0),
            ("fire_burst", UVec2::splat(56), 9, 20.0),
            ("toxic_burst", UVec2::new(72, 52), 23, 30.0),
            ("poison_splash", UVec2::new(62, 42), 18, 30.0),
            ("ice_shatter", UVec2::splat(56), 7, 16.0),
            ("ice_wave", UVec2::new(120, 52), 11, 20.0),
            ("parry", UVec2::splat(48), 5, 16.0),
            ("stunned", UVec2::new(64, 32), 18, 18.0),
            ("toxic_cloud", UVec2::new(24, 48), 18, 12.0),
            ("dust_land", UVec2::new(48, 20), 18, 30.0),
            ("dust_jump", UVec2::new(44, 24), 17, 30.0),
            ("dust_dash", UVec2::new(52, 20), 18, 30.0),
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
