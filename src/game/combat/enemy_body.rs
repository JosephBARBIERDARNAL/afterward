//! Enemy bodies, their attacks, and their health bars.

use super::*;
use crate::data::{EffectConfig, EnemyGuardConfig, HazardConfig, ShockwaveConfig, ShotArt};

#[derive(Component)]
pub(crate) struct EnemyBody {
    pub(crate) type_id: EnemyTypeId,
    pub(crate) material: EnemyMaterial,
    /// The layers of armor still up. Each soaks one ordinary blow, and while
    /// any is left a hit does not interrupt the enemy.
    pub(crate) armor: u8,
    pub(crate) health: f32,
    pub(crate) max_health: f32,
    pub(crate) movement_speed_h_s: f32,
    pub(crate) home_y: f32,
    pub(crate) feet_offset: f32,
    pub(crate) visible_top_offset: f32,
    /// The hurtbox's width and height, in world units (see `hitboxes.rs`).
    pub(crate) hurtbox_size: Vec2,
    pub(crate) vertical_velocity: f32,
    pub(crate) grounded: bool,
    pub(crate) jump_height_h: f32,
    pub(crate) jump_cooldown: f32,
    pub(crate) jump: Option<EnemyJump>,
    pub(crate) behavior: String,
    /// How a flying enemy moves; `None` for one that walks.
    pub(crate) flight: Option<crate::data::FlightConfig>,
    pub(crate) procedural_movement: Option<ProceduralMovementState>,
    pub(crate) preferred_distance_h: Option<f32>,
    pub(crate) attacks: Vec<EnemyAttack>,
    /// The way the enemy looks, and so the way it sees: -1 left, 1 right. An
    /// idle enemy keeps the facing it was spawned with; a chasing one turns
    /// toward the player.
    pub(crate) facing: f32,
    pub(crate) engaged: bool,
    pub(crate) attack_cooldown: f32,
    pub(crate) windup_remaining: f32,
    /// A combo's next hit is due, at the end of a wait this long, over
    /// which its clip runs on to the frame that hit lands on.
    pub(crate) combo_hit_pending: Option<f32>,
    pub(crate) active_attack: usize,
    pub(crate) next_attack: usize,
    pub(crate) hurt_timer: f32,
    /// What is left of the flare a blow that wounded it left on its sprite.
    pub(crate) flash_s: f32,
    pub(crate) knockback_velocity: f32,
    pub(crate) phase_two: Option<(f32, f32)>,
    pub(crate) phase_two_announced: bool,
    /// What it carries of the four powers (`statuses.rs`).
    pub(crate) statuses: Statuses,
    /// Being hauled in by the player's Grab, while it lasts: nothing else
    /// moves it meanwhile.
    pub(crate) hauled: Option<Haul>,
    pub(crate) movement_sound_timer: f32,
    /// What it is held in that is neither an attack nor a flinch, and how
    /// long is left of it.
    pub(crate) stance: Option<(Stance, f32)>,
    /// Its wind-up is the answer to a blow its guard turned aside, rather
    /// than the attack in hand.
    pub(crate) countering: bool,
    /// The blows that have wounded it with no armor up since it last rolled.
    pub(crate) wounds: u8,
    /// Whether it comes apart into more of its type as it falls (its type's
    /// `split`): not once it is itself one of the pieces.
    pub(crate) splits: bool,
}

/// What holds an enemy where a boss's extra clips need it held.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Stance {
    /// Standing while a clip plays out: the sword drawn, the flare of the
    /// second phase, a slam landed, a strike followed through, a guard
    /// lowered unanswered.
    Clip,
    /// The guard of a `parry`, up and waiting for a blow.
    Guard,
    /// Rolling the way `direction` points.
    Roll { direction: f32 },
}

impl EnemyBody {
    /// Holds the enemy where it stands while `clip` of its own sheets plays
    /// once. A type drawn without that clip carries on as it was.
    pub(super) fn play_out(
        &mut self,
        clip: &str,
        sprite: &mut Sprite,
        animation: &mut AnimatedSprite,
        sheets: &SpriteSheets,
    ) {
        let Some(sheet) = sheets.0.get(&format!("{}_{clip}", self.type_id)) else {
            return;
        };
        self.stance = Some((Stance::Clip, sheet.frames as f32 / sheet.fps));
        set_enemy_animation(sprite, animation, sheets, &self.type_id, clip);
    }
}

impl EnemyBody {
    /// The attack it goes for next: the one its turn has come to, unless its
    /// mark stands nearer than that one is thrown from, in which case the
    /// turn passes on. A mark on another floor is only reached by a blink,
    /// so a type that has one goes for it whatever the turn.
    pub(super) fn choose_attack(&self, distance_h: f32, other_level: bool) -> usize {
        // An attack kept for the second phase waits for it.
        let in_phase_two = self
            .phase_two
            .is_some_and(|(threshold, _)| self.health / self.max_health <= threshold);
        let turns = (0..self.attacks.len())
            .map(|step| (self.next_attack + step) % self.attacks.len())
            .filter(|index| in_phase_two || !self.attacks[*index].phase_two_only)
            .collect::<Vec<_>>();
        turns
            .iter()
            .find(|index| other_level && self.attacks[**index].kind == "blink")
            .or_else(|| {
                turns
                    .iter()
                    .find(|index| distance_h >= self.attacks[**index].min_range_h)
            })
            .copied()
            .unwrap_or(self.next_attack)
    }
}

/// A body being hauled in by Grab, from where it stood to in front of the
/// player.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Haul {
    pub(crate) from: Vec2,
    pub(crate) to: Vec2,
    pub(crate) elapsed_s: f32,
}

