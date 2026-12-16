//! The fallen brought back. A body whose type leaves `remains` spreads a
//! pool where it falls; one whose type can `redraw` stands still and draws it
//! up again out of that pool, ink running from its brush and the body rising
//! out of the floor as a silhouette. A blow that makes the drawer flinch, or
//! its death, undoes the drawing; with no one left to redraw it, a pool
//! dries up.

use bevy::sprite::Anchor;

use super::*;
use crate::data::{EnemySpawnConfig, Facing, RedrawConfig, SpawnPosition, SpawnedEnemy};

/// How long a pool lies before it can be drawn from: the body over it has
/// come apart and gone by then.
const SETTLE_S: f32 = 0.9;
/// How long a pool takes to dry up.
const DRY_S: f32 = 0.6;
/// The last share of the drawing, over which the silhouette takes on the
/// body's own colours.
const COLORING: f32 = 0.15;
/// The time between two drops of ink run from the brush, how long each is on
/// its way, and how wide it is.
const DROP_EVERY_S: f32 = 0.025;
const DROP_FLIGHT_S: f32 = 0.6;
const DROP_SIZE_H: f32 = 0.09;

/// What a fallen body left on the floor, at its transform.
#[derive(Component)]
pub(in crate::game) struct Remains {
    type_id: EnemyTypeId,
    stronger: bool,
    facing: f32,
    ink: Color,
    /// How long it has lain there, but for while it was drawn from.
    age_s: f32,
    lasts_s: f32,
    /// How long it has been drying up for.
    dried_s: Option<f32>,
    pub(in crate::game) drawing: Option<Drawing>,
}

/// A body being drawn up out of its remains.
pub(in crate::game) struct Drawing {
    drawer: Entity,
    /// The silhouette rising.
    figure: Entity,
    next_drop_s: f32,
}

/// The silhouette of a body being redrawn.
#[derive(Component)]
pub(in crate::game) struct Redrawn;

