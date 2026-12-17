//! Bodies left alive grow old (Chapter 8, `aging` and a type's
//! `ages_into`): `after_s` after one came into the room it turns into its
//! elder form where it stands, keeping its share of health, its armor and
//! whether it was after the hero.
//! Over the last `warn_s` it pulses toward the elder's colour, faster as its
//! time runs out, with a sign over its head running out with it. It turns
//! only once it is on its feet in the open, between two attacks.

use std::f32::consts::TAU;

use super::*;
use crate::data::{EnemySpawnConfig, Facing, SpawnPosition, SpawnedEnemy};

/// The sign over a body about to age, running out with its time.
#[derive(Component)]
pub(crate) struct AgingSign {
    enemy: Entity,
}

#[derive(SystemParam)]
pub(in crate::game) struct AgingResources<'w> {
    time: Res<'w, Time>,
    data: Res<'w, GameData>,
    sheets: Res<'w, SpriteSheets>,
    session: Res<'w, RunSession>,
    sounds: ResMut<'w, SoundQueue>,
}

type Aging<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static EnemyBody,
        &'static mut EnemyMind,
        &'static Transform,
        &'static mut Sprite,
    ),
    (Without<DeadEnemy>, Without<Arriving>, Without<AgingSign>),
>;

type Signs<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static AgingSign,
        &'static mut Transform,
        &'static mut Sprite,
        &'static mut AnimatedSprite,
    ),
    Without<EnemyBody>,
>;

/// Ages every body that ages, warns of it, and turns those whose time is up.
pub(in crate::game) fn age_the_living(
    mut commands: Commands,
    resources: AgingResources,
    players: Query<&PlayerBody>,
    mut enemies: Aging,
    mut signs: Signs,
) {
    let AgingResources {
        time,
        data,
        sheets,
        session,
        mut sounds,
    } = resources;
    // Once the hero is down or the room won, nothing grows old any more.
    let fight_over = players
        .single()
        .map_or(true, |player| player.dying_s.is_some())
        || session.fight_won(&data);
    let aging = &data.enemies.aging;
    let dt = time.delta_secs().min(0.05);
    let tint = Color::from(aging.tint).to_srgba();
    for (entity, enemy, mut mind, transform, mut sprite) in &mut enemies {
        let Some(elder) = data
            .enemies
            .types
            .get(&enemy.type_id)
            .and_then(|profile| profile.ages_into.as_ref())
            .filter(|_| enemy.health > 0.0 && !fight_over)
        else {
            continue;
        };
        mind.age_s += dt;
        let left_s = aging.after_s - mind.age_s;
        if left_s > aging.warn_s {
            continue;
        }
        let nearness = (1.0 - left_s / aging.warn_s).clamp(0.0, 1.0);
        // It pulses toward the elder's colour, faster and deeper as its time
        // runs out, but while it is lit by a wound or winding up.
        if enemy.flash_s == 0.0 && enemy.windup_remaining == 0.0 {
            let pulse = 0.5 - 0.5 * (mind.age_s * TAU * (1.5 + 4.5 * nearness)).cos();
            let depth = pulse * (0.3 + 0.55 * nearness);
            sprite.color = Color::srgba(
                1.0 + (tint.red - 1.0) * depth,
                1.0 + (tint.green - 1.0) * depth,
                1.0 + (tint.blue - 1.0) * depth,
                sprite.color.alpha(),
            );
        }
        let over_head = transform.translation.truncate()
            + Vec2::Y
                * (enemy.visible_top_offset + (0.35 + aging.sign.size_h / 2.0) * H_WORLD_UNITS);
        if !signs.iter().any(|(_, sign, ..)| sign.enemy == entity)
            && let Some(sheet) = sheets.0.get(&aging.sign.sheet)
        {
            commands.spawn((
                Sprite {
                    custom_size: Some(
                        sheet.frame_size * aging.sign.size_h * H_WORLD_UNITS / sheet.frame_size.y,
                    ),
                    ..Sprite::from_atlas_image(
                        sheet.image.clone(),
                        TextureAtlas {
                            layout: sheet.layout.clone(),
                            index: 0,
                        },
                    )
                },
                Transform::from_translation(over_head.extend(6.0)),
                AnimatedSprite {
                    sheet: aging.sign.sheet.clone(),
                    frame: 0,
                    frames: sheet.frames,
                    timer: Timer::from_seconds(1.0 / sheet.fps, TimerMode::Repeating),
                    looping: false,
                },
                AgingSign { enemy: entity },
                Unlit,
                RoomEntity,
            ));
        }
        for (_, _, mut at, mut sign, mut animation) in signs
            .iter_mut()
            .filter(|(_, sign, ..)| sign.enemy == entity)
        {
            at.translation = over_head.extend(6.0);
            let last = animation.frames.saturating_sub(1) as f32;
            animation.hold_frame(
                &mut sign,
                usize::try_from((nearness * last).round() as i64).unwrap_or(0),
            );
        }
        // It turns on its feet in the open, between two attacks.
        let can_turn = left_s <= 0.0
            && !enemy.busy()
            && enemy.grounded
            && enemy.up.y > 0.7
            && enemy.climb.is_none()
            && enemy.hang.is_none()
            && enemy.hauled.is_none()
            && enemy.hurt_timer == 0.0
            && enemy.burrowed == Burrowed::Up
            && enemy.phase_shift_s.is_none();
        if !can_turn {
            continue;
        }
        let feet = Vec2::new(
            transform.translation.x,
            enemy.home_y - enemy.feet_offset - enemy.hover,
        );
        commands.entity(entity).despawn();
        play_effect(
            &mut commands,
            &sheets,
            &aging.burst.sheet,
            (feet + Vec2::Y * aging.burst.size_h * H_WORLD_UNITS / 2.0).extend(6.0),
            aging.burst.size_h,
            false,
        );
        lighting::flare(
            &mut commands,
            enemy.hurtbox(transform).center(),
            &lighting::tinted(&data.gameplay.lighting.lights.power, Some(aging.tint)),
            None,
        );
        let chapter = data.chapter(session.chapter_id);
        sounds.push(SoundCue::enemies_appear(chapter));
        let elder_body = world::spawn_enemy(
            &mut commands,
            &EnemySpawnConfig {
                enemy: SpawnedEnemy::TypeId(elder.clone()),
                position_h: SpawnPosition {
                    x_h: feet.x / H_WORLD_UNITS,
                    y_h: feet.y / H_WORLD_UNITS,
                },
                facing: if enemy.facing < 0.0 {
                    Facing::Left
                } else {
                    Facing::Right
                },
                wave: session.wave,
            },
            world::Rolled {
                type_id: elder,
                stronger: true,
                chapter_id: session.chapter_id,
                armor: enemy.armor,
                dark: chapter.blackout.as_ref(),
            },
            &data,
            &sheets,
            // It has just been seen turning: it stands there at once.
            entrances::Arrival {
                arriving: false,
                delay_s: 0.0,
                style: chapter.enemy_entrance,
            },
            None,
        );
        // It keeps its share of health, out of the elder's whole, and its
        // mind about the hero.
        let (share, engaged) = (enemy.health / enemy.max_health, enemy.engaged);
        if let Some(elder_body) = elder_body {
            commands
                .entity(elder_body)
                .entry::<EnemyBody>()
                .and_modify(move |mut body| {
                    body.health *= share;
                    body.engaged = engaged;
                });
        }
    }
    // A sign whose body is gone goes with it.
    for (sign_entity, sign, ..) in &signs {
        if enemies.get(sign.enemy).is_err() {
            commands.entity(sign_entity).despawn();
        }
    }
}
