//! Bodies that retrace the hero's steps (a type's `retrace`, Chapter 9's
//! Quickmere): from the moment one is after the hero it keeps their path,
//! and goes along it `delay_s` behind them, jumps and dashes and all, held
//! up by nothing but the path. Drops mark the path it has still to take.

use std::collections::VecDeque;

use super::*;
use crate::data::RetraceConfig;

/// A retracing body's hold on the hero's path.
pub(crate) struct Retracing {
    /// Seconds since it took up the path, the clock the path keeps.
    clock: f32,
    /// The hero's feet, oldest first, and when they stood there.
    path: VecDeque<(f32, Vec2)>,
    /// How far along the path it has come, once it has joined it.
    pub(super) at: Option<f32>,
    /// The hero's path walked since a drop last marked it, in H.
    unmarked_h: f32,
}

impl Retracing {
    /// Where the hero's feet were at `at` of the path.
    fn feet_at(&self, at: f32) -> Option<Vec2> {
        let after = self.path.iter().position(|(when, _)| *when >= at);
        match after {
            Some(0) => self.path.front().map(|(_, feet)| *feet),
            Some(index) => {
                let (before_at, before) = *self.path.get(index - 1)?;
                let (after_at, after) = *self.path.get(index)?;
                let share = (at - before_at) / (after_at - before_at).max(f32::EPSILON);
                Some(before.lerp(after, share))
            }
            None => self.path.back().map(|(_, feet)| *feet),
        }
    }
}

/// A drop marking where the hero went, until the body retracing them has
/// passed there.
#[derive(Component)]
pub(crate) struct PathDrop {
    pub(crate) enemy: Entity,
    at: f32,
}

/// Keeps the hero's path for every retracing body after them, every frame
/// whatever the body is doing, marks it with drops and wipes up the drops
/// the body has passed.
pub(in crate::game) fn keep_the_paths(
    mut commands: Commands,
    (time, data, sheets): (Res<Time>, Res<GameData>, Res<SpriteSheets>),
    players: Query<(&Transform, &PlayerBody)>,
    mut enemies: Query<(Entity, &EnemyBody, &mut EnemyMind), Without<DeadEnemy>>,
    drops: Query<(Entity, &PathDrop)>,
) {
    let dt = time.delta_secs().min(0.05);
    let hero = players
        .single()
        .ok()
        .filter(|(_, player)| player.dying_s.is_none())
        .map(|(transform, _)| transform.translation.truncate() - Vec2::Y * 0.5 * H_WORLD_UNITS);
    for (entity, enemy, mut mind) in &mut enemies {
        let Some(config) = data
            .enemies
            .types
            .get(&enemy.type_id)
            .and_then(|profile| profile.retrace.as_ref())
        else {
            continue;
        };
        let (Some(feet), true) = (hero, enemy.engaged && enemy.health > 0.0) else {
            continue;
        };
        let retracing = mind.retracing.get_or_insert_with(|| Retracing {
            clock: 0.0,
            path: VecDeque::new(),
            at: None,
            unmarked_h: f32::INFINITY,
        });
        retracing.clock += dt;
        let walked = retracing
            .path
            .back()
            .map_or(0.0, |(_, last)| last.distance(feet) / H_WORLD_UNITS);
        retracing.unmarked_h += walked;
        retracing.path.push_back((retracing.clock, feet));
        if retracing.unmarked_h >= config.drop_every_h {
            retracing.unmarked_h = 0.0;
            drop(
                &mut commands,
                &sheets,
                config,
                (entity, retracing.clock),
                feet,
            );
        }
        // What it has gone past is let go, all but the point behind it.
        let kept_from = retracing.at.unwrap_or(retracing.clock - config.delay_s);
        while retracing
            .path
            .get(1)
            .is_some_and(|(when, _)| *when <= kept_from)
        {
            retracing.path.pop_front();
        }
    }
    for (drop, path_drop) in &drops {
        let passed = enemies
            .get(path_drop.enemy)
            .ok()
            .filter(|(_, enemy, _)| enemy.health > 0.0)
            .and_then(|(_, _, mind)| mind.retracing.as_ref())
            .is_none_or(|retracing| retracing.at.is_some_and(|at| at >= path_drop.at));
        if passed {
            commands.entity(drop).despawn();
        }
    }
}

