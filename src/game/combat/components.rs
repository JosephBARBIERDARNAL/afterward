//! Enemy projectiles, bursts, damage numbers, and health pickups.

use super::*;

#[derive(Component)]
pub(crate) struct CombatProjectile {
    pub(crate) velocity_x: f32,
    /// Up or down, for a trap's shot fired at an angle; 0 for one fired
    /// level.
    pub(crate) velocity_y: f32,
    pub(crate) damage: f32,
    pub(crate) life_s: f32,
    pub(crate) remaining_range: f32,
    pub(crate) half_size: Vec2,
    /// What fired it, for the stats.
    pub(crate) cause: Cause,
}

/// A piece of a fiery burst (its hot core or a flying ember): it drifts,
/// swells by `growth`, cools from yellow to red, and fades out.
#[derive(Component)]
pub(crate) struct ImpactEffect {
    pub(crate) timer: Timer,
    pub(crate) velocity: Vec2,
    pub(crate) growth: f32,
    pub(crate) color: Color,
}

/// The effect a landed blow plays where it landed: one pass through its
/// sheet, after which it is taken away.
#[derive(Component)]
pub(crate) struct HitEffect {
    pub(crate) timer: Timer,
}

/// A number rising off a body and fading.
#[derive(Component)]
pub(crate) struct DamageNumber {
    pub(crate) timer: Timer,
    pub(crate) color: Color,
    /// How many times its size it lands from, slammed down in its first
    /// moment: 1 for a number that just appears.
    pub(crate) slam: f32,
}
