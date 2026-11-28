use super::*;

/// An enemy's health bar, and the gold it wears while any armor still holds.
pub(in crate::game) const HEALTH_BAR: Color = Color::srgb(0.8, 0.12, 0.2);
pub(in crate::game) const SHIELDED_HEALTH_BAR: Color = Color::srgb(0.85, 0.67, 0.13);

type HealthBarEnemiesQuery<'w, 's> = Query<
    'w,
    's,
    (&'static EnemyBody, &'static Transform),
    (Without<EnemyHealthBar>, Without<DeadEnemy>),
>;
type HealthBarBackgroundsQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Transform,
        &'static EnemyHealthBarBackground,
    ),
    (Without<EnemyHealthBar>, Without<EnemyBody>),
>;
type HealthBarFillsQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Sprite,
        &'static mut Transform,
        &'static EnemyHealthBar,
    ),
    Without<EnemyBody>,
>;
type PickupPlayerQuery<'w, 's> = Query<
    'w,
    's,
    (&'static Transform, &'static mut PlayerBody),
    (With<PlayerBody>, Without<HealthPickup>),
>;

/// Plays the effect sheet `key` once where `at` is, `size_h` tall, and
/// leaves `update_hit_effects` to take it away. Nothing is drawn for a
/// sheet that is not loaded; what is drawn is handed back, to be tinted.
pub(in crate::game) fn play_effect(
    commands: &mut Commands,
    sheets: &SpriteSheets,
    key: &str,
    at: Vec3,
    size_h: f32,
    flip_x: bool,
) -> Option<Entity> {
    let sheet = sheets.0.get(key)?;
    let mut sprite = Sprite::from_atlas_image(
        sheet.image.clone(),
        TextureAtlas {
            layout: sheet.layout.clone(),
            index: 0,
        },
    );
    sprite.custom_size = Some(sheet.frame_size * size_h * H_WORLD_UNITS / sheet.frame_size.y);
    sprite.flip_x = flip_x;
    let played = commands.spawn((
        sprite,
        Transform::from_translation(at),
        AnimatedSprite {
            sheet: key.to_string(),
            frame: 0,
            frames: sheet.frames,
            timer: Timer::from_seconds(1.0 / sheet.fps, TimerMode::Repeating),
            looping: false,
        },
        HitEffect {
            timer: Timer::from_seconds(sheet.frames as f32 / sheet.fps, TimerMode::Once),
        },
        RoomEntity,
    ));
    Some(played.id())
}

/// Plays the effect sheet `key` once as [`play_effect`] does, but spread over
/// `over_s` rather than at its sheet's own pace, and taken away the moment
/// its last frame has played.
pub(in crate::game) fn play_effect_over(
    commands: &mut Commands,
    sheets: &SpriteSheets,
    key: &str,
    at: Vec3,
    size_h: f32,
    over_s: f32,
) -> Option<Entity> {
    let frames = sheets.0.get(key)?.frames;
    let played = play_effect(commands, sheets, key, at, size_h, false)?;
    let over_s = over_s.max(f32::EPSILON);
    commands.entity(played).insert((
        AnimatedSprite {
            sheet: key.to_string(),
            frame: 0,
            frames,
            timer: Timer::from_seconds(over_s / frames as f32, TimerMode::Repeating),
            looping: false,
        },
        HitEffect {
            timer: Timer::from_seconds(over_s, TimerMode::Once),
        },
    ));
    Some(played)
}

/// Stands every number that appeared this frame a little to one side of its
/// spot, by `effects.tells.number_scatter_h` at most, so a run of hits does
/// not stack its numbers in one column. Those of one frame move together: the
/// damage a bonus soaked keeps riding beside the damage it soaked.
pub(in crate::game) fn scatter_the_numbers(
    data: Res<GameData>,
    mut random: ResMut<RandomState>,
    mut numbers: Query<&mut Transform, Added<DamageNumber>>,
) {
    if numbers.is_empty() {
        return;
    }
    let offset =
        (random.roll() - 0.5) * 2.0 * data.gameplay.effects.tells.number_scatter_h * H_WORLD_UNITS;
    for mut transform in &mut numbers {
        transform.translation.x += offset;
    }
}