fn drop(
    commands: &mut Commands,
    sheets: &SpriteSheets,
    config: &RetraceConfig,
    (enemy, at): (Entity, f32),
    feet: Vec2,
) {
    let Some(sheet) = sheets.0.get(&config.drop.sheet) else {
        return;
    };
    commands.spawn((
        Sprite {
            custom_size: Some(
                sheet.frame_size * config.drop.size_h * H_WORLD_UNITS / sheet.frame_size.y,
            ),
            ..Sprite::from_atlas_image(
                sheet.image.clone(),
                TextureAtlas {
                    layout: sheet.layout.clone(),
                    index: 0,
                },
            )
        },
        Transform::from_translation(
            (feet + Vec2::Y * config.drop.size_h * H_WORLD_UNITS / 2.0).extend(3.7),
        ),
        AnimatedSprite {
            sheet: config.drop.sheet.clone(),
            frame: 0,
            frames: sheet.frames,
            timer: Timer::from_seconds(1.0 / sheet.fps, TimerMode::Repeating),
            looping: true,
        },
        PathDrop { enemy, at },
        Unlit,
        RoomEntity,
    ));
}

/// What a retracing body did this frame.
pub(super) enum Retraced {
    /// It went along the path, this far across.
    Went(f32),
    /// It stood where it was on the path, or waited to join it.
    Stood,
}

/// Takes a retracing body along the hero's path: it joins it once it is
/// `delay_s` long, coming up out of the floor on it, then goes along it
/// toward `delay_s` behind the hero, `catch_up` times as fast while it is
/// further behind than that, and not at all while the hero is in its reach.
pub(super) fn go_along(
    commands: &mut Commands,
    sheets: &SpriteSheets,
    config: &RetraceConfig,
    (enemy, mind, transform): (&mut EnemyBody, &mut EnemyMind, &mut Transform),
    (in_reach, dt): (bool, f32),
) -> Retraced {
    let Some(retracing) = mind.retracing.as_mut() else {
        return Retraced::Stood;
    };
    let due = retracing.clock - config.delay_s;
    let feet = Vec2::new(
        transform.translation.x,
        enemy.home_y - enemy.feet_offset - enemy.hover,
    );
    let at = match retracing.at {
        Some(at) if in_reach => at,
        Some(at) => (at + config.catch_up * dt).min(due).max(at),
        None if due >= 0.0 => {
            // It sinks where it stands and comes up on the path.
            let Some(joined) = retracing.feet_at(due) else {
                return Retraced::Stood;
            };
            for spot in [feet, joined] {
                play_effect(
                    commands,
                    sheets,
                    &config.rise.sheet,
                    (spot + Vec2::Y * config.rise.size_h * H_WORLD_UNITS / 2.0).extend(6.0),
                    config.rise.size_h,
                    false,
                );
            }
            due
        }
        None => return Retraced::Stood,
    };
    retracing.at = Some(at);
    let Some(next) = retracing.feet_at(at) else {
        return Retraced::Stood;
    };
    // Nothing holds it up but the path.
    enemy.clinging = true;
    enemy.grounded = true;
    enemy.vertical_velocity = 0.0;
    enemy.knockback_velocity = 0.0;
    enemy.jump = None;
    transform.translation.x = next.x;
    enemy.home_y = next.y + enemy.feet_offset + enemy.hover;
    transform.translation.y = enemy.home_y;
    transform.rotation = Quat::IDENTITY;
    let across = next.x - feet.x;
    if next.distance(feet) > 0.01 {
        Retraced::Went(across)
    } else {
        Retraced::Stood
    }
}
