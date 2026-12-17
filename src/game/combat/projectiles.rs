use super::*;
use crate::data::StickConfig;

/// A shot thrown in an arc, falling under this, in world units.
#[derive(Component)]
pub(crate) struct Lobbed(pub(crate) f32);

/// A shot that sticks where it strikes a floor or a wall.
#[derive(Component)]
pub(crate) struct Sticks(pub(crate) StickConfig);

/// A shot stuck in a floor or a wall: it hurts whoever touches `area` for
/// `left_s` more, blinking out over the last quarter of its `last_s`.
#[derive(Component)]
pub(crate) struct StuckShot {
    area: Rect,
    damage: f32,
    left_s: f32,
    last_s: f32,
    cause: Cause,
}

type ProjectilePlayerQuery<'w, 's> = Query<
    'w,
    's,
    (&'static Transform, &'static mut PlayerBody),
    (With<PlayerBody>, Without<CombatProjectile>),
>;

type Shots<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Transform,
        &'static mut CombatProjectile,
        Option<&'static ShotBurst>,
        Option<&'static exposure::Exposes>,
        Option<&'static Sticks>,
        Option<&'static Lobbed>,
        Option<&'static hearing::Flares>,
        Option<&'static smoke::Smokes>,
        Option<&'static attack_art::WaveTrail>,
    ),
>;

#[derive(SystemParam)]
pub(in crate::game) struct ProjectileResources<'w> {
    time: Res<'w, Time>,
    data: Res<'w, GameData>,
    session: ResMut<'w, RunSession>,
    sheets: Res<'w, SpriteSheets>,
    sounds: ResMut<'w, SoundQueue>,
}

pub(in crate::game) fn update_projectiles(
    mut commands: Commands,
    resources: ProjectileResources,
    mut player_query: ProjectilePlayerQuery,
    mut projectiles: Shots,
    platforms: Query<&PlatformSurface>,
) {
    let ProjectileResources {
        time,
        data,
        mut session,
        sheets,
        mut sounds,
    } = resources;
    let dt = time.delta_secs().min(0.05);
    let Ok((player_transform, mut player)) = player_query.single_mut() else {
        return;
    };
    let Some(room_width_world) = data
        .rooms
        .get(&session.room_id)
        .map(|room| room.size.width_h * H_WORLD_UNITS)
    else {
        return;
    };
    for (
        projectile_entity,
        mut projectile_transform,
        mut projectile,
        burst,
        exposes,
        sticks,
        lobbed,
        flares,
        smokes,
        trail,
    ) in &mut projectiles
    {
        let start = projectile_transform.translation.truncate();
        projectile.life_s -= dt;
        if let Some(Lobbed(gravity)) = lobbed {
            projectile.velocity_y -= gravity * dt;
        }
        let velocity = Vec2::new(projectile.velocity_x, projectile.velocity_y);
        let travel = velocity * dt;
        let travel = travel.clamp_length_max(projectile.remaining_range);
        projectile.remaining_range -= travel.length();
        projectile_transform.translation.x += travel.x;
        projectile_transform.translation.y += travel.y;
        let end = projectile_transform.translation.truncate();
        let mut hit = projectile.life_s <= 0.0;
        let shot = Rect::from_center_half_size(end, projectile.half_size);
        if !shot
            .intersect(player_hurtbox(player_transform.translation, &data))
            .is_empty()
        {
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
                    along: velocity,
                },
                projectile.damage,
                (None, projectile.cause.clone()),
            );
            if let Some(exposes) = exposes.filter(|_| hurt == Hurt::Taken) {
                exposure::expose(&mut player, exposes.0);
            }
            // Roots spreading along the floor run on past whoever they cut,
            // to stand there a while.
            hit = trail.is_none_or(|trail| trail.lingers.is_none());
        }
        let half_size = projectile.half_size;
        let outside_room = end.x - half_size.x < 0.0 || end.x + half_size.x > room_width_world;
        if !hit
            && (outside_room
                || platforms
                    .iter()
                    .any(|platform| platform.intersects_projectile(start, end, half_size)))
        {
            sounds.push(SoundCue::ProjectileEnvironmentHit);
            // One that sticks stays where it struck, a hazard while it lasts:
            // still turned the way it flew, its point in the face it struck.
            if let Some(Sticks(stick)) = sticks {
                let reach = velocity.normalize_or_zero() * half_size.max_element();
                commands
                    .entity(projectile_entity)
                    .remove::<(CombatProjectile, AnimatedSprite)>()
                    .insert(StuckShot {
                        area: Rect::from_center_half_size(end - reach, half_size),
                        damage: projectile.damage,
                        left_s: stick.last_s,
                        last_s: stick.last_s,
                        cause: projectile.cause.clone(),
                    });
                play_effect(
                    &mut commands,
                    &sheets,
                    "effect_hit_spark",
                    end.extend(6.0),
                    data.gameplay.effects.bolt.flash_size_h * 0.6,
                    projectile.velocity_x < 0.0,
                );
                continue;
            }
            hit = true;
        }
        if projectile.remaining_range <= 0.0 {
            hit = true;
        }
        if hit {
            // It bursts where it ends, on a body or a wall alike: in its
            // own burst when it is drawn with one.
            let (sheet, size_h) = burst.map_or(
                ("effect_hit_spark", data.gameplay.effects.bolt.flash_size_h),
                |burst| (burst.sheet.as_str(), burst.size_h),
            );
            play_effect(
                &mut commands,
                &sheets,
                sheet,
                end.extend(6.0),
                size_h,
                projectile.velocity_x < 0.0,
            );
            if let Some(hearing::Flares(flare)) = flares {
                hearing::Burning::light(&mut commands, &sheets, flare.clone(), end);
            }
            if let Some(smoke::Smokes(smoke)) = smokes {
                let floor = Platforms(platforms.iter().collect()).floor_below(end.x, end.y);
                smoke::Smoke::billow(&mut commands, &sheets, smoke, (end, floor));
            }
            commands.entity(projectile_entity).despawn();
        }
    }
}

