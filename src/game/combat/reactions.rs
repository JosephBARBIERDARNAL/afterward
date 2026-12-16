//! How an engaged enemy answers what happens to it, read from its type in
//! `enemies/enemy_types.yaml`: a quick one hops back from a blow it sees
//! coming (`dodge`), and a tough one fights on harder once badly wounded
//! (`berserk`).

use super::*;
use crate::data::EnemyMovement;

/// What a dodging enemy reads of the fight.
pub(super) struct Threat<'a> {
    pub(super) data: &'a GameData,
    pub(super) surfaces: &'a Platforms<'a>,
    pub(super) random: &'a mut RandomState,
    pub(super) player: &'a PlayerBody,
    pub(super) player_x: f32,
    /// The player has just started a blow, this frame.
    pub(super) blow_started: bool,
}

/// Hops back from a blow the player has just started at it, now and then,
/// as long as it lands on the floor it stands on. Whether it did.
pub(super) fn dodge(threat: Threat, enemy: &mut EnemyBody, mind: &mut EnemyMind, x: f32) -> bool {
    let Threat {
        data,
        surfaces,
        random,
        player,
        player_x,
        blow_started,
    } = threat;
    let Some(dodge) = data
        .enemies
        .types
        .get(&enemy.type_id)
        .and_then(|profile| profile.dodge)
    else {
        return false;
    };
    let away = (x - player_x).signum();
    // The blow is coming its way when the player faces it.
    let at_it = player.facing * away > 0.0;
    let near = (x - player_x).abs() <= dodge.within_h * H_WORLD_UNITS;
    if !blow_started
        || !at_it
        || !near
        || mind.dodge_cooldown_s > 0.0
        || !enemy.grounded
        // A flier has no floor to hop on, one standing its ground stands
        // it, and a wall walker hops only off a floor.
        || matches!(
            enemy.movement,
            EnemyMovement::Fly | EnemyMovement::Drift | EnemyMovement::Stationary
        )
        || enemy.up.y < 0.7
        || enemy.windup_remaining > 0.0
        || enemy.stance.is_some()
        || enemy.armor > 0
    {
        return false;
    }
    mind.dodge_cooldown_s = dodge.cooldown_s;
    if random.roll() >= dodge.chance {
        return false;
    }
    let feet_y = enemy.home_y - enemy.feet_offset;
    let landing_x = x + away * dodge.distance_h * H_WORLD_UNITS;
    let clear =
        (surfaces.blocked_x(x, landing_x, feet_y + H_WORLD_UNITS) - landing_x).abs() < f32::EPSILON;
    if !clear
        || surfaces
            .standing_on(landing_x, feet_y, HALF_BODY_WIDTH)
            .is_none()
    {
        return false;
    }
    let gravity = data.gameplay.player.gravity_h_s2 * H_WORLD_UNITS;
    let rise = (2.0 * gravity * dodge.height_h * H_WORLD_UNITS).sqrt();
    let airborne_s = 2.0 * rise / gravity;
    enemy.vertical_velocity = rise;
    enemy.grounded = false;
    enemy.jump = Some(EnemyJump {
        velocity_x: away * dodge.distance_h * H_WORLD_UNITS / airborne_s,
        slam: false,
        landed: false,
    });
    true
}

/// Turns it berserk the moment its wounds bring it to its type's
/// `berserk.health_fraction`: faster from then on, flaring as it turns.
pub(super) fn turn_berserk(
    commands: &mut Commands,
    data: &GameData,
    sheets: &SpriteSheets,
    enemy: &mut EnemyBody,
    mind: &mut EnemyMind,
    middle: Vec2,
) {
    let Some(berserk) = data
        .enemies
        .types
        .get(&enemy.type_id)
        .and_then(|profile| profile.berserk.as_ref())
    else {
        return;
    };
    if mind.berserk || enemy.health / enemy.max_health > berserk.health_fraction {
        return;
    }
    mind.berserk = true;
    enemy.movement_speed_h_s *= berserk.speed_multiplier;
    play_effect(
        commands,
        sheets,
        &berserk.effect.sheet,
        middle.extend(6.0),
        berserk.effect.size_h,
        false,
    );
}

/// How much quicker its attacks come round: berserk, they cool down in its
/// type's `berserk.cooldown_multiplier` of the time.
pub(super) fn cooldown_multiplier(data: &GameData, enemy: &EnemyBody, mind: &EnemyMind) -> f32 {
    data.enemies
        .types
        .get(&enemy.type_id)
        .and_then(|profile| profile.berserk.as_ref())
        .filter(|_| mind.berserk)
        .map_or(1.0, |berserk| berserk.cooldown_multiplier)
}
