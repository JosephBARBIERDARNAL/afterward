//! How an ambusher (a type's `ambush` in `enemies/enemy_types.yaml`) waits
//! for the player: it springs up from its floor onto a platform's underside,
//! clings there upside down, creeps along it toward them, and lets go to
//! come down on them with its attack as they pass under. Knocked off by a
//! blow, or tired of waiting, it drops to the floor and hunts there a while.

use std::f32::consts::PI;

use super::*;
use crate::data::AmbushConfig;

/// How far apart the spots along its floor it looks up from are.
const STEP: f32 = 0.25 * H_WORLD_UNITS;

/// The underside an ambusher clings to, in world units: its height, and the
/// stretch of it its feet may go along.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hang {
    y: f32,
    left: f32,
    right: f32,
    /// Its spring up onto it while that lasts: where its feet left from,
    /// where on the underside they go, and how long it has been in the air.
    leap: Option<(Vec2, f32, f32)>,
}

impl EnemyBody {
    /// Clinging to an underside, its spring up onto it over.
    pub(crate) fn hanging(&self) -> bool {
        self.hang.is_some_and(|hang| hang.leap.is_none())
    }

    /// Where its feet are on the underside it clings to.
    pub(super) fn hanging_feet(&self, transform: &Transform) -> Option<Vec2> {
        self.hang
            .filter(|hang| hang.leap.is_none())
            .map(|hang| Vec2::new(transform.translation.x, hang.y))
    }
}

/// Whether a body `height` tall hangs clear of every platform with its feet
/// on an underside at `feet`.
fn fits(surfaces: &Platforms, feet: Vec2, height: f32) -> bool {
    !surfaces.overlap(Rect::new(
        feet.x - HALF_BODY_WIDTH + 1.0,
        feet.y - height,
        feet.x + HALF_BODY_WIDTH - 1.0,
        feet.y - 2.0,
    ))
}

/// The underside an ambusher standing with its feet at `feet` springs up
/// onto: the lowest one over a spot of its floor within `search_h`, between
/// the two heights of `height_h` above its feet and with a clear way up,
/// the one coming nearest `toward_x` first. `height` is its body's.
pub(super) fn underside(
    surfaces: &Platforms,
    feet: Vec2,
    ambush: &AmbushConfig,
    toward_x: f32,
    height: f32,
) -> Option<Hang> {
    let [low, high] = ambush.height_h.map(|height_h| height_h * H_WORLD_UNITS);
    let search = ambush.search_h * H_WORLD_UNITS;
    let steps = (2.0 * search / STEP).ceil() as i32;
    (0..=steps)
        .filter_map(|step| {
            let x = feet.x - search + step as f32 * STEP;
            // The lowest platform over the spot is the one it would meet.
            let platform = surfaces
                .0
                .iter()
                .filter(|platform| {
                    platform.left < x + HALF_BODY_WIDTH
                        && platform.right > x - HALF_BODY_WIDTH
                        && platform.bottom > feet.y + 2.0
                })
                .min_by(|first, second| first.bottom.total_cmp(&second.bottom))?;
            let rise = platform.bottom - feet.y;
            // Only a platform standing square has an underside to cling to.
            if platform.tilt.is_some() || !(low..=high).contains(&rise) {
                return None;
            }
            let (left, right) = (
                platform.left + HALF_BODY_WIDTH,
                platform.right - HALF_BODY_WIDTH,
            );
            if left > right {
                return None;
            }
            let to = Vec2::new(x.clamp(left, right), platform.bottom);
            let set_off = feet + Vec2::Y * 0.5 * H_WORLD_UNITS;
            (fits(surfaces, to, height)
                && !surfaces.blocks_sight(set_off, to - Vec2::Y * 0.5 * height))
            .then_some(Hang {
                y: platform.bottom,
                left,
                right,
                leap: Some((feet, to.x, 0.0)),
            })
        })
        .min_by(|first, second| {
            let off = |hang: &Hang| hang.leap.map_or(f32::MAX, |(_, x, _)| (x - toward_x).abs());
            off(first).total_cmp(&off(second))
        })
}

/// Sets a body hanging upside down with its feet at `feet`.
fn hang_at(enemy: &mut EnemyBody, transform: &mut Transform, feet: Vec2) {
    transform.rotation = Quat::from_rotation_z(PI);
    transform.translation.x = feet.x;
    transform.translation.y = feet.y - enemy.feet_offset;
    enemy.home_y = transform.translation.y;
}

/// Carries its spring up onto an underside on by `dt`: it rises along a
/// straight line, turning over in the second half, and clings once there.
pub(super) fn spring_on(
    enemy: &mut EnemyBody,
    transform: &mut Transform,
    (sprite, animation, sheets): (&mut Sprite, &mut AnimatedSprite, &SpriteSheets),
    leap_s: f32,
    dt: f32,
) {
    let Some(mut hang) = enemy.hang else {
        return;
    };
    let Some((from, to_x, elapsed_s)) = hang.leap else {
        return;
    };
    // Held up by itself the whole way, and shoved by nothing.
    enemy.grounded = true;
    enemy.clinging = true;
    enemy.vertical_velocity = 0.0;
    enemy.knockback_velocity = 0.0;
    enemy.jump = None;
    let elapsed_s = elapsed_s + dt;
    let done = (elapsed_s / leap_s.max(f32::EPSILON)).min(1.0);
    let to = Vec2::new(to_x, hang.y);
    if (to_x - from.x).abs() > 1.0 {
        enemy.facing = (to_x - from.x).signum();
    }
    if done >= 1.0 {
        hang.leap = None;
        enemy.hang = Some(hang);
        enemy.up = Vec2::NEG_Y;
        hang_at(enemy, transform, to);
        sprite.flip_x = enemy.facing > 0.0;
        set_enemy_animation(sprite, animation, sheets, &enemy.type_id, "idle");
        return;
    }
    hang.leap = Some((from, to_x, elapsed_s));
    enemy.hang = Some(hang);
    let rise = 1.0 - (1.0 - done).powi(2);
    let feet = from.lerp(to, rise);
    // Over in the second half, head first the way it goes.
    let turned = ((done - 0.5) * 2.0).clamp(0.0, 1.0) * PI * -enemy.facing;
    transform.rotation = Quat::from_rotation_z(turned);
    let up = (transform.rotation * Vec3::Y).truncate();
    let middle = feet + up * enemy.feet_offset;
    transform.translation.x = middle.x;
    transform.translation.y = middle.y;
    enemy.home_y = middle.y;
    sprite.flip_x = enemy.facing < 0.0;
    set_enemy_animation(sprite, animation, sheets, &enemy.type_id, "jump");
}

