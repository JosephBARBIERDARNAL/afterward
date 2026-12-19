//! What an enemy does before it notices anyone (`enemies.idle_life`): it
//! walks up and down its floor near where it stood, stops, and looks the
//! other way now and then, so it may turn round onto a player sneaking up
//! at its back. Noticing them, it starts.

use super::mind::Idle;
use super::*;
use crate::data::{EffectConfig, EnemyMovement};

/// The world an idle enemy wanders in this frame.
pub(super) struct Surroundings<'a> {
    pub(super) data: &'a GameData,
    pub(super) sheets: &'a SpriteSheets,
    pub(super) surfaces: &'a Platforms<'a>,
    pub(super) random: &'a mut RandomState,
    pub(super) room_width: f32,
    pub(super) dt: f32,
}

/// The body that wanders.
pub(super) struct Wanderer<'a> {
    pub(super) enemy: &'a mut EnemyBody,
    pub(super) mind: &'a mut EnemyMind,
    pub(super) transform: &'a mut Transform,
    pub(super) sprite: &'a mut Sprite,
    pub(super) animation: &'a mut AnimatedSprite,
}

/// A number drawn evenly between the two ends of `span`.
fn between(random: &mut RandomState, span: [f32; 2]) -> f32 {
    span[0] + random.roll() * (span[1] - span[0])
}

/// One frame of an idle enemy's life: standing, or walking its patrol.
pub(super) fn wander(world: Surroundings, body: Wanderer) {
    let Surroundings {
        data,
        sheets,
        surfaces,
        random,
        room_width,
        dt,
    } = world;
    let Wanderer {
        enemy,
        mind,
        transform,
        sprite,
        animation,
    } = body;
    let idle = &data.enemies.idle_life;
    let patrol_h = data
        .enemies
        .types
        .get(&enemy.type_id)
        .and_then(|profile| profile.patrol_h)
        .unwrap_or(idle.patrol_h);
    // A boss waits where it stands for whoever comes.
    if patrol_h <= 0.0
        || enemy.behavior == "boss"
        || enemy.movement == EnemyMovement::Stationary
        // A wall walker left on a side or an underside stays there.
        || enemy.up.y < 0.7
        || !enemy.grounded
    {
        return;
    }
    mind.idle = match mind.idle {
        Idle::Standing { left_s } if left_s - dt > 0.0 => Idle::Standing {
            left_s: left_s - dt,
        },
        Idle::Standing { .. } => {
            if random.roll() < idle.look_back_chance {
                // A look over its shoulder, and a while longer standing.
                enemy.facing = -enemy.facing;
                Idle::Standing {
                    left_s: between(random, idle.pause_s),
                }
            } else {
                // Back toward its post once it has strayed half its patrol,
                // or on either way otherwise.
                let from_post = transform.translation.x - mind.post_x;
                let direction = if from_post.abs() > patrol_h * H_WORLD_UNITS / 2.0 {
                    -from_post.signum()
                } else if random.roll() < 0.5 {
                    -1.0
                } else {
                    1.0
                };
                Idle::Walking {
                    direction,
                    left_s: between(random, idle.walk_s),
                }
            }
        }
        Idle::Walking { direction, left_s } => {
            let feet = Vec2::new(transform.translation.x, enemy.home_y - enemy.feet_offset);
            let speed = enemy.movement_speed_h_s * idle.pace * H_WORLD_UNITS;
            let next_x = surfaces.blocked_x(
                feet.x,
                (feet.x + direction * speed * dt)
                    .clamp(HALF_BODY_WIDTH, room_width - HALF_BODY_WIDTH),
                feet.y,
            );
            let margin = direction * data.enemies.jumping.ledge_margin_h * H_WORLD_UNITS;
            let keeps_its_floor = surfaces.standing_on(next_x + margin, feet.y).is_some();
            let within_patrol = (next_x - mind.post_x).abs() <= patrol_h * H_WORLD_UNITS;
            let moved = (next_x - feet.x).abs() > f32::EPSILON;
            if left_s <= dt || !keeps_its_floor || !within_patrol || !moved {
                Idle::Standing {
                    left_s: between(random, idle.pause_s),
                }
            } else {
                transform.translation.x = next_x;
                enemy.facing = direction;
                Idle::Walking {
                    direction,
                    left_s: left_s - dt,
                }
            }
        }
    };
    sprite.flip_x = enemy.facing < 0.0;
    let action = if matches!(mind.idle, Idle::Walking { .. }) {
        "walk"
    } else {
        "idle"
    };
    set_enemy_animation(sprite, animation, sheets, &enemy.type_id, action);
}

/// Noticing the player, it starts: a hop where it stands, and the alert over
/// its head.
pub(super) fn startle(
    commands: &mut Commands,
    data: &GameData,
    sheets: &SpriteSheets,
    enemy: &mut EnemyBody,
    transform: &Transform,
) {
    let idle = &data.enemies.idle_life;
    if enemy.behavior == "boss" {
        return;
    }
    // A flier and a wall walker, held up by themselves, do not hop, nor
    // does one in the air, or one lying hidden.
    if idle.startle_hop_h > 0.0
        && enemy.grounded
        && !enemy.lurking
        && !matches!(
            enemy.movement,
            EnemyMovement::Fly | EnemyMovement::Drift | EnemyMovement::WallWalk
        )
        // Nor does one clinging to an underside.
        && enemy.up.y > 0.7
    {
        let gravity = data.gameplay.player.gravity_h_s2 * H_WORLD_UNITS;
        enemy.vertical_velocity = (2.0 * gravity * idle.startle_hop_h * H_WORLD_UNITS).sqrt();
        enemy.grounded = false;
        enemy.jump = Some(EnemyJump {
            velocity_x: 0.0,
            slam: false,
            landed: false,
        });
    }
    over_its_head(commands, sheets, enemy, transform, &idle.alert_effect);
}

/// Losing the player it hunted by sound, it shows it: `lost_effect` over its
/// head, and it goes back to waiting where it stands.
pub(super) fn lose(
    commands: &mut Commands,
    data: &GameData,
    sheets: &SpriteSheets,
    (enemy, mind): (&mut EnemyBody, &mut EnemyMind),
    transform: &Transform,
) {
    enemy.engaged = false;
    enemy.lurking = enemy.lurk.is_some();
    mind.heard = None;
    mind.post_x = transform.translation.x;
    mind.idle = Idle::Standing { left_s: 0.0 };
    over_its_head(
        commands,
        sheets,
        enemy,
        transform,
        &data.enemies.idle_life.lost_effect,
    );
}

/// The air left between the health bar, or the shields over it, and what is
/// shown over an enemy's head.
const OVER_ITS_HEAD_GAP: f32 = 3.0;

fn over_its_head(
    commands: &mut Commands,
    sheets: &SpriteSheets,
    enemy: &EnemyBody,
    transform: &Transform,
    effect: &EffectConfig,
) {
    // It stands clear over the health bar and any shields above it, so it
    // never reads as part of them.
    let above = if enemy.armor > 0 {
        SHIELD_OFFSET_Y + SHIELD_HEIGHT / 2.0
    } else {
        ENEMY_BAR_RISE + ENEMY_BAR_SIZE.y
    };
    let head = transform.translation.truncate()
        + Vec2::Y * (enemy.visible_top_offset + above + OVER_ITS_HEAD_GAP);
    play_effect(
        commands,
        sheets,
        &effect.sheet,
        (head + Vec2::Y * effect.size_h * H_WORLD_UNITS / 2.0).extend(6.0),
        effect.size_h,
        false,
    );
}
