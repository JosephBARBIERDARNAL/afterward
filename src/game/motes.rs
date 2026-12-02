//! Motes: specks of light drifting from one spot to another along a curve,
//! which staged moments are dressed with — the air the bonus item draws in,
//! the sparks rising off a body that comes apart, the spell rising into a
//! summoned enemy. Each fades in, travels, and fades out as it arrives: a
//! fine speck, drawn out along its way the faster it goes, flickering as an
//! ember does.

use super::*;

/// The least and most a mote measures across, in H: one or two art pixels
/// of a body. Each draws its own between them.
const MOTE_SIZE_H: [f32; 2] = [0.022, 0.04];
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

/// How a mote looks: `size_h` across, and flickering from `flicker`
/// (radians) on. `Mote::send` gives each one its own; inserting another
/// changes it.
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
        // Its size and flicker drawn from where it goes and how long it takes,
        // so the many sent together differ without a random state to hand.
        let seed =
            ((from.x * 12.989 + from.y * 78.233 + to.x * 37.719 + to.y * 4.581 + life_s * 93.989)
                .sin()
                * 43_758.547)
                .fract()
                .abs();
        let [least, most] = MOTE_SIZE_H;
        let size_h = least + (most - least) * seed;
        let flicker = (seed * 7.0).fract() * std::f32::consts::TAU;
        commands
            .spawn((
                Sprite::from_color(color.with_alpha(0.0), Vec2::splat(size_h * H_WORLD_UNITS)),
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
                Speck::new(size_h, flicker),
                RoomEntity,
            ))
            .id()
    }
}

/// Moves every mote along its way, and takes it away once it has arrived.
pub(super) fn drift_the_motes(
    mut commands: Commands,
    time: Res<Time>,
    mut motes: Query<(Entity, &mut Mote, &mut Transform, &mut Sprite, &mut Speck)>,
) {
    for (entity, mut mote, mut transform, mut sprite, mut speck) in &mut motes {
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
        // Drawn out along its way the faster it goes, and flickering.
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
        let flicker = 0.65 + 0.35 * (mote.elapsed_s * 31.0 + speck.flicker).sin();
        let alpha = (t / 0.15).min((1.0 - t) / 0.35).clamp(0.0, 1.0) * flicker;
        sprite.color = sprite.color.with_alpha(alpha);
    }
}
