use super::*;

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
    for (projectile_entity, mut projectile_transform, mut projectile, burst, exposes) in
        &mut projectiles
    {
        let start = projectile_transform.translation.truncate();
        projectile.life_s -= dt;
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
            hit = true;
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
            commands.entity(projectile_entity).despawn();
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
