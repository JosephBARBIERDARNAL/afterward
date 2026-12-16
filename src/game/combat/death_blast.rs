//! What a body that goes off as it dies leaves where it fell (its type's
//! `death_blast`): a ring as wide as the blast closing in on its edge and
//! pulsing quicker while the fuse burns, then the blast, which wounds
//! whoever is still inside it.

use super::*;
use crate::data::DeathBlastConfig;

/// A fuse burning where a body fell, `elapsed_s` along.
#[derive(Component)]
pub(crate) struct DeathBlast {
    blast: DeathBlastConfig,
    damage: f32,
    elapsed_s: f32,
    /// How bright its light is at the peak of a pulse.
    peak: f32,
    cause: Cause,
}

/// Lights the fuse of every body that goes off as it dies, the frame it
/// falls, at the middle of its body.
pub(in crate::game) fn light_the_fuses(
    mut commands: Commands,
    (data, sheets): (Res<GameData>, Res<SpriteSheets>),
    fallen: Query<(&EnemyBody, &Transform), Added<DeadEnemy>>,
) {
    for (enemy, transform) in &fallen {
        let Some(blast) = data
            .enemies
            .types
            .get(&enemy.type_id)
            .and_then(|profile| profile.death_blast.clone())
        else {
            continue;
        };
        // A stronger type's blast is as much stronger as its blows.
        let damage = blast.damage
            * if enemy.stronger {
                data.gameplay.room_flow.stronger_enemies.damage
            } else {
                1.0
            };
        let light = lighting::Light::from(&lighting::tinted(
            &data.gameplay.lighting.lights.bolt,
            Some(blast.light),
        ));
        let mut fuse = commands.spawn((
            Transform::from_translation(enemy.hurtbox(transform).center().extend(3.7)),
            Visibility::default(),
            light,
            DeathBlast {
                damage,
                elapsed_s: 0.0,
                peak: light.intensity,
                cause: Cause::enemy(&enemy.type_id),
                blast: blast.clone(),
            },
            RoomEntity,
        ));
        if let Some(sheet) = sheets.0.get(&blast.ring) {
            fuse.insert((
                Sprite {
                    custom_size: Some(Vec2::splat(2.0 * blast.radius_h * H_WORLD_UNITS)),
                    ..Sprite::from_atlas_image(
                        sheet.image.clone(),
                        TextureAtlas {
                            layout: sheet.layout.clone(),
                            index: 0,
                        },
                    )
                },
                AnimatedSprite {
                    sheet: blast.ring.clone(),
                    frame: 0,
                    frames: sheet.frames,
                    timer: Timer::from_seconds(1.0 / sheet.fps, TimerMode::Repeating),
                    looping: false,
                },
            ));
        }
    }
}

#[derive(SystemParam)]
pub(in crate::game) struct FuseResources<'w> {
    time: Res<'w, Time>,
    data: Res<'w, GameData>,
    sheets: Res<'w, SpriteSheets>,
    session: ResMut<'w, RunSession>,
    sounds: ResMut<'w, SoundQueue>,
}

/// What is left of a burning fuse: its ring and its light.
type Fuse<'a> = (
    Entity,
    &'a Transform,
    &'a mut DeathBlast,
    &'a mut lighting::Light,
    Option<(&'a mut Sprite, &'a mut AnimatedSprite)>,
);

/// Burns every fuse down: its ring closes in and its light pulses quicker,
/// and once it has burned the body goes off, wounding the player still
/// within its reach. A room already won is only shaken by it.
pub(in crate::game) fn burn_the_fuses(
    mut commands: Commands,
    resources: FuseResources,
    mut players: Query<(&Transform, &mut PlayerBody), Without<DeathBlast>>,
    mut fuses: Query<Fuse, Without<PlayerBody>>,
) {
    let FuseResources {
        time,
        data,
        sheets,
        mut session,
        mut sounds,
    } = resources;
    let Ok((player_transform, mut player)) = players.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let player_box = player_hurtbox(player_transform.translation, &data);
    let won = session.fight_won(&data);
    for (entity, transform, mut fuse, mut light, ring) in &mut fuses {
        fuse.elapsed_s += dt;
        let fuse_s = fuse.blast.fuse_s;
        let progress = (fuse.elapsed_s / fuse_s).min(1.0);
        // Three pulses a second at first, twelve as it goes off.
        let phase = std::f32::consts::TAU * fuse.elapsed_s * (3.0 + 4.5 * progress);
        let pulse = 0.5 + 0.5 * phase.cos();
        light.intensity = fuse.peak * (0.35 + 0.65 * pulse) * (0.6 + 0.8 * progress);
        if let Some((mut sprite, mut animation)) = ring {
            let frame = progress * animation.frames.saturating_sub(1) as f32;
            animation.hold_frame(&mut sprite, usize::try_from(frame as i64).unwrap_or(0));
            sprite.color.set_alpha(0.55 + 0.45 * pulse);
        }
        if fuse.elapsed_s < fuse_s {
            continue;
        }
        let middle = transform.translation.truncate();
        let blast = &fuse.blast.blast;
        play_effect(
            &mut commands,
            &sheets,
            &blast.sheet,
            middle.extend(6.0),
            blast.size_h,
            false,
        );
        lighting::flare(
            &mut commands,
            middle,
            &data.gameplay.lighting.lights.power,
            Some(Color::from(fuse.blast.light)),
        );
        sounds.push_at(SoundCue::FireBurst, middle.x);
        commands.spawn(impact::Impact {
            freeze_s: 0.0,
            shake_h: data.gameplay.player.melee.impact.heavy_shake_h,
            along: Vec2::ZERO,
            hold_s: 0.0,
        });
        let nearest = middle.clamp(player_box.min, player_box.max);
        if !won && nearest.distance(middle) <= fuse.blast.radius_h * H_WORLD_UNITS {
            apply_player_damage(
                PlayerDamageResources {
                    commands: &mut commands,
                    data: &data,
                    session: &mut session,
                    sounds: &mut sounds,
                },
                PlayerDamageTarget {
                    player: &mut player,
                    transform: player_transform,
                    along: player_transform.translation.truncate() - middle,
                },
                fuse.damage,
                (None, fuse.cause.clone()),
            );
        }
        commands.entity(entity).despawn();
    }
}
