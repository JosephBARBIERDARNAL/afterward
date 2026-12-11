//! A climber hauling itself up a ledge's side (`movement: climb`): it rises
//! along the side to the top, then pulls itself over the lip, its `climb`
//! clip spread over the whole of it. `routes.rs` finds the ledges worth
//! climbing; tuned from `movement.climb` of `enemies/enemy_types.yaml`.

use super::*;
use crate::data::EnemyClimbConfig;

/// A climb under way, in world units.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Climb {
    /// Where its middle rises, against the ledge's side.
    pub(super) wall_x: f32,
    /// Where its feet start, and where they stand once over the lip.
    pub(super) from_y: f32,
    pub(super) landing: Vec2,
    pub(super) elapsed_s: f32,
    pub(super) rise_s: f32,
    pub(super) pull_over_s: f32,
}

impl Climb {
    pub(super) fn up(feet: Vec2, landing: Vec2, config: &EnemyClimbConfig) -> Self {
        Self {
            wall_x: feet.x,
            from_y: feet.y,
            landing,
            elapsed_s: 0.0,
            rise_s: (landing.y - feet.y).max(0.0) / (config.speed_h_s * H_WORLD_UNITS),
            pull_over_s: config.pull_over_s,
        }
    }

    /// How far through it is, from 0 to 1.
    fn progress(&self) -> f32 {
        (self.elapsed_s / (self.rise_s + self.pull_over_s)).clamp(0.0, 1.0)
    }

    /// Where its feet are now.
    fn feet(&self) -> Vec2 {
        if self.elapsed_s < self.rise_s {
            let rise = self.elapsed_s / self.rise_s.max(f32::EPSILON);
            Vec2::new(
                self.wall_x,
                self.from_y + (self.landing.y - self.from_y) * rise,
            )
        } else {
            let over = ((self.elapsed_s - self.rise_s) / self.pull_over_s.max(f32::EPSILON))
                .clamp(0.0, 1.0);
            Vec2::new(
                self.wall_x + (self.landing.x - self.wall_x) * over,
                self.landing.y,
            )
        }
    }
}

/// Carries a climb on by `dt`: the body is set where the climb has it, and
/// standing on the top once it is over.
pub(super) fn climb_on(
    enemy: &mut EnemyBody,
    transform: &mut Transform,
    sprite: &mut Sprite,
    animation: &mut AnimatedSprite,
    sheets: &SpriteSheets,
    dt: f32,
) {
    let Some(mut climb) = enemy.climb else {
        return;
    };
    climb.elapsed_s += dt;
    let feet = climb.feet();
    transform.translation.x = feet.x;
    enemy.home_y = feet.y + enemy.feet_offset + enemy.hover;
    transform.translation.y = enemy.home_y;
    transform.rotation = Quat::IDENTITY;
    enemy.knockback_velocity = 0.0;
    enemy.vertical_velocity = 0.0;
    enemy.facing = (climb.landing.x - climb.wall_x).signum();
    sprite.flip_x = enemy.facing < 0.0;
    set_enemy_animation(sprite, animation, sheets, &enemy.type_id, "climb");
    let frame = climb.progress() * animation.frames as f32;
    animation.hold_frame(sprite, usize::try_from(frame as i64).unwrap_or(0));
    if climb.progress() >= 1.0 {
        enemy.climb = None;
        enemy.grounded = true;
        enemy.jump_cooldown = 0.0;
    } else {
        enemy.climb = Some(climb);
    }
}
