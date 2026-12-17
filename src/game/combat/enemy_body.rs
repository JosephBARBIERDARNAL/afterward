//! Enemy bodies, their attacks, and their health bars.

use super::*;
use crate::data::{
    AmbushConfig, BeamConfig, BossPhase, BurrowConfig, DiveConfig, EffectConfig, EnemyGuardConfig,
    EnemyMovement, ExposeConfig, FlareConfig, FoldConfig, FrontGuardConfig, HazardConfig,
    HearingConfig, HeavyBlowConfig, LurkConfig, OpeningConfig, PerchConfig, PullConfig, RainConfig,
    RollingConfig, ShellConfig, ShockwaveConfig, ShotArt, ShotSound, SmokeConfig, StickConfig,
};

#[derive(Component)]
pub(crate) struct EnemyBody {
    pub(crate) type_id: EnemyTypeId,
    /// Its slot's stronger type (`room_flow.stronger_enemies`).
    pub(crate) stronger: bool,
    pub(crate) material: EnemyMaterial,
    /// The layers of armor still up. Each soaks one ordinary blow, and while
    /// any is left a hit does not interrupt the enemy.
    pub(crate) armor: u8,
    pub(crate) health: f32,
    pub(crate) max_health: f32,
    pub(crate) movement_speed_h_s: f32,
    pub(crate) home_y: f32,
    pub(crate) feet_offset: f32,
    /// The gap under a hovering body, in world units.
    pub(crate) hover: f32,
    pub(crate) visible_top_offset: f32,
    /// The hurtbox's width and height, in world units (see `hitboxes.rs`).
    pub(crate) hurtbox_size: Vec2,
    pub(crate) vertical_velocity: f32,
    pub(crate) grounded: bool,
    pub(crate) jump_height_h: f32,
    pub(crate) jump_cooldown: f32,
    pub(crate) jump: Option<EnemyJump>,
    /// How it gets about the room.
    pub(crate) movement: EnemyMovement,
    /// The way its body stands out from the face its feet are on: up, but
    /// for a wall walker holding to a side or an underside.
    pub(crate) up: Vec2,
    /// A wall walker held to the faces it runs along rather than by gravity.
    pub(crate) clinging: bool,
    /// A climber's haul up a ledge's side, while it lasts.
    pub(crate) climb: Option<Climb>,
    /// How it waits clinging to undersides (its type's `ambush`).
    pub(crate) ambush: Option<AmbushConfig>,
    /// The underside it clings to, or springs up onto, while it does.
    pub(crate) hang: Option<Hang>,
    /// Blows pass through it but while it attacks or flinches.
    pub(crate) intangible: bool,
    /// How it hides and strikes out of hiding (its type's `lurk`).
    pub(crate) lurk: Option<LurkConfig>,
    /// How it hunts by sound (its type's `hearing`).
    pub(crate) hearing: Option<HearingConfig>,
    /// Hidden, waiting for someone to come in reach.
    pub(crate) lurking: bool,
    /// Standing in smoke (`smoke.rs`), drawn at this alpha with its health
    /// bar hidden.
    pub(crate) veiled: Option<f32>,
    /// The shell it keeps shut but while it attacks (its type's `shell`).
    pub(crate) shell: Option<ShellConfig>,
    /// The front blows glance off (its type's `front_guard`).
    pub(crate) front_guard: Option<FrontGuardConfig>,
    /// How it travels under the floor (its type's `burrow`).
    pub(crate) burrow: Option<BurrowConfig>,
    /// Where it is with the floor, for a burrower.
    pub(crate) burrowed: Burrowed,
    /// How it turns edge-on now and then (its type's `fold`).
    pub(crate) fold: Option<FoldConfig>,
    /// A flier spent by its attack, sinking to the floor and hanging there
    /// within reach: how long it hangs once down.
    pub(crate) lull_s: Option<f32>,
    pub(crate) behavior: String,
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
    /// Where a ground hazard was aimed when its wind-up began.
    pub(crate) attack_target: Option<Vec2>,
    /// A combo's next hit is due, at the end of a wait this long, over
    /// which its clip runs on to the frame that hit lands on.
    pub(crate) combo_hit_pending: Option<f32>,
    pub(crate) active_attack: usize,
    pub(crate) next_attack: usize,
    pub(crate) hurt_timer: f32,
    /// What is left of the flare a blow that wounded it left on its sprite.
    pub(crate) flash_s: f32,
    pub(crate) knockback_velocity: f32,
    /// The threshold and cooldown multiplier of each phase past its first,
    /// in the order it turns through them.
    pub(crate) phases: Vec<(f32, f32)>,
    /// How many of those turns it has already made and announced.
    pub(crate) phases_announced: usize,
    /// The order it throws its attacks in, one line per phase and its first
    /// phase's first: each names places in `attacks`.
    pub(crate) cycles: Vec<Vec<usize>>,
    /// How far through its turn into its next phase it is, while that
    /// lasts (`phase_shift.rs`): nothing else moves it or hurts it meanwhile.
    pub(crate) phase_shift_s: Option<f32>,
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
    /// The last blow that wounded it, for a training target to answer
    /// (`training.rs`): whoever reads it takes it.
    pub(crate) last_blow: Option<LandedBlow>,
}