/// Spreads the remains of every body that leaves some, the frame it falls,
/// on the floor under it.
pub(in crate::game) fn leave_the_remains(
    mut commands: Commands,
    (data, sheets): (Res<GameData>, Res<SpriteSheets>),
    fallen: Query<(&EnemyBody, &Transform), Added<DeadEnemy>>,
    platforms: Query<&PlatformSurface>,
) {
    for (enemy, transform) in &fallen {
        let Some(remains) = data
            .enemies
            .types
            .get(&enemy.type_id)
            .and_then(|profile| profile.remains.as_ref())
        else {
            continue;
        };
        let surfaces = Platforms(platforms.iter().collect());
        let x = transform.translation.x;
        let feet_y = enemy.home_y - enemy.feet_offset - enemy.hover;
        let Some(floor) = surfaces.floor_below(x, feet_y + 1.0) else {
            continue;
        };
        let mut pool = commands.spawn((
            Transform::from_xyz(x, floor, 2.8),
            Visibility::default(),
            Remains {
                type_id: enemy.type_id.clone(),
                stronger: enemy.stronger,
                facing: enemy.facing,
                ink: Color::from(remains.ink),
                age_s: 0.0,
                lasts_s: remains.lasts_s,
                dried_s: None,
                drawing: None,
            },
            RoomEntity,
        ));
        if let Some(sheet) = sheets.0.get(&remains.pool.sheet) {
            pool.insert((
                Sprite {
                    custom_size: Some(
                        sheet.frame_size * remains.pool.size_h * H_WORLD_UNITS / sheet.frame_size.y,
                    ),
                    ..Sprite::from_atlas_image(
                        sheet.image.clone(),
                        TextureAtlas {
                            layout: sheet.layout.clone(),
                            index: 0,
                        },
                    )
                },
                Anchor::BOTTOM_CENTER,
                AnimatedSprite {
                    sheet: remains.pool.sheet.clone(),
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
pub(in crate::game) struct RedrawResources<'w> {
    time: Res<'w, Time>,
    data: Res<'w, GameData>,
    sheets: Res<'w, SpriteSheets>,
    session: Res<'w, RunSession>,
    sounds: ResMut<'w, SoundQueue>,
}

type Drawers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut EnemyBody,
        &'static mut EnemyMind,
        &'static Transform,
        &'static mut Sprite,
        &'static mut AnimatedSprite,
    ),
    (Without<DeadEnemy>, Without<Remains>, Without<Redrawn>),
>;

impl EnemyBody {
    /// How its type redraws the fallen, if it can.
    fn redraws<'a>(&self, data: &'a GameData) -> Option<&'a RedrawConfig> {
        data.enemies.types.get(&self.type_id)?.redraw.as_ref()
    }
}

/// Carries on every drawing, undoes those whose drawer was stopped, dries up
/// what no one will draw from, and sets those free to draw on the nearest
/// remains in their range.
pub(in crate::game) fn redraw_the_fallen(
    mut commands: Commands,
    resources: RedrawResources,
    players: Query<&PlayerBody>,
    mut drawers: Drawers,
    mut pools: Query<(Entity, &mut Remains, &Transform, Option<&mut Sprite>), Without<Redrawn>>,
    mut figures: Query<&mut Sprite, (With<Redrawn>, Without<Remains>)>,
) {
    let RedrawResources {
        time,
        data,
        sheets,
        session,
        mut sounds,
    } = resources;
    // The hero down, the fight is over.
    if players
        .single()
        .map_or(true, |player| player.dying_s.is_some())
    {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let anyone_left = drawers
        .iter()
        .any(|(_, enemy, ..)| enemy.health > 0.0 && enemy.redraws(&data).is_some());

    for (entity, remains, transform, sprite) in &mut pools {
        let remains = remains.into_inner();
        let spot = transform.translation.truncate();
        let Some(drawing) = &mut remains.drawing else {
            remains.age_s += dt;
            if !anyone_left || remains.age_s >= remains.lasts_s {
                let dried_s = remains.dried_s.unwrap_or(0.0) + dt;
                remains.dried_s = Some(dried_s);
                if let Some(mut sprite) = sprite {
                    sprite.color.set_alpha((1.0 - dried_s / DRY_S).max(0.0));
                }
                if dried_s >= DRY_S {
                    commands.entity(entity).despawn();
                }
            }
            continue;
        };
        // A blow that makes it flinch takes the drawer out of its stance.
        let at_it = drawers
            .get_mut(drawing.drawer)
            .ok()
            .filter(|(_, enemy, ..)| enemy.health > 0.0)
            .and_then(|(_, enemy, _, at, ..)| {
                let redraw = enemy.redraws(&data)?;
                match enemy.stance {
                    Some((Stance::Redrawing { remains }, left_s)) if remains == entity => {
                        Some((enemy, at, redraw, left_s))
                    }
                    _ => None,
                }
            });
        let Some((mut enemy, at, redraw, left_s)) = at_it else {
            commands.entity(drawing.figure).despawn();
            play_effect(
                &mut commands,
                &sheets,
                "paper_ink_splat",
                (spot + Vec2::Y * 0.4 * H_WORLD_UNITS).extend(6.0),
                1.6,
                false,
            );
            remains.drawing = None;
            continue;
        };
        if left_s <= dt {
            enemy.stance = None;
            commands.entity(drawing.figure).despawn();
            commands.entity(entity).despawn();
            let chapter = data.chapter(session.chapter_id);
            sounds.push(SoundCue::enemies_appear(chapter));
            world::spawn_enemy(
                &mut commands,
                &EnemySpawnConfig {
                    enemy: SpawnedEnemy::TypeId(remains.type_id.clone()),
                    position_h: SpawnPosition {
                        x_h: spot.x / H_WORLD_UNITS,
                        y_h: spot.y / H_WORLD_UNITS,
                    },
                    facing: if remains.facing < 0.0 {
                        Facing::Left
                    } else {
                        Facing::Right
                    },
                    wave: session.wave,
                },
                world::Rolled {
                    type_id: &remains.type_id,
                    stronger: remains.stronger,
                    chapter_id: session.chapter_id,
                    armor: 0,
                    dark: chapter.blackout.as_ref(),
                },
                &data,
                &sheets,
                // It has just been seen rising: it comes in as it stands.
                entrances::Arrival {
                    arriving: false,
                    delay_s: 0.0,
                    style: chapter.enemy_entrance,
                },
                Some(redraw.health_fraction),
            );
            continue;
        }
        let progress = 1.0 - left_s / redraw.channel_s;
        let idle = sheets.0.get(remains.type_id.idle_sheet());
        if let Some(sheet) = idle
            && let Ok(mut figure) = figures.get_mut(drawing.figure)
        {
            // Drawn from the feet up, on whole pixels.
            let shown = (sheet.frame_size.y * progress).ceil().max(1.0);
            figure.rect = Some(Rect::new(
                0.0,
                sheet.frame_size.y - shown,
                sheet.frame_size.x,
                sheet.frame_size.y,
            ));
            let colored = ((progress - 1.0 + COLORING) / COLORING).clamp(0.0, 1.0);
            figure.color = remains.ink.mix(&Color::WHITE, colored);
        }
        drawing.next_drop_s -= dt;
        if drawing.next_drop_s <= 0.0 {
            drawing.next_drop_s = DROP_EVERY_S;
            let feet = Vec2::new(
                at.translation.x,
                enemy.home_y - enemy.feet_offset - enemy.hover,
            );
            let brush = feet
                + Vec2::new(enemy.facing * redraw.brush_h.x_h, redraw.brush_h.y_h) * H_WORLD_UNITS;
            let drop = motes::Mote::send(
                &mut commands,
                (brush, spot + Vec2::Y * progress * 0.7 * H_WORLD_UNITS),
                // A stream that swings from side to side as the brush does.
                0.35 * (left_s * 9.0).sin(),
                false,
                (0.0, DROP_FLIGHT_S),
                remains.ink,
            );
            commands
                .entity(drop)
                .insert(motes::Speck::new(DROP_SIZE_H, 0.0));
        }
    }

    for (entity, mut enemy, mut mind, at, mut sprite, mut animation) in &mut drawers {
        let Some(redraw) = enemy.redraws(&data) else {
            continue;
        };
        mind.redraw_wait_s = (mind.redraw_wait_s - dt).max(0.0);
        if mind.redraw_wait_s > 0.0
            || enemy.health <= 0.0
            || !enemy.engaged
            || !enemy.grounded
            || enemy.hurt_timer > 0.0
            || enemy.hauled.is_some()
            || enemy.busy()
        {
            continue;
        }
        let here = at.translation.truncate();
        let nearest = pools
            .iter_mut()
            .filter(|(_, remains, pool, _)| {
                remains.drawing.is_none()
                    && remains.dried_s.is_none()
                    && remains.age_s >= SETTLE_S
                    && pool.translation.truncate().distance(here) <= redraw.range_h * H_WORLD_UNITS
            })
            .min_by(|(.., a, _), (.., b, _)| {
                let off = |pool: &Transform| pool.translation.truncate().distance(here);
                off(a).total_cmp(&off(b))
            });
        let Some((pool, mut remains, pool_at, _)) = nearest else {
            continue;
        };
        let figure = commands
            .spawn((Redrawn, Visibility::default(), RoomEntity))
            .id();
        let profile = data.enemies.types.get(&remains.type_id);
        if let Some(sheet) = sheets.0.get(remains.type_id.idle_sheet())
            && let Some(drawn) = profile.and_then(|profile| profile.sprite)
        {
            commands.entity(figure).insert((
                Sprite {
                    flip_x: remains.facing < 0.0,
                    color: remains.ink,
                    rect: Some(Rect::new(
                        0.0,
                        sheet.frame_size.y - 1.0,
                        sheet.frame_size.x,
                        sheet.frame_size.y,
                    )),
                    ..Sprite::from_atlas_image(
                        sheet.image.clone(),
                        TextureAtlas {
                            layout: sheet.layout.clone(),
                            index: 0,
                        },
                    )
                },
                Anchor::BOTTOM_CENTER,
                Transform::from_translation(
                    pool_at.translation - Vec3::Y * drawn.bottom_padding_px * drawn.scale
                        + Vec3::Z * 0.1,
                )
                .with_scale(Vec3::splat(drawn.scale)),
            ));
        }
        remains.drawing = Some(Drawing {
            drawer: entity,
            figure,
            next_drop_s: 0.0,
        });
        mind.redraw_wait_s = redraw.channel_s + redraw.cooldown_s;
        enemy.stance = Some((Stance::Redrawing { remains: pool }, redraw.channel_s));
        enemy.facing = if pool_at.translation.x < here.x {
            -1.0
        } else {
            1.0
        };
        sprite.flip_x = enemy.facing < 0.0;
        sounds.push(SoundCue::EnemyTelegraph(audio::EnemySoundStyle::from(
            &enemy.type_id,
        )));
        set_enemy_animation(
            &mut sprite,
            &mut animation,
            &sheets,
            &enemy.type_id,
            &redraw.clip,
        );
        animation.looping = true;
    }
}