pub(in crate::game) fn update_damage_numbers(
    mut commands: Commands,
    time: Res<Time>,
    mut numbers: Query<(Entity, &mut Transform, &mut TextColor, &mut DamageNumber)>,
) {
    for (entity, mut transform, mut color, mut number) in &mut numbers {
        number.timer.tick(time.delta());
        transform.translation.y += 30.0 * time.delta_secs();
        let opacity = 1.0 - number.timer.fraction();
        color.0 = number.color.with_alpha(opacity);
        if number.timer.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

/// How much of a corpse's time is spent fading out of the room.
const CORPSE_FADE: f32 = 0.35;

/// A corpse lies where it fell, then fades out of the room rather than
/// blinking out of it.
pub(in crate::game) fn update_dead_enemies(
    mut commands: Commands,
    time: Res<Time>,
    mut dead: Query<(Entity, &mut DeadEnemy, &mut Sprite)>,
) {
    for (entity, mut dead_enemy, mut sprite) in &mut dead {
        dead_enemy.timer.tick(time.delta());
        sprite.color = sprite
            .color
            .with_alpha((dead_enemy.timer.fraction_remaining() / CORPSE_FADE).min(1.0));
        if dead_enemy.timer.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

/// Takes away the effect of a landed blow once it has played through.
pub(in crate::game) fn update_hit_effects(
    mut commands: Commands,
    time: Res<Time>,
    mut effects: Query<(Entity, &mut HitEffect)>,
) {
    for (entity, mut effect) in &mut effects {
        effect.timer.tick(time.delta());
        if effect.timer.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

pub(in crate::game) fn update_impact_effects(
    mut commands: Commands,
    time: Res<Time>,
    mut effects: Query<(Entity, &mut Transform, &mut Sprite, &mut ImpactEffect)>,
) {
    let dt = time.delta_secs();
    let embers = Color::srgb(0.7, 0.12, 0.04);
    for (entity, mut transform, mut sprite, mut effect) in &mut effects {
        effect.timer.tick(time.delta());
        if effect.timer.is_finished() {
            commands.entity(entity).despawn();
            continue;
        }
        let progress = effect.timer.fraction();
        transform.translation += (effect.velocity * dt).extend(0.0);
        effect.velocity *= (1.0 - 5.0 * dt).max(0.0);
        transform.scale = Vec3::splat((1.0 + effect.growth * progress).max(0.05));
        sprite.color = effect
            .color
            .mix(&embers, progress)
            .with_alpha(1.0 - progress * progress);
    }
}

/// Restores the trickle Recovery pays while nothing is engaged, and takes
/// away the plusses that have finished drifting.
#[derive(SystemParam)]
pub(in crate::game) struct HealingResources<'w> {
    time: Res<'w, Time>,
    data: Res<'w, GameData>,
    sheets: Res<'w, SpriteSheets>,
    session: ResMut<'w, RunSession>,
}

pub(in crate::game) fn update_healing_over_time(
    mut commands: Commands,
    resources: HealingResources,
    enemies: Query<&EnemyBody>,
    players: Query<&Transform, With<PlayerBody>>,
    mut effects: Query<(Entity, &mut HealEffect)>,
) {
    let HealingResources {
        time,
        data,
        sheets,
        mut session,
    } = resources;
    for (entity, mut effect) in &mut effects {
        if let Some(timer) = effect.timer.as_mut() {
            timer.tick(time.delta());
            if timer.is_finished() {
                commands.entity(entity).despawn();
            }
        }
    }
    if !session.has_bonus("recovery") || session.health >= session.max_health {
        return;
    }
    if enemies
        .iter()
        .any(|enemy| enemy.health > 0.0 && enemy.engaged)
    {
        session.idle_healing = 0.0;
        return;
    }
    let per_s = session.bonus_effect(&data, "recovery", "idle_regeneration_per_s");
    session.idle_healing += per_s * time.delta_secs().min(0.05);
    if session.idle_healing < 1.0 {
        return;
    }
    let restored = session.idle_healing.floor();
    session.idle_healing -= restored;
    session.health = (session.health + restored).min(session.max_health);
    commands.write_message(
        BonusTell::new("recovery", TellAt::Player)
            .quiet()
            .healing(restored),
    );
    // One play-through of the plusses over the body for every point back.
    let (Ok(transform), Some(sheet)) = (players.single(), sheets.0.get(HealEffect::SHEET)) else {
        return;
    };
    let mut sprite = Sprite::from_atlas_image(
        sheet.image.clone(),
        TextureAtlas {
            layout: sheet.layout.clone(),
            index: 0,
        },
    );
    sprite.custom_size =
        Some(sheet.frame_size * HealEffect::HEIGHT_H * H_WORLD_UNITS / sheet.frame_size.y);
    commands.spawn((
        sprite,
        Transform::from_translation(transform.translation + Vec3::new(0.0, 12.0, 1.0)),
        AnimatedSprite {
            sheet: HealEffect::SHEET.to_string(),
            frame: 0,
            frames: sheet.frames,
            timer: Timer::from_seconds(1.0 / sheet.fps, TimerMode::Repeating),
            looping: false,
        },
        HealEffect {
            timer: Some(Timer::from_seconds(
                sheet.frames as f32 / sheet.fps,
                TimerMode::Once,
            )),
        },
        RoomEntity,
    ));
}

pub(in crate::game) fn update_health_bars(
    mut commands: Commands,
    enemies: HealthBarEnemiesQuery,
    mut backgrounds: HealthBarBackgroundsQuery,
    mut bars: HealthBarFillsQuery,
) {
    for (bar_entity, mut sprite, mut transform, bar) in &mut bars {
        let Ok((enemy, enemy_transform)) = enemies.get(bar.enemy) else {
            commands.entity(bar_entity).despawn();
            continue;
        };
        if enemy.health <= 0.0 {
            commands.entity(bar_entity).despawn();
            continue;
        }
        let fraction = (enemy.health / bar.max_health).clamp(0.0, 1.0);
        sprite.color = if enemy.armor > 0 {
            SHIELDED_HEALTH_BAR
        } else {
            HEALTH_BAR
        };
        sprite.custom_size = Some(Vec2::new(48.0 * fraction.max(0.02), 4.0));
        transform.translation.x = enemy_transform.translation.x - 24.0 * (1.0 - fraction);
        transform.translation.y = enemy_transform.translation.y + enemy.visible_top_offset + 6.0;
    }
    for (background_entity, mut transform, bar) in &mut backgrounds {
        let Ok((enemy, enemy_transform)) = enemies.get(bar.enemy) else {
            commands.entity(background_entity).despawn();
            continue;
        };
        transform.translation.x = enemy_transform.translation.x;
        transform.translation.y = enemy_transform.translation.y + enemy.visible_top_offset + 6.0;
    }
}

/// Drops each health drop from where the body was struck down to the floor
/// under it, so it always lies on the ground.
pub(in crate::game) fn drop_health_pickups(
    data: Res<GameData>,
    time: Res<Time>,
    platforms: Query<&PlatformSurface>,
    mut pickups: Query<(&mut Transform, &mut HealthPickup)>,
) {
    let surfaces = Platforms(platforms.iter().collect());
    let half_height = data.gameplay.health_pickup.size_h * H_WORLD_UNITS / 2.0;
    let gravity = data.gameplay.player.gravity_h_s2 * H_WORLD_UNITS;
    for (mut transform, mut pickup) in &mut pickups {
        let bottom = transform.translation.y - half_height;
        let Some(floor) = surfaces.floor_below(transform.translation.x, bottom) else {
            continue;
        };
        if bottom <= floor {
            continue;
        }
        pickup.fall_speed += gravity * time.delta_secs();
        transform.translation.y =
            (bottom - pickup.fall_speed * time.delta_secs()).max(floor) + half_height;
    }
}

pub(in crate::game) fn update_health_pickups(
    mut commands: Commands,
    data: Res<GameData>,
    mut session: ResMut<RunSession>,
    mut player: PickupPlayerQuery,
    pickups: Query<(Entity, &Transform, &HealthPickup)>,
    mut sounds: ResMut<SoundQueue>,
) {
    let Ok((player_transform, mut player_body)) = player.single_mut() else {
        return;
    };
    for (entity, transform, pickup) in &pickups {
        if (transform.translation.truncate() - player_transform.translation.truncate()).length()
            > H_WORLD_UNITS * 0.7
        {
            continue;
        }
        let healing = pickup.healing
            * session.bonus_multiplier(&data, "field_dressing", "health_pickup_multiplier");
        session.health = (session.health + healing).min(session.max_health);
        sounds.push(SoundCue::Pickup);
        if session.has_bonus("field_dressing") {
            commands.write_message(
                BonusTell::new("field_dressing", TellAt::Player)
                    .with(TellEffect::new("heal_burst", 1.3).on_the_floor()),
            );
        }
        spawn_damage_number(
            &mut commands,
            &data.gameplay.effects.tells,
            player_transform.translation,
            Number::Healed(healing),
        );
        // The healing glow plays where the drop was found.
        player_body.start_action(
            PlayerAction::Healing,
            data.player_animations.clips.healing.duration_s(),
        );
        if session.has_bonus("sated_fury") {
            commands.write_message(BonusTell::new("sated_fury", TellAt::Player));
            player_body.sated_fury_timer =
                session.bonus_effect(&data, "sated_fury", "healing_pickup_combo_speed_duration_s");
        }
        commands.entity(entity).despawn();
    }
}