/// Wears down every shot stuck in a floor or a wall: it hurts the player
/// touching it, blinks out over its last quarter, and goes in its burst.
pub(in crate::game) fn wear_down_the_stuck_shots(
    mut commands: Commands,
    resources: ProjectileResources,
    mut players: Query<(&Transform, &mut PlayerBody), Without<StuckShot>>,
    mut stuck: Query<(
        Entity,
        &Transform,
        &mut StuckShot,
        &mut Sprite,
        Option<&ShotBurst>,
    )>,
) {
    let ProjectileResources {
        time,
        data,
        mut session,
        sheets,
        mut sounds,
    } = resources;
    let Ok((player_transform, mut player)) = players.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let player_box = player_hurtbox(player_transform.translation, &data);
    for (entity, transform, mut shot, mut sprite, burst) in &mut stuck {
        shot.left_s -= dt;
        if shot.left_s <= 0.0 {
            if let Some(burst) = burst {
                play_effect(
                    &mut commands,
                    &sheets,
                    &burst.sheet,
                    transform.translation.with_z(6.0),
                    burst.size_h,
                    false,
                );
            }
            commands.entity(entity).despawn();
            continue;
        }
        // Its last quarter it blinks, quicker as it goes.
        let fading = shot.left_s < shot.last_s / 4.0;
        let shown = !fading || (shot.left_s * 14.0 / shot.last_s.max(0.1)).fract() < 0.5;
        sprite.color.set_alpha(if shown { 1.0 } else { 0.25 });
        if !shot.area.intersect(player_box).is_empty() {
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
                    along: player_transform.translation.truncate() - shot.area.center(),
                },
                shot.damage,
                (None, shot.cause.clone()),
            );
        }
    }
}

/// A plain shot `size` across, in world units, flying the way `direction`
/// points (-1 left, 1 right): one without a sheet of its own.
/// `dress_the_bolts` hangs its fireball.
#[derive(Component)]
pub(in crate::game) struct Bolt {
    pub(in crate::game) size: Vec2,
    pub(in crate::game) direction: f32,
}

/// Marks a `Bolt` whose fireball has been hung, so it is only built once.
#[derive(Component)]
pub(in crate::game) struct BoltDressed;

/// The fireball's sheet, drawn flying right, and the column of its frame
/// the head burns on, which is laid over what hurts.
const FIREBALL: &str = "vfx_fireball";
const FIREBALL_HEAD_PX: f32 = 58.0;

/// Hangs the fireball of every `Bolt` that does not have one yet, as a
/// child: its head over what hurts, its tail streaming back the way it came.
pub(in crate::game) fn dress_the_bolts(
    mut commands: Commands,
    data: Res<GameData>,
    sheets: Res<SpriteSheets>,
    bolts: Query<(Entity, &Bolt), Without<BoltDressed>>,
) {
    let Some(sheet) = sheets.0.get(FIREBALL) else {
        return;
    };
    for (entity, bolt) in &bolts {
        let size =
            sheet.frame_size * bolt.size.y * data.gameplay.effects.bolt.height / sheet.frame_size.y;
        let head = (FIREBALL_HEAD_PX / sheet.frame_size.x - 0.5) * size.x;
        let fireball = (
            Sprite {
                flip_x: bolt.direction < 0.0,
                custom_size: Some(size),
                ..Sprite::from_atlas_image(
                    sheet.image.clone(),
                    TextureAtlas {
                        layout: sheet.layout.clone(),
                        index: 0,
                    },
                )
            },
            AnimatedSprite {
                sheet: FIREBALL.to_owned(),
                frame: 0,
                frames: sheet.frames,
                timer: Timer::from_seconds(1.0 / sheet.fps, TimerMode::Repeating),
                looping: true,
            },
            Transform::from_xyz(-bolt.direction * head, 0.0, 0.0),
        );
        // A shot may land the frame it is fired.
        commands
            .entity(entity)
            .queue_silenced(move |mut shot: EntityWorldMut| {
                shot.insert(BoltDressed).with_child(fireball);
            });
    }
}