#[derive(Clone, Copy)]
pub(crate) struct EnemyJump {
    pub(crate) velocity_x: f32,
    pub(crate) slam: bool,
    pub(crate) landed: bool,
}

pub(crate) struct ProceduralMovementState {
    pub(crate) phase_radians: f32,
    pub(crate) bob_height_h: f32,
    pub(crate) cycles_per_h: f32,
    pub(crate) lean_radians: f32,
}

#[derive(Clone)]
pub(crate) struct EnemyAttack {
    pub(crate) kind: String,
    pub(crate) damage: f32,
    pub(crate) hits: u8,
    /// The hitbox's far edge, in H: the attack starts once the player's
    /// hurtbox reaches it.
    pub(crate) reach_h: f32,
    /// The strike's hitbox in world units, from the enemy's feet, facing
    /// right; `None` for projectile attacks.
    pub(crate) hitbox: Option<Rect>,
    pub(crate) projectile_speed_h_s: f32,
    /// The projectile's size in world units.
    pub(crate) projectile_size: Vec2,
    pub(crate) cooldown_s: f32,
    pub(crate) windup_s: f32,
    pub(crate) clip: Option<String>,
    pub(crate) strike_frame: Option<usize>,
    pub(crate) guard: Option<EnemyGuardConfig>,
    /// How far from its mark the attack is started, in H, when that is not
    /// its hitbox's far edge.
    pub(crate) start_range_h: Option<f32>,
    /// The attack is passed over while the mark stands nearer than this.
    pub(crate) min_range_h: f32,
    pub(crate) shockwave: Option<ShockwaveConfig>,
    pub(crate) hazard: Option<HazardConfig>,
    /// The frame of its clip the second of its `hits` lands on.
    pub(crate) second_strike_frame: Option<usize>,
    pub(crate) impact_effect: Option<EffectConfig>,
    pub(crate) strike_effect: Option<EffectConfig>,
    pub(crate) trail_effect: Option<EffectConfig>,
    pub(crate) shot: Option<ShotArt>,
    pub(crate) phase_two_only: bool,
}

impl From<&EnemyAttackConfig> for EnemyAttack {
    fn from(config: &EnemyAttackConfig) -> Self {
        Self {
            kind: config.kind.clone(),
            damage: config.damage.or(config.damage_per_hit).unwrap_or(0.0),
            hits: config.hits.unwrap_or(1),
            reach_h: config.hitbox_h.map_or(1.2, |hitbox| hitbox.right()),
            hitbox: config.hitbox_h.map(|hitbox| {
                Rect::from_corners(
                    Vec2::new(hitbox.x, hitbox.y) * H_WORLD_UNITS,
                    Vec2::new(hitbox.right(), hitbox.top()) * H_WORLD_UNITS,
                )
            }),
            projectile_speed_h_s: config.projectile_speed_h_s.unwrap_or(0.0),
            projectile_size: config.projectile_size_h.map_or(Vec2::ZERO, |size| {
                Vec2::new(size.width, size.height) * H_WORLD_UNITS
            }),
            cooldown_s: config.cooldown_s,
            windup_s: config.windup_s,
            clip: config.clip.clone(),
            strike_frame: config.strike_frame,
            guard: config.guard.clone(),
            start_range_h: config.start_range_h,
            min_range_h: config.min_range_h,
            shockwave: config.shockwave.clone(),
            hazard: config.hazard.clone(),
            second_strike_frame: config.second_strike_frame,
            impact_effect: config.impact_effect.clone(),
            strike_effect: config.strike_effect.clone(),
            trail_effect: config.trail_effect.clone(),
            shot: config.shot.clone(),
            phase_two_only: config.phase_two_only,
        }
    }
}

impl EnemyAttack {
    /// Plays the attack's `impact_effect`, if it has one, on the floor at the
    /// far edge of its strike from `feet`, the way the enemy faces.
    pub(super) fn tear_the_floor(
        &self,
        commands: &mut Commands,
        sheets: &SpriteSheets,
        feet: Vec2,
        facing: f32,
    ) {
        if let Some(effect) = &self.impact_effect {
            play_effect(
                commands,
                sheets,
                &effect.sheet,
                Vec3::new(
                    feet.x + facing * self.reach_h * H_WORLD_UNITS,
                    feet.y + effect.size_h * H_WORLD_UNITS / 2.0,
                    6.0,
                ),
                effect.size_h,
                facing < 0.0,
            );
        }
    }
}

#[derive(Component)]
pub(crate) struct DeadEnemy {
    pub(crate) timer: Timer,
}

#[derive(Component)]
pub(crate) struct EnemyHealthBar {
    pub(crate) enemy: Entity,
    pub(crate) max_health: f32,
}

/// One layer of armor above an enemy's health bar: frame 0 while it holds,
/// then the break animation, after which it despawns.
#[derive(Component)]
pub(crate) struct EnemyShieldIcon {
    pub(crate) enemy: Entity,
    /// Which layer it stands for, counted from 0: it holds while the enemy
    /// has more layers than that, so the last one in the row goes first.
    pub(crate) layer: u8,
    /// Where it sits in the row, from the middle of the health bar.
    pub(crate) offset_x: f32,
    /// Runs once that layer is gone, stepping through the break frames; the
    /// icon despawns when it finishes.
    pub(crate) breaking: Option<Timer>,
    /// The sheet it is drawn from: the type's own `<type>_shield`, or the
    /// shared one.
    pub(crate) sheet: String,
}

#[derive(Component)]
pub(crate) struct EnemyHealthBarBackground {
    pub(crate) enemy: Entity,
}
