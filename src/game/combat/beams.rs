//! The ray a `beam` attack sweeps across the room (Chapter 5's Heliograph).
//! Over the thrower's wind-up a faint line shows where it will start; then
//! it lights and swings from its first angle to its last, and back when it
//! returns, as far as the first platform in its way, wounding whoever it
//! crosses once a sweep. It goes out with its thrower's attack: killed or
//! knocked out of its wind-up, the thrower takes its beam with it.

use bevy::sprite::Anchor;

use super::*;
use crate::data::BeamConfig;

/// How far along its way the beam is looked down for a platform, at most.
const STEP: f32 = 0.1 * H_WORLD_UNITS;
/// How bright the line is over the wind-up, at its brightest.
const WARNING_ALPHA: f32 = 0.9;
/// How much thicker the lit beam is drawn than its warning line.
const LIT_WIDTH: f32 = 3.0;

#[derive(Component)]
pub(crate) struct Beam {
    pub(crate) thrower: Entity,
    pub(crate) config: BeamConfig,
    pub(crate) damage: f32,
    /// The way the thrower faced as it wound up: -1 left, 1 right.
    pub(crate) facing: f32,
    /// How long the warning shows before it lights.
    pub(crate) warn_s: f32,
    pub(crate) elapsed_s: f32,
    /// It has wounded someone this sweep.
    pub(crate) struck: bool,
    pub(crate) cause: Cause,
}

impl Beam {
    /// How long it burns once lit.
    pub(crate) fn burn_s(config: &BeamConfig) -> f32 {
        config.sweep_s * if config.returns { 2.0 } else { 1.0 }
    }

    /// The way it points `elapsed_s` into its life, from its muzzle.
    fn direction(&self) -> Vec2 {
        let BeamConfig {
            from_deg,
            to_deg,
            sweep_s,
            returns,
            ..
        } = self.config;
        let lit_s = (self.elapsed_s - self.warn_s).max(0.0);
        let there = (lit_s / sweep_s).min(if returns { 2.0 } else { 1.0 });
        let swept = if there > 1.0 { 2.0 - there } else { there };
        let degrees = from_deg + (to_deg - from_deg) * swept;
        let along = Vec2::from_angle(degrees.to_radians());
        Vec2::new(along.x * self.facing, along.y)
    }
}

/// Starts a beam `thrower` will sweep once its wind-up of `warn_s` is over.
pub(super) fn aim_the_beam(
    commands: &mut Commands,
    (thrower, facing): (Entity, f32),
    (config, damage, warn_s): (BeamConfig, f32, f32),
    cause: Cause,
) {
    let color = Color::from(config.color);
    commands.spawn((
        Transform::from_xyz(0.0, 0.0, 6.2),
        Sprite::from_color(color.with_alpha(0.0), Vec2::ONE),
        Anchor::CENTER_LEFT,
        Beam {
            thrower,
            config,
            damage,
            facing,
            warn_s,
            elapsed_s: 0.0,
            struck: false,
            cause,
        },
        RoomEntity,
    ));
}

#[derive(SystemParam)]
pub(in crate::game) struct BeamResources<'w> {
    time: Res<'w, Time>,
    data: Res<'w, GameData>,
    session: ResMut<'w, RunSession>,
    sounds: ResMut<'w, SoundQueue>,
}

type BeamsQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Beam,
        &'static mut Transform,
        &'static mut Sprite,
        Option<&'static mut lighting::Light>,
    ),
    (Without<PlayerBody>, Without<EnemyBody>),
>;