/// A blow as it landed on a body: what threw it, whether it was a critical
/// hit, what it dealt and the way it went.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LandedBlow {
    pub(crate) source: super::blows::BlowSource,
    pub(crate) critical: bool,
    pub(crate) damage: f32,
    pub(crate) along: Vec2,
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
    /// Left open by a blow that missed (its attack's `open_on_miss`).
    Open,
    /// Shut into a ball and rolling along the outlines toward `toward`
    /// (its attack's `rolls`); `struck` once it has rolled into someone.
    Rolling { toward: Vec2, struck: bool },
    /// Turning edge-on, edge-on, and turning back (its type's `fold`).
    Folded,
    /// Diving the way `along` points (its attack's `dive`); `struck` once
    /// it has wounded someone.
    Diving { along: Vec2, struck: bool },
    /// Gliding back up from a dive.
    Gliding,
    /// Redrawing a fallen body from its `remains` (`redraw.rs`).
    Redrawing { remains: Entity },
}

/// Where a burrower is with the floor (its type's `burrow`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Burrowed {
    /// Up in the open, where it is hit as anything else.
    #[default]
    Up,
    /// Digging in: still in the open until its `burrow` clip is through.
    Digging,
    /// Under the floor, a mound nothing reaches, until it comes up.
    Under,
}

impl EnemyBody {
    /// A target to try blows on (`training.rs`), not a foe: it never
    /// fights, never moves by itself, and keeps no room from clearing.
    pub(crate) fn training(&self) -> bool {
        self.behavior == "training"
    }

    /// Blows pass through it: its type is solid only while it attacks, and
    /// it is neither winding up, striking, following through nor flinching
    /// from a blow that caught it so.
    pub(crate) fn untouchable(&self) -> bool {
        self.burrowed == Burrowed::Under
            || self.edge_on()
            || self.intangible
                && self.windup_remaining == 0.0
                && self.combo_hit_pending.is_none()
                && self.hurt_timer == 0.0
                && !matches!(self.stance, Some((Stance::Clip, _)))
    }

    /// Turned fully edge-on, where blows pass it by.
    pub(crate) fn edge_on(&self) -> bool {
        self.fold.is_some_and(|fold| {
            matches!(self.stance, Some((Stance::Folded, left_s))
                if (fold.turn_s..=fold.turn_s + fold.hold_s).contains(&left_s))
        })
    }

