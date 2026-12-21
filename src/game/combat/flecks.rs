//! Flecks of the hero's dust: every dust effect is drawn from them, the same
//! tiny dark-violet dashes the hero's body sheds (`player/sheets/`),
//! one art pixel tall and one to three long, so the dust reads as one thing
//! wherever it shows. A fleck is either blown along, slowing, pushed by a
//! wind, or drawn in from one spot to another, quicker as it comes, or
//! crawls about a body; it fades in fast and out slowly.

use super::{kind_effects::CRAWL_STEP, *};

/// The hero's art pixel, in world units: their body is 68 pixels drawn one
/// H tall.
pub(super) const ART_PX: f32 = H_WORLD_UNITS / 68.0;
/// In front of the bodies, under the HUD.
pub(super) const FLECK_Z: f32 = 7.3;

/// How long a crawling fleck rests between two steps.
const CRAWL_EVERY_S: f32 = 0.05;

/// How a fleck moves.
#[derive(Clone, Copy, Debug)]
pub(crate) enum FleckMotion {
    /// Blown along `velocity` (world units a second), losing `drag` of it a
    /// second, and pushed by `wind` (world units a second, each second).
    Drift {
        velocity: Vec2,
        drag: f32,
        wind: Vec2,
    },
    /// Drawn in from `from` to `to`, quicker as it comes.
    Gather { from: Vec2, to: Vec2 },
    /// Crawling a step at a time about `within`, turning a quarter now and
    /// then; `offset` and `within` are measured from the body it is `on`,
    /// which it goes along with, or from the room's corner. One with no
    /// `way` lies where it is.
    Crawl {
        on: Option<Entity>,
        offset: Vec2,
        within: Rect,
        way: Vec2,
        step_in_s: f32,
    },
}

#[derive(Component)]
pub(crate) struct Fleck {
    motion: FleckMotion,
    alpha: f32,
    age_s: f32,
    life_s: f32,
}

/// A fleck's look and life: `length` art pixels long (1 to 3), `color`,
/// as opaque as `alpha` at most, gone after `life_s`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FleckLook {
    /// Art pixels long (1 to 6) and tall (1 or 2).
    pub(crate) length: f32,
    pub(crate) height: f32,
    pub(crate) color: Color,
    pub(crate) alpha: f32,
    pub(crate) life_s: f32,
}

/// Sends a fleck off from `at` (world units, its z the layer it is drawn on).
pub(crate) fn fleck(commands: &mut Commands, at: Vec3, look: FleckLook, motion: FleckMotion) {
    let size = Vec2::new(
        look.length.round().clamp(1.0, 6.0),
        look.height.round().clamp(1.0, 2.0),
    ) * ART_PX;
    commands.spawn((
        Sprite::from_color(look.color.with_alpha(0.0), size),
        Transform::from_translation(at),
        Unlit,
        Fleck {
            motion,
            alpha: look.alpha,
            age_s: 0.0,
            life_s: look.life_s.max(0.05),
        },
        RoomEntity,
    ));
}

/// A spread of values in 0..1 that never bunch up (the golden ratio's
/// sequence), counted on from `seed`: what scatters flecks without drawing
/// on the run's random numbers.
pub(crate) fn scatter(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_add(1);
    (*seed as f32 * 0.618_034 + (*seed as f32 * 0.137).sin() * 0.31)
        .fract()
        .abs()
}

/// Moves every fleck along, fades it, and takes it away once its life is
/// out.
pub(in crate::game) fn move_the_flecks(
    mut commands: Commands,
    time: Res<Time>,
    mut flecks: Query<(Entity, &mut Fleck, &mut Transform, &mut Sprite)>,
    bodies: Query<&Transform, (With<EnemyBody>, Without<Fleck>)>,
    mut seed: Local<u32>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut fleck, mut transform, mut sprite) in &mut flecks {
        fleck.age_s += dt;
        let t = fleck.age_s / fleck.life_s;
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        match &mut fleck.motion {
            FleckMotion::Drift {
                velocity,
                drag,
                wind,
            } => {
                *velocity = *velocity * (1.0 - *drag * dt).max(0.0) + *wind * dt;
                transform.translation += velocity.extend(0.0) * dt;
            }
            FleckMotion::Gather { from, to } => {
                let along = t * t;
                transform.translation = from.lerp(*to, along).extend(transform.translation.z);
            }
            FleckMotion::Crawl {
                on,
                offset,
                within,
                way,
                step_in_s,
            } => {
                *step_in_s -= dt;
                if *step_in_s <= 0.0 && *way != Vec2::ZERO {
                    *step_in_s = CRAWL_EVERY_S;
                    if scatter(&mut seed) < 0.35 {
                        *way = way.perp();
                    }
                    let next = *offset + *way * CRAWL_STEP;
                    if within.contains(next) {
                        *offset = next;
                    } else {
                        *way = -*way;
                    }
                }
                let Ok(stands) = on.map_or(Ok(Vec2::ZERO), |body| {
                    bodies.get(body).map(|body| body.translation.truncate())
                }) else {
                    commands.entity(entity).despawn();
                    continue;
                };
                transform.translation = (stands + *offset).extend(transform.translation.z);
            }
        }
        // In at once, out slowly.
        let shown = (t / 0.08).min(1.0) * (1.0 - t).sqrt();
        sprite.color = sprite.color.with_alpha(fleck.alpha * shown);
    }
}