pub(in crate::game) fn sweep_the_beams(
    mut commands: Commands,
    resources: BeamResources,
    mut players: Query<(&Transform, &mut PlayerBody), Without<EnemyBody>>,
    throwers: Query<(&EnemyBody, &Transform), Without<PlayerBody>>,
    platforms: Query<&PlatformSurface>,
    mut beams: BeamsQuery,
) {
    let BeamResources {
        time,
        data,
        mut session,
        mut sounds,
    } = resources;
    let Ok((player_transform, mut player)) = players.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let surfaces = Platforms(platforms.iter().collect());
    let room = data
        .rooms
        .get(&session.room_id)
        .map_or(Vec2::splat(40.0), |room| {
            Vec2::new(room.size.width_h, room.size.height_h)
        })
        * H_WORLD_UNITS;
    let player_box = player_hurtbox(player_transform.translation, &data);
    for (entity, mut beam, mut transform, mut sprite, light) in &mut beams {
        beam.elapsed_s += dt;
        let warning = beam.elapsed_s < beam.warn_s;
        // It lasts while its thrower winds up and then stands in its sweep.
        let thrower = throwers.get(beam.thrower).ok().filter(|(enemy, _)| {
            enemy.health > 0.0
                && if warning {
                    enemy.windup_remaining > 0.0
                } else {
                    matches!(enemy.stance, Some((Stance::Clip, _)))
                }
        });
        let Some((enemy, enemy_transform)) =
            thrower.filter(|_| beam.elapsed_s < beam.warn_s + Beam::burn_s(&beam.config))
        else {
            commands.entity(entity).despawn();
            continue;
        };
        let feet = Vec2::new(
            enemy_transform.translation.x,
            enemy.home_y - enemy.feet_offset - enemy.hover,
        );
        let muzzle = feet
            + Vec2::new(
                beam.facing * beam.config.muzzle_h.x_h,
                beam.config.muzzle_h.y_h,
            ) * H_WORLD_UNITS;
        let direction = beam.direction();
        // As far as the first platform, or the room's edge.
        let longest = room.length();
        let mut length = 0.0;
        while length < longest {
            let point = muzzle + direction * (length + STEP);
            if surfaces.overlap(Rect::from_center_size(point, Vec2::splat(2.0)))
                || !Rect::from_corners(Vec2::ZERO, room).contains(point)
            {
                break;
            }
            length += STEP;
        }
        let width = beam.config.width_h * H_WORLD_UNITS;
        transform.translation.x = muzzle.x;
        transform.translation.y = muzzle.y;
        transform.rotation = Quat::from_rotation_z(direction.to_angle());
        let color = Color::from(beam.config.color);
        if warning {
            // The warning line brightens and flickers as the light gathers.
            let gathered = beam.elapsed_s / beam.warn_s.max(f32::EPSILON);
            let flicker = 0.75 + 0.25 * (beam.elapsed_s * 40.0).sin();
            sprite.color = color.with_alpha(WARNING_ALPHA * gathered * flicker);
            sprite.custom_size = Some(Vec2::new(length, width));
            continue;
        }
        sprite.color = color.mix(&Color::WHITE, 0.5);
        sprite.custom_size = Some(Vec2::new(length, width * LIT_WIDTH));
        // It lights the room along its way.
        let reach_h = direction * length / H_WORLD_UNITS;
        match light {
            Some(mut light) => light.reach_h = reach_h,
            None => {
                let lights = &data.gameplay.lighting.lights;
                let mut light =
                    lighting::Light::from(&lighting::tinted(&lights.bolt, Some(beam.config.color)));
                light.offset_h = Vec2::ZERO;
                light.reach_h = reach_h;
                commands.entity(entity).insert(light);
                sounds.push(SoundCue::EnemyAttack(audio::EnemySoundStyle::from(
                    &enemy.type_id,
                )));
            }
        }
        if beam.struck {
            continue;
        }
        let reached = player_box.inflate(width * LIT_WIDTH / 2.0);
        let steps = (length / STEP).ceil();
        let crosses = std::iter::successors(Some(0.0_f32), |step| Some(step + 1.0))
            .take_while(|step| *step <= steps)
            .any(|step| reached.contains(muzzle + direction * step * STEP));
        if crosses {
            let hurt = apply_player_damage(
                PlayerDamageResources {
                    commands: &mut commands,
                    data: &data,
                    session: &mut session,
                    sounds: &mut sounds,
                },
                PlayerDamageTarget {
                    player: &mut player,
                    transform: player_transform,
                    along: direction.perp() * -beam.facing,
                },
                beam.damage,
                (Some(beam.thrower), beam.cause.clone()),
            );
            beam.struck = hurt == Hurt::Taken;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_sweeps_from_its_first_angle_to_its_last_and_back() {
        let mut beam = Beam {
            thrower: Entity::PLACEHOLDER,
            config: BeamConfig {
                muzzle_h: crate::data::SpawnPosition { x_h: 0.0, y_h: 0.0 },
                from_deg: -90.0,
                to_deg: 0.0,
                sweep_s: 1.0,
                returns: true,
                width_h: 0.1,
                color: "#FFFFFF".parse().expect("a colour"),
            },
            damage: 1.0,
            facing: -1.0,
            warn_s: 0.5,
            elapsed_s: 0.0,
            struck: false,
            cause: Cause::enemy(&"heliograph".parse().expect("a type")),
        };
        assert!(
            beam.direction().abs_diff_eq(Vec2::NEG_Y, 1e-4),
            "straight down"
        );
        beam.elapsed_s = 1.5;
        assert!(
            beam.direction().abs_diff_eq(Vec2::NEG_X, 1e-4),
            "ahead of it, the way it faces"
        );
        beam.elapsed_s = 2.5;
        assert!(beam.direction().abs_diff_eq(Vec2::NEG_Y, 1e-4), "and back");
    }
}