    /// Blows glance off it: its type keeps a shell shut but while it
    /// attacks, and it is neither winding up, striking, following through
    /// nor flinching from a blow that caught it open.
    pub(crate) fn shut(&self) -> bool {
        self.shell.is_some()
            && self.windup_remaining == 0.0
            && self.combo_hit_pending.is_none()
            && self.hurt_timer == 0.0
            && !matches!(self.stance, Some((Stance::Clip, _)))
    }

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
    /// Where in this phase's order it throws next: the place in the cycle,
    /// and the attack standing there. An attack whose range rules it out is
    /// passed over for the next in the cycle, and the cycle picks up from
    /// wherever it was left. One that never moves (`stationary`) also passes
    /// over what would not reach its mark from where it stands, the mark's
    /// half width `reach_slack_h` counted in, rather than wait on it, and a
    /// shot at a mark it does not see (`sees`).
    pub(super) fn choose_attack(
        &self,
        distance_h: f32,
        (other_level, sees): (bool, bool),
        reach_slack_h: f32,
    ) -> (usize, usize) {
        let cycle = self.cycle();
        if cycle.is_empty() {
            return (self.next_attack, self.active_attack);
        }
        let turns = (0..cycle.len())
            .map(|step| (self.next_attack + step) % cycle.len())
            .filter_map(|place| {
                cycle
                    .get(place)
                    .and_then(|&index| self.attacks.get(index).map(|attack| (place, index, attack)))
            })
            .collect::<Vec<_>>();
        // A blink is how it reaches another floor, so it comes before the
        // order when the player is standing on one: unless it blinks to a
        // perch, which is a floor of its own choosing.
        turns
            .iter()
            .find(|(_, _, attack)| other_level && attack.kind == "blink" && attack.perch.is_none())
            .or_else(|| {
                turns.iter().find(|(_, _, attack)| {
                    distance_h >= attack.min_range_h
                        && (self.movement != EnemyMovement::Stationary
                            || (distance_h
                                <= attack.start_range_h.unwrap_or(attack.reach_h) + reach_slack_h
                                && (sees || !attack.kind.contains("projectile"))))
                })
            })
            .or(turns.first())
            .map_or(
                (self.next_attack, self.active_attack),
                |(place, index, _)| (*place, *index),
            )
    }

    /// The order it throws its attacks in, in the phase it is fighting.
    pub(super) fn cycle(&self) -> &[usize] {
        self.cycles
            .get(self.phase().index())
            .or_else(|| self.cycles.first())
            .map_or(&[][..], Vec::as_slice)
    }

    /// How many phases past its first its health has taken it into.
    pub(crate) fn phases_reached(&self) -> usize {
        let fraction = self.health / self.max_health;
        self.phases
            .iter()
            .take_while(|(threshold, _)| fraction <= *threshold)
            .count()
    }

    /// The phase it is fighting.
    pub(crate) fn phase(&self) -> BossPhase {
        BossPhase::at(self.phases_reached())
    }

