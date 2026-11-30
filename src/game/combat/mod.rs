use super::*;

mod attack_art;
mod blows;
mod cleanup;
mod components;
mod damage;
mod enemy_ai;
mod enemy_body;
mod falls;
mod feedback;
mod flight;
pub(super) mod grab_hook;
mod hazards;
mod hitboxes;
mod idle_life;
mod mark;
mod mind;
mod phase_shift;
mod player_melee;
mod powers;
mod projectiles;
mod reactions;
mod routes;
mod shield;
mod status_ticks;
mod statuses;
mod techniques;
mod traps;
mod vision;
mod waves;

use attack_art::ShotBurst;
pub(super) use attack_art::raise_the_wave_trails;
pub(super) use cleanup::clear_room_combat_effects;
pub(super) use components::{
    CombatProjectile, DamageNumber, HealEffect, HealthPickup, HitEffect, ImpactEffect,
};
pub(super) use damage::set_enemy_animation;
pub(in crate::game) use damage::{Number, spawn_damage_number};
pub(super) use enemy_ai::{update_enemy_ai, update_enemy_platform_physics};
pub(super) use enemy_body::{
    DeadEnemy, EnemyAttack, EnemyBody, EnemyHealthBar, EnemyHealthBarBackground, EnemyJump,
    EnemyShieldIcon, Haul, ProceduralMovementState, Stance,
};
pub(super) use falls::update_falls;
pub(super) use feedback::{HEALTH_BAR, SHIELDED_HEALTH_BAR};
pub(super) use feedback::{
    drop_health_pickups, scatter_the_numbers, update_damage_numbers, update_dead_enemies,
    update_heal_effects, update_health_bars, update_health_pickups, update_hit_effects,
    update_impact_effects,
};
pub(in crate::game) use feedback::{play_effect, play_effect_over};
pub(super) use grab_hook::fly_the_grab_hooks;
pub(super) use hazards::{Hazard, put_out_a_won_room, update_hazards};
use hitboxes::blow_area;
#[cfg(debug_assertions)]
pub(super) use hitboxes::blow_area as melee_blow_area;
pub(super) use hitboxes::player_hurtbox;
use mark::Mark;
pub(super) use mind::{EnemyMind, deal_the_turns};
pub(super) use phase_shift::{shake_the_floor, shift_the_boss_phase};
pub(super) use player_melee::player_melee;
pub(super) use powers::{Ground, Power, release_the_powers};
pub(super) use projectiles::{Bolt, dress_the_bolts, update_projectiles};
use routes::{JumpArc, Reach, Routes, Step};
pub(super) use shield::{SHIELD_HEIGHT, SHIELD_OFFSET_Y, SHIELD_SHEET, update_enemy_shields};
pub(super) use status_ticks::{dress_the_statuses, run_the_statuses};
pub(super) use statuses::{PowerKind, Powers, Statuses};
pub(super) use techniques::{power_the_dash, use_the_techniques};
pub(super) use traps::{Hurts, hurt_by_devices};
pub(super) use waves::{Arriving, raise_the_arriving, send_in_the_next_wave};

struct PlayerDamageResources<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    data: &'a GameData,
    session: &'a mut RunSession,
    sounds: &'a mut SoundQueue,
}

struct PlayerDamageTarget<'a> {
    player: &'a mut PlayerBody,
    transform: &'a Transform,
}

/// What became of a hit aimed at the player.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Hurt {
    /// Nothing could reach them: the middle of a dash, a Pounce's leap, the
    /// moment after a wound.
    Missed,
    /// Their Parry turned it aside: the one who threw it is answered.
    Parried,
    Taken,
}

