use super::*;

mod aging;
mod ambush;
mod attack_art;
mod beams;
mod blows;
mod cleanup;
mod climbing;
mod components;
mod damage;
mod death_blast;
mod dissolve;
mod dive;
mod drain;
mod dust;
mod echo;
mod enemy_ai;
mod enemy_body;
mod erode;
mod exposure;
mod falls;
mod feedback;
mod flecks;
mod flight;
pub(super) mod grab_hook;
mod habits;
mod hazards;
mod hearing;
mod herd;
mod hitboxes;
mod idle_life;
mod infusions;
mod kind_effects;
mod mark;
mod mind;
mod phase_shift;
mod projectiles;
mod rain;
mod reactions;
mod redraw;
mod retrace;
mod routes;
mod shatter;
mod shield;
mod smoke;
mod techniques;
mod vision;
mod wall_walk;
mod waves;
mod weapon_moves;
mod wreckage;

#[cfg(test)]
pub(in crate::game) use aging::AgingSign;
pub(super) use aging::age_the_living;
use ambush::Hang;
use attack_art::ShotBurst;
pub(super) use attack_art::raise_the_wave_trails;
pub(super) use beams::{Beam, sweep_the_beams};
pub(in crate::game) use blows::BlowSource;
#[cfg(debug_assertions)]
pub(super) use blows::{Blow, LandingResources, MeleeEnemiesQuery, land_the_blow};
pub(super) use cleanup::clear_room_combat_effects;
use climbing::Climb;
pub(super) use components::{CombatProjectile, DamageNumber, HitEffect, ImpactEffect};
pub(super) use damage::set_enemy_animation;
pub(in crate::game) use damage::{Number, spawn_damage_number};
#[cfg(test)]
pub(in crate::game) use death_blast::DeathBlast;
pub(super) use death_blast::{burn_the_fuses, light_the_fuses};
pub(in crate::game) use dissolve::Dissolving;
pub(super) use dissolve::eat_the_dead;
#[cfg(test)]
pub(in crate::game) use dive::DiveLine;
pub(super) use dive::show_the_dive_lines;
pub(super) use drain::drain_the_dead;
pub(in crate::game) use drain::{Draining, read_body};
#[cfg(test)]
pub(super) use dust::Wisp;
pub(super) use dust::{
    DustMoment, Shedding, answer_the_dust, draw_the_dust_in, release_the_dust, shed_the_dust,
    take_back_the_wisps,
};
pub(in crate::game) use echo::{EchoedBlow, land_the_echoes};
pub(super) use enemy_ai::{update_enemy_ai, update_enemy_platform_physics};
pub(super) use enemy_body::fade_the_untouchable;
pub(super) use enemy_body::{
    Burrowed, DeadEnemy, EnemyAttack, EnemyBody, EnemyHealthBar, EnemyHealthBarBackground,
    EnemyJump, EnemyShieldIcon, Haul, LandedBlow, Stance,
};
pub(in crate::game) use erode::Eroding;
#[cfg(test)]
pub(in crate::game) use erode::{GlassShard, SandMote};
pub(super) use erode::{blow_the_sand, erode_the_dead};
pub(crate) use exposure::Exposure;
#[cfg(test)]
pub(in crate::game) use exposure::ExposureGlow;
pub(super) use exposure::show_the_exposure;
pub(super) use falls::update_falls;
pub(super) use feedback::{ENEMY_BAR_SIZE, HEALTH_BAR, SHIELDED_HEALTH_BAR};
pub(in crate::game) use feedback::{play_effect, play_effect_over};
pub(super) use feedback::{
    scatter_the_numbers, update_damage_numbers, update_dead_enemies, update_health_bars,
    update_hit_effects, update_impact_effects,
};
#[cfg(test)]
pub(super) use flecks::Fleck;
pub(super) use flecks::move_the_flecks;
pub(super) use grab_hook::fly_the_grab_hooks;
pub(crate) use habits::BlowHabits;
#[cfg(test)]
pub(in crate::game) use habits::{BlowKind, HabitSign};
pub(in crate::game) use habits::{HabitRead, show_the_habits};
pub(super) use hazards::{Hazard, put_out_a_won_room, update_hazards};
#[cfg(test)]
pub(in crate::game) use hearing::Burning;
pub(super) use hearing::{Noise, burn_the_flares, listen};
pub(super) use herd::keep_the_herds;
use hitboxes::blow_area;
pub(super) use hitboxes::player_hurtbox;
#[cfg(debug_assertions)]
pub(super) use hitboxes::{blow_area as melee_blow_area, reaching};
#[cfg(test)]
pub(in crate::game) use infusions::Erosion;
pub(super) use infusions::{
    DustJump, DustOn, dress_the_clinging, erode_the_clinging, jump_the_dust,
};
pub(super) use kind_effects::trail_the_dash;
use mark::Mark;
pub(super) use mind::{EnemyMind, deal_the_turns};
pub(super) use phase_shift::{arc_over_a_turned_boss, shake_the_floor, shift_the_boss_phase};
pub(super) use projectiles::{
    Bolt, Lobbed, Sticks, StuckShot, dress_the_bolts, update_projectiles, wear_down_the_stuck_shots,
};
pub(super) use rain::{RainDrop, bring_down_the_rain};
#[cfg(test)]
pub(in crate::game) use redraw::{Redrawn, Remains};
pub(super) use redraw::{leave_the_remains, redraw_the_fallen};
#[cfg(test)]
pub(in crate::game) use retrace::PathDrop;
pub(super) use retrace::keep_the_paths;
use routes::{JumpArc, Reach, Routes, Step};
pub(in crate::game) use shatter::{Chipped, Rubble, Shattering};
#[cfg(test)]
pub(in crate::game) use shatter::{FaultLine, Weathered};
pub(super) use shatter::{crumble_the_rubble, shatter_the_dead, weather_the_stone};
pub(super) use shield::{SHIELD_HEIGHT, SHIELD_OFFSET_Y, SHIELD_SHEET, update_enemy_shields};
#[cfg(test)]
pub(in crate::game) use smoke::Smoke;
pub(super) use smoke::hide_in_the_smoke;
pub(super) use techniques::{power_the_dash, use_the_techniques};
pub(super) use waves::{Arriving, raise_the_arriving, send_in_the_next_wave};
#[cfg(debug_assertions)]
pub(super) use weapon_moves::blow_of;
pub(super) use weapon_moves::{gather_the_charge, throw_weapon_moves};
#[cfg(test)]
pub(super) use wreckage::Wreck;
pub(super) use wreckage::{break_up_the_dead, tumble_the_wreckage};

