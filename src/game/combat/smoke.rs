//! Smoke a shot billows into where it bursts (its attack's `smoke`): a cloud
//! that stands a while, and every body in it is all but unseen, its health
//! bar hidden, but for the moment it attacks.

use super::*;
use crate::data::SmokeConfig;

/// Carried by a shot that bursts into smoke.
#[derive(Component)]
pub(crate) struct Smokes(pub(crate) SmokeConfig);

/// A cloud standing where a shot burst, its middle at its transform.
#[derive(Component)]
pub(crate) struct Smoke {
    radius: f32,
    alpha: f32,
    left_s: f32,
    fade_s: f32,
}

impl Smoke {
    /// Billows the cloud a shot carried out where it burst at `end`, over the
    /// floor under it.
    pub(super) fn billow(
        commands: &mut Commands,
        sheets: &SpriteSheets,
        smoke: &SmokeConfig,
        (end, floor): (Vec2, Option<f32>),
    ) {
        let middle = Vec2::new(
            end.x,
            floor.map_or(end.y, |floor| floor + smoke.lift_h * H_WORLD_UNITS),
        );
        let cloud = Smoke {
            radius: smoke.radius_h * H_WORLD_UNITS,
            alpha: smoke.alpha,
            left_s: smoke.lasts_s,
            fade_s: smoke.fade_s,
        };
        // In front of the bodies, which it hides behind it.
        let mut spawned = commands.spawn((
            Transform::from_translation(middle.extend(6.2)),
            cloud,
            RoomEntity,
        ));
        match sheets.0.get(&smoke.cloud.sheet) {
            Some(sheet) => {
                spawned.insert((
                    Sprite {
                        custom_size: Some(
                            sheet.frame_size * smoke.cloud.size_h * H_WORLD_UNITS
                                / sheet.frame_size.y,
                        ),
                        ..Sprite::from_atlas_image(
                            sheet.image.clone(),
                            TextureAtlas {
                                layout: sheet.layout.clone(),
                                index: 0,
                            },
                        )
                    },
                    AnimatedSprite {
                        sheet: smoke.cloud.sheet.clone(),
                        frame: 0,
                        frames: sheet.frames,
                        timer: Timer::from_seconds(1.0 / sheet.fps, TimerMode::Repeating),
                        looping: true,
                    },
                ));
            }
            None => {
                spawned.insert(Visibility::default());
            }
        }
    }

    /// Whether `area` stands in it.
    fn hides(&self, middle: Vec2, area: Rect) -> bool {
        area.center().distance(middle) <= self.radius
    }
}

/// Thins out and takes away the clouds, and hides every body standing in
/// one, but while it attacks.
pub(in crate::game) fn hide_in_the_smoke(
    mut commands: Commands,
    time: Res<Time>,
    mut clouds: Query<(Entity, &mut Smoke, &Transform, Option<&mut Sprite>)>,
    mut enemies: Query<(&mut EnemyBody, &Transform, &mut Sprite, Has<DeadEnemy>), Without<Smoke>>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut cloud, _, sprite) in &mut clouds {
        cloud.left_s -= dt;
        if cloud.left_s <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        // It comes in at once and thins out over its last moments.
        if let Some(mut sprite) = sprite {
            let thinning = (cloud.left_s / cloud.fade_s.max(f32::EPSILON)).min(1.0);
            sprite.color.set_alpha(thinning);
        }
    }
    for (mut enemy, transform, mut sprite, dead) in &mut enemies {
        let body = enemy.hurtbox(transform);
        // A body falling is seen to fall.
        let veiled = clouds
            .iter()
            .filter(|(_, cloud, ..)| cloud.left_s > 0.0)
            .filter(|(_, cloud, at, _)| cloud.hides(at.translation.truncate(), body))
            .map(|(_, cloud, ..)| cloud.alpha)
            .reduce(f32::min)
            .filter(|_| !dead && !enemy.busy());
        if enemy.veiled != veiled {
            // Out of the smoke, it is seen whole again: `fade_the_untouchable`
            // draws it faint while it stays in.
            if veiled.is_none() {
                sprite.color.set_alpha(1.0);
            }
            enemy.veiled = veiled;
        }
    }
}
