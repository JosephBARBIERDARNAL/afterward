//! Scraps of paper gathering into and scattering from chapter six's bodies.
use super::random::RandomState;
use super::*;
use crate::data::PaperScrapsConfig;

#[derive(Component)]
pub(super) struct Scrap {
    from: Vec2,
    to: Vec2,
    age: f32,
    duration: f32,
    spin: f32,
}

pub(super) fn scatter(
    commands: &mut Commands,
    random: &mut RandomState,
    config: &PaperScrapsConfig,
    at: Vec2,
    gathering: bool,
    duration: f32,
) {
    for _ in 0..config.count {
        let inside = at + Vec2::new(random.roll() - 0.5, random.roll() - 0.5) * H_WORLD_UNITS;
        let outside = inside
            + Vec2::from_angle(random.roll() * std::f32::consts::TAU)
                * config.spread_h
                * H_WORLD_UNITS
                * (0.5 + random.roll() * 0.5);
        let (from, to) = if gathering {
            (outside, inside)
        } else {
            (inside, outside)
        };
        commands.spawn((
            Sprite::from_color(
                Color::from(config.color),
                Vec2::new(config.size_h, config.size_h * (0.4 + random.roll() * 0.5))
                    * H_WORLD_UNITS,
            ),
            Transform::from_translation(from.extend(9.0)),
            Scrap {
                from,
                to,
                age: 0.0,
                duration: duration.max(0.01),
                spin: (random.roll() - 0.5) * 12.0,
            },
            world::RoomEntity,
        ));
    }
}

pub(super) fn move_scraps(
    mut commands: Commands,
    time: Res<Time>,
    mut scraps: Query<(Entity, &mut Scrap, &mut Transform, &mut Sprite)>,
) {
    for (entity, mut scrap, mut transform, mut sprite) in &mut scraps {
        scrap.age += time.delta_secs();
        let t = (scrap.age / scrap.duration).min(1.0);
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation = scrap.from.lerp(scrap.to, t).extend(9.0);
        transform.rotation = Quat::from_rotation_z(scrap.spin * t);
        sprite.color = sprite
            .color
            .with_alpha((t * 5.0).min((1.0 - t) * 4.0).min(1.0));
    }
}