/// Whether the player, their feet at `mark_feet` and their body `mark`, is
/// under a body hanging with its middle at `middle` from `hang`: within
/// `drop_within_h` of it across, below it, and in its sight.
pub(super) fn under(
    surfaces: &Platforms,
    (middle, ambush): (Vec2, &AmbushConfig),
    mark_feet: Vec2,
    mark: Rect,
) -> bool {
    (mark_feet.x - middle.x).abs() <= ambush.drop_within_h * H_WORLD_UNITS
        && mark_feet.y < middle.y
        && !surfaces.blocks_sight(middle, mark.center())
}

/// Creeps along its underside toward `toward_x` at `speed` for `dt`, as far
/// as the underside goes and no further than the body fits. Returns whether
/// it moved.
pub(super) fn creep(
    enemy: &mut EnemyBody,
    transform: &mut Transform,
    surfaces: &Platforms,
    toward_x: f32,
    (speed, dt): (f32, f32),
) -> bool {
    let Some(hang) = enemy.hang else {
        return false;
    };
    let x = transform.translation.x;
    let goal = toward_x.clamp(hang.left, hang.right);
    let next = x + (goal - x).clamp(-speed * dt, speed * dt);
    if (toward_x - x).abs() > 1.0 {
        enemy.facing = (toward_x - x).signum();
    }
    let moved =
        (next - x).abs() > 0.01 && fits(surfaces, Vec2::new(next, hang.y), enemy.hurtbox_size.y);
    hang_at(
        enemy,
        transform,
        Vec2::new(if moved { next } else { x }, hang.y),
    );
    moved
}

/// Lets go of its underside, or of its spring up to one: it falls, turning
/// upright, carried across at `velocity_x`, and lands its attack where it
/// comes down when `slam`.
pub(super) fn let_go(enemy: &mut EnemyBody, transform: &Transform, velocity_x: f32, slam: bool) {
    enemy.hang = None;
    enemy.up = Vec2::Y;
    enemy.clinging = false;
    enemy.grounded = false;
    enemy.vertical_velocity = 0.0;
    enemy.home_y = transform.translation.y;
    enemy.jump = Some(EnemyJump {
        velocity_x,
        slam,
        landed: false,
    });
}

/// How fast across it drops from `feet` to land on a mark standing at
/// `mark_feet`, under `gravity`, no faster than `air_speed`.
pub(super) fn drop_velocity(feet: Vec2, mark_feet: Vec2, gravity: f32, air_speed: f32) -> f32 {
    let fall_s = (2.0 * (feet.y - mark_feet.y).max(H_WORLD_UNITS) / gravity).sqrt();
    ((mark_feet.x - feet.x) / fall_s).clamp(-air_speed, air_speed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(left: f32, right: f32, bottom: f32, top: f32) -> PlatformSurface {
        PlatformSurface {
            left: left * H_WORLD_UNITS,
            right: right * H_WORLD_UNITS,
            bottom: bottom * H_WORLD_UNITS,
            top: top * H_WORLD_UNITS,
            footstep: FootstepSound::Stone,
            tilt: None,
        }
    }

    const AMBUSH: AmbushConfig = AmbushConfig {
        height_h: [2.0, 4.5],
        search_h: 4.0,
        leap_s: 0.4,
        drop_within_h: 1.0,
        wait_s: 3.0,
    };

    #[test]
    fn it_springs_onto_the_lowest_underside_in_reach_nearest_the_player() {
        let floor = block(0.0, 30.0, 0.0, 1.0);
        let near = block(2.0, 6.0, 4.0, 4.5);
        let toward = block(9.0, 13.0, 4.5, 5.0);
        let too_high = block(14.0, 18.0, 8.0, 8.5);
        let surfaces = Platforms(vec![&floor, &near, &toward, &too_high]);
        let feet = Vec2::new(8.0, 1.0) * H_WORLD_UNITS;
        let hang = underside(
            &surfaces,
            feet,
            &AMBUSH,
            16.0 * H_WORLD_UNITS,
            0.4 * H_WORLD_UNITS,
        )
        .expect("an underside within reach");
        assert!(
            (hang.y - 4.5 * H_WORLD_UNITS).abs() < 0.01,
            "the one toward the player"
        );
        let (_, to_x, _) = hang.leap.expect("it springs up to it");
        assert!(to_x > 9.0 * H_WORLD_UNITS && to_x <= 12.0 * H_WORLD_UNITS);
        assert!(
            underside(
                &surfaces,
                Vec2::new(26.0, 1.0) * H_WORLD_UNITS,
                &AMBUSH,
                0.0,
                0.4
            )
            .is_none(),
            "nothing to cling to out in the open"
        );
    }
}