    /// What the phase it is fighting does to the wait between its attacks.
    pub(crate) fn cooldown_multiplier(&self) -> f32 {
        self.phases_reached()
            .checked_sub(1)
            .and_then(|last| self.phases.get(last))
            .map_or(1.0, |(_, multiplier)| *multiplier)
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
    pub(crate) shot_sound: Option<ShotSound>,
    pub(crate) cooldown_s: f32,
    pub(crate) windup_s: f32,
    pub(crate) clip: Option<String>,
    pub(crate) strike_frame: Option<usize>,
    pub(crate) lock_facing: bool,
    pub(crate) animated_telegraph: bool,
    pub(crate) guard: Option<EnemyGuardConfig>,
    /// How far from its mark the attack is started, in H, when that is not
    /// its hitbox's far edge.
    pub(crate) start_range_h: Option<f32>,
    /// The attack is passed over while the mark stands nearer than this.
    pub(crate) min_range_h: f32,
    pub(crate) shockwave: Option<ShockwaveConfig>,
    pub(crate) hazard: Option<HazardConfig>,
    pub(crate) rain: Option<RainConfig>,
    /// A blink's least distance from its mark where it comes back, in H.
    pub(crate) lands_apart_h: Option<f32>,
    /// A blink that comes back mirrored across the room's middle.
    pub(crate) lands_mirrored: bool,
    /// A blink that comes back on a floor that sees its mark.
    pub(crate) perch: Option<PerchConfig>,
    pub(crate) heavy: Option<HeavyBlowConfig>,
    pub(crate) open_on_miss: Option<OpeningConfig>,
    pub(crate) exposes: Option<ExposeConfig>,
    pub(crate) pull: Option<PullConfig>,
    pub(crate) sticks: Option<StickConfig>,
    /// What a shot thrown in an arc falls under, in world units.
    pub(crate) lob_gravity: Option<f32>,
    pub(crate) impact_effect: Option<EffectConfig>,
    pub(crate) strike_effect: Option<EffectConfig>,
    pub(crate) second_strike_frame: Option<usize>,
    pub(crate) trail_effect: Option<EffectConfig>,
    pub(crate) shot: Option<ShotArt>,
    pub(crate) beam: Option<BeamConfig>,
    pub(crate) rolls: Option<RollingConfig>,
    pub(crate) dive: Option<DiveConfig>,
    /// The opening it leaves once the blow has landed, in place of its
    /// clip's own leftover frames.
    pub(crate) recovery_s: Option<f32>,
    pub(crate) noise_h: Option<f32>,
    pub(crate) flare: Option<FlareConfig>,
    pub(crate) smoke: Option<SmokeConfig>,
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
            shot_sound: config.shot_sound,
            cooldown_s: config.cooldown_s,
            windup_s: config.windup_s,
            clip: config.clip.clone(),
            strike_frame: config.strike_frame,
            lock_facing: config.lock_facing,
            animated_telegraph: config.animated_telegraph,
            guard: config.guard.clone(),
            start_range_h: config.start_range_h,
            min_range_h: config.min_range_h,
            shockwave: config.shockwave.clone(),
            hazard: config.hazard.clone(),
            rain: config.rain.clone(),
            lands_apart_h: config.lands_apart_h,
            lands_mirrored: config.lands_mirrored,
            perch: config.perch,
            heavy: config.heavy,
            open_on_miss: config.open_on_miss,
            exposes: config.exposes,
            pull: config.pull,
            sticks: config.sticks,
            lob_gravity: config
                .lob_gravity_h_s2
                .map(|gravity| gravity * H_WORLD_UNITS),
            impact_effect: config.impact_effect.clone(),
            strike_effect: config.strike_effect.clone(),
            second_strike_frame: config.second_strike_frame,
            trail_effect: config.trail_effect.clone(),
            shot: config.shot.clone(),
            beam: config.beam,
            rolls: config.rolls,
            dive: config.dive,
            recovery_s: config.recovery_s,
            noise_h: config.noise_h,
            flare: config.flare.clone(),
            smoke: config.smoke.clone(),
        }
    }
}

impl EnemyAttack {
    /// The same attack dealing `times` its damage, its shockwave's and
    /// what it brings down too.
    pub(crate) fn scaled(mut self, times: f32) -> Self {
        self.damage *= times;
        if let Some(wave) = &mut self.shockwave {
            wave.damage *= times;
        }
        if let Some(damage) = self.rain.as_mut().and_then(|rain| rain.damage.as_mut()) {
            *damage *= times;
        }
        self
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
    pub(crate) offset: Vec2,
}

/// How faint a body that blows pass through is drawn.
const UNTOUCHABLE_ALPHA: f32 = 0.4;

/// Draws a body blows pass through faint, and solid again while it attacks
/// or flinches, so the opening is seen as it comes; a lurker faint while
/// it hides; a body in smoke all but unseen; and a shut shell in its tint, in
/// its own colours once it opens.
pub(in crate::game) fn fade_the_untouchable(
    mut enemies: Query<(&EnemyBody, &mut Sprite), Without<DeadEnemy>>,
) {
    for (enemy, mut sprite) in &mut enemies {
        if let Some(shell) = enemy.shell {
            let tint = Color::from(shell.tint);
            if enemy.shut() && enemy.flash_s == 0.0 {
                sprite.color = tint;
            } else if sprite.color == tint {
                sprite.color = Color::WHITE;
            }
        }
        // A lurker is drawn faint while it hides, and whole from the moment
        // it starts its strike: coming out of hiding is its warning.
        if let Some(lurk) = enemy.lurk {
            sprite
                .color
                .set_alpha(if enemy.lurking { lurk.alpha } else { 1.0 });
        }
        if enemy.intangible {
            let alpha = if enemy.untouchable() {
                UNTOUCHABLE_ALPHA
            } else {
                1.0
            };
            sprite.color.set_alpha(alpha);
        }
        // In smoke, it is all but unseen until it attacks.
        if let Some(alpha) = enemy.veiled {
            sprite.color.set_alpha(alpha);
        }
    }
}
