//! Motes: specks of light drifting from one spot to another along a curve,
//! which staged moments are dressed with — the air the bonus item draws in,
//! the sparks rising off a body that comes apart, the spell rising into a
//! summoned enemy. Each fades in, travels, and fades out as it arrives.

use super::*;

/// How big a mote is, in H: about one art pixel of a body.
const MOTE_SIZE_H: f32 = 0.08;
/// Above the bodies and the dark between two rooms (`crossing::Iris`),
/// under the HUD.
const MOTE_Z: f32 = 9.6;

#[derive(Component)]
pub(crate) struct Mote {
    from: Vec2,
    to: Vec2,
    /// How far it turns about where it is going on the way, in radians: a
    /// spiral when large, a curve when small.
    swirl: f32,
    /// Sucked in — slow, then faster — rather than flung off and slowing.
    gathering: bool,
    life_s: f32,
    elapsed_s: f32,
}

/// A finer mote, `size_h` across: drawn out along its way the faster it
/// goes, and flickering as an ember does, from `flicker` (radians) on.
#[derive(Component)]
pub(crate) struct Speck {
    size_h: f32,
    flicker: f32,
    last: Option<Vec2>,
}

impl Speck {
    pub(crate) fn new(size_h: f32, flicker: f32) -> Self {
        Self {
            size_h,
            flicker,
            last: None,
        }
    }
}

/// How long a speck's streak is, as the seconds of its way it shows.
const SPECK_STREAK_S: f32 = 0.03;

impl Mote {
    /// Moves the mote's whole way by `by`: what the dark between two rooms
    /// carries over keeps its place on screen as the camera jumps.
    pub(crate) fn shift(&mut self, by: Vec2) {
        self.from += by;
        self.to += by;
    }

    /// Sends the mote to `to` instead, still from where it set off: a mote
    /// drawn into someone moving, aimed at them every frame, keeps after them.
    pub(crate) fn aim(&mut self, to: Vec2) {
        self.to = to;
    }

    /// Sends a mote of `color` from `from` to `to` (world units) over
    /// `life_s`, once `delay_s` have passed, turning `swirl` radians about `to`
    /// on the way. Gives the mote's entity.
    pub(crate) fn send(
        commands: &mut Commands,
        (from, to): (Vec2, Vec2),
        swirl: f32,
        gathering: bool,
        (delay_s, life_s): (f32, f32),
        color: Color,
    ) -> Entity {
        commands
            .spawn((
                Sprite::from_color(
                    color.with_alpha(0.0),
                    Vec2::splat(MOTE_SIZE_H * H_WORLD_UNITS),
                ),
                Transform::from_translation(from.extend(MOTE_Z)),
                Unlit,
                Mote {
                    from,
                    to,
                    swirl,
                    gathering,
                    life_s: life_s.max(f32::EPSILON),
                    // Counted up from below zero, it waits out its delay unseen
                    // where it sets off from.
                    elapsed_s: -delay_s.max(0.0),
                },
                RoomEntity,
            ))
            .id()
    }
}

/// Moves every mote along its way, and takes it away once it has arrived.
pub(super) fn drift_the_motes(
    mut commands: Commands,
    time: Res<Time>,
    mut motes: Query<(
        Entity,
        &mut Mote,
        &mut Transform,
        &mut Sprite,
        Option<&mut Speck>,
    )>,
) {
    for (entity, mut mote, mut transform, mut sprite, speck) in &mut motes {
        mote.elapsed_s += time.delta_secs();
        let t = (mote.elapsed_s / mote.life_s).clamp(0.0, 1.0);
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let along = if mote.gathering {
            t * t
        } else {
            1.0 - (1.0 - t) * (1.0 - t)
        };
        let offset =
            Vec2::from_angle(mote.swirl * along).rotate((mote.from - mote.to) * (1.0 - along));
        let at = mote.to + offset;
        transform.translation = at.extend(MOTE_Z);
        let mut alpha = (t / 0.15).min((1.0 - t) / 0.35).clamp(0.0, 1.0);
        if let Some(mut speck) = speck {
            let size = speck.size_h * H_WORLD_UNITS;
            let step = speck.last.map_or(Vec2::ZERO, |last| at - last);
            speck.last = Some(at);
            let speed = step.length() / time.delta_secs().max(f32::EPSILON);
            sprite.custom_size = Some(Vec2::new(
                (size + speed * SPECK_STREAK_S).min(size * 5.0),
                size,
            ));
            if step != Vec2::ZERO {
                transform.rotation = Quat::from_rotation_z(step.to_angle());
            }
            alpha *= 0.65 + 0.35 * (mote.elapsed_s * 31.0 + speck.flicker).sin();
        }
        sprite.color = sprite.color.with_alpha(alpha);
    }
}