struct PlayerDamageResources<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    data: &'a GameData,
    session: &'a mut RunSession,
    sounds: &'a mut SoundQueue,
}

struct PlayerDamageTarget<'a> {
    player: &'a mut PlayerBody,
    transform: &'a Transform,
    /// The way the blow went, which the camera is thrown along; zero when
    /// it has none.
    along: Vec2,
}

/// What became of a hit aimed at the player.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Hurt {
    /// Nothing could reach them: the middle of a dash, a Pounce's leap, the
    /// moment after a wound.
    Missed,
    Taken,
}

/// Hurts the hero for `damage` with no one behind it, for the gallery.
#[cfg(debug_assertions)]
pub(super) fn wound_the_hero(
    (commands, data, session, sounds): (&mut Commands, &GameData, &mut RunSession, &mut SoundQueue),
    (player, transform): (&mut PlayerBody, &Transform),
    damage: f32,
) -> Hurt {
    let along = Vec2::X * -player.facing;
    apply_player_damage(
        PlayerDamageResources {
            commands,
            data,
            session,
            sounds,
        },
        PlayerDamageTarget {
            player,
            transform,
            along,
        },
        damage,
        Cause::default(),
    )
}

/// Hurts the player for `damage`; `cause` is what the stats say hurt
/// them.
fn apply_player_damage(
    resources: PlayerDamageResources<'_, '_, '_>,
    target: PlayerDamageTarget<'_>,
    damage: f32,
    cause: Cause,
) -> Hurt {
    let PlayerDamageResources {
        commands,
        data,
        session,
        sounds,
    } = resources;
    let PlayerDamageTarget {
        player,
        transform,
        along,
    } = target;
    if player.dying_s.is_some() || player.invulnerability_timer > 0.0 || player.pounce.is_some() {
        return Hurt::Missed;
    }
    let tuning = &data.gameplay.player;
    // The middle of a dash is the one stretch nothing can reach the player
    // through, which is what a melee fighter has instead of range.
    // A dash through it pays dust, once a dash.
    if player.dash_s.is_some_and(|elapsed_s| {
        (tuning.dash.invulnerable_from_s..=tuning.dash.invulnerable_to_s).contains(&elapsed_s)
    }) {
        dust::dodged(
            commands,
            data,
            session,
            player,
            transform.translation.truncate(),
        );
        return Hurt::Missed;
    }
    // Enemies hit harder chapter by chapter.
    let damage = if cause.is_device() {
        damage
    } else {
        damage
            * data
                .gameplay
                .room_flow
                .enemy_damage
                .multiplier(session.chapter_id)
    };
    // Lit up by a lantern's shot, the hero takes this wound deeper, and the
    // light goes out with it.
    let damage = damage
        * player
            .exposed
            .take()
            .map_or(1.0, |mark| mark.damage_multiplier);
    if !session.playtest.infinite_health {
        session.health = (session.health - damage).max(0.0);
    }
    session.untouched = false;
    commands.write_message(Tally::Taken { damage, cause });
    player.invulnerability_timer = tuning.hurt.invulnerability_s;
    // The moment holds and the camera is thrown along the blow, harder for
    // the last one; the hero flares, then blinks while nothing can hurt them.
    player.wound_s = tuning.hurt.invulnerability_s;
    let death = &data.gameplay.moments.death;
    let (freeze_s, shake_h) = if session.health == 0.0 {
        (death.freeze_s, death.shake_h)
    } else {
        (tuning.hurt.freeze_s, tuning.hurt.shake_h)
    };
    commands.spawn(impact::Impact {
        freeze_s,
        shake_h,
        along: along.normalize_or_zero(),
        hold_s: 0.0,
    });
    spawn_damage_number(
        commands,
        &data.gameplay.effects.tells,
        transform.translation,
        Number::Taken { damage },
    );
    sounds.push(SoundCue::Damage(DamageSound::Neutral));
    // A wound knocks dust out of the hero.
    dust::knock_out(commands, data, session, transform.translation.truncate());
    if session.health == 0.0 && session.afterlives > 0 {
        // An afterlife bought at the merchant is spent: the hero comes back
        // with some of their health, flaring in a pale light, and
        // nothing can hurt them a while.
        let afterlife = &data.gameplay.afterlife;
        session.afterlives -= 1;
        session.health = session.max_health * afterlife.restore;
        player.invulnerability_timer = player.invulnerability_timer.max(afterlife.invulnerable_s);
        player.wound_s = player.invulnerability_timer;
        player.start_action(
            PlayerAction::Healing,
            data.player_animations.clips.healing.duration_s(),
        );
        spawn_damage_number(
            commands,
            &data.gameplay.effects.tells,
            transform.translation,
            Number::Healed(session.health),
        );
        lighting::flare(
            commands,
            transform.translation.truncate(),
            &data.gameplay.lighting.lights.power,
            None,
        );
        sounds.push(SoundCue::Pickup);
    } else if session.health == 0.0 {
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