/// Hurts the player for `damage`, thrown by `attacker` when it is known;
/// `cause` is what the stats say hurt them.
fn apply_player_damage(
    resources: PlayerDamageResources<'_, '_, '_>,
    target: PlayerDamageTarget<'_>,
    damage: f32,
    (attacker, cause): (Option<Entity>, Cause),
) -> Hurt {
    let PlayerDamageResources {
        commands,
        data,
        session,
        sounds,
    } = resources;
    let PlayerDamageTarget { player, transform } = target;
    if player.dying_s.is_some() || player.invulnerability_timer > 0.0 || player.pounce.is_some() {
        return Hurt::Missed;
    }
    let tuning = &data.gameplay.player;
    // The middle of a dash is the one stretch nothing can reach the player
    // through, which is what a melee fighter has instead of range.
    if player.dash_s.is_some_and(|elapsed_s| {
        (tuning.dash.invulnerable_from_s..=tuning.dash.invulnerable_to_s).contains(&elapsed_s)
    }) {
        // Slipstream: dashing through a hit slows time.
        if session.has_bonus("slipstream") {
            commands.write_message(SlowDown(session.bonus_effect(data, "slipstream", "slow_s")));
        }
        return Hurt::Missed;
    }
    // A raised guard turns the hit aside, and the riposte answers whoever
    // threw it.
    if player.parry_s.is_some() {
        player.parry_s = None;
        player.parry_cooldown_s = 0.0;
        player.riposte = attacker;
        player.invulnerability_timer = tuning.damage_invulnerability_s;
        sounds.push(SoundCue::Deflect);
        commands.write_message(Tally::Parried);
        commands.write_message(BonusTell {
            at: TellAt::Player,
            effect: TellEffect::new("parry", 0.9),
        });
        return Hurt::Parried;
    }
    let reduced_damage =
        damage * session.bonus_multiplier(data, "thick_skin", "damage_taken_multiplier");
    // What Thick Skin took off.
    let soaked = damage - reduced_damage;
    if !session.playtest.infinite_health {
        session.health = (session.health - reduced_damage).max(0.0);
    }
    session.untouched = false;
    commands.write_message(Tally::Taken {
        damage: reduced_damage,
        cause,
    });
    player.invulnerability_timer = tuning.damage_invulnerability_s;
    spawn_damage_number(
        commands,
        &data.gameplay.effects.tells,
        transform.translation,
        Number::Taken {
            damage: reduced_damage,
            soaked,
        },
    );
    sounds.push(SoundCue::Damage(DamageSound::Neutral));
    // What a wound sets off around the player: Scorched Skin, Lightning
    // Rod, Toxic Blood and Frost Nova.
    let middle = transform.translation.truncate();
    let effect = |id: &str, key: &str| session.bonus_effect(data, id, key);
    for (id, kind) in [
        ("scorched_skin", PowerKind::Fire),
        ("toxic_blood", PowerKind::Poison),
        ("frost_nova", PowerKind::Frost),
    ] {
        if session.has_bonus(id) {
            commands.write_message(Power::Blast {
                at: middle,
                radius_h: effect(id, "blast_radius_h"),
                damage: 0.0,
                inflicts: statuses::Infliction {
                    burn_dps: effect(id, "burn_dps"),
                    poison_stacks: u8::try_from(effect(id, "poison_stacks") as i64).unwrap_or(0),
                    chill: u8::try_from(effect(id, "chill") as i64).unwrap_or(0),
                    ..default()
                },
                kind,
                spare: None,
            });
        }
    }
    // Adrenaline: a wound slows time.
    if session.has_bonus("adrenaline") {
        commands.write_message(SlowDown(session.bonus_effect(data, "adrenaline", "slow_s")));
    }
    if session.has_bonus("lightning_rod") {
        commands.write_message(Power::Bolt {
            target: attacker,
            near: middle,
            reach_h: data.gameplay.statuses.shock.reach_h,
            damage: effect("lightning_rod", "bolt_damage"),
        });
    }
    if session.health == 0.0 {
        // The death scene plays out before the run ends (`death.rs`).
        player.dying_s = Some(0.0);
        player.action = None;
        player.action_animation_timer = 0.0;
        sounds.push(SoundCue::RunEnded);
    } else {
        player.start_action(
            PlayerAction::Hit,
            data.player_animations.clips.hit.duration_s(),
        );
    }
    Hurt::Taken
}
