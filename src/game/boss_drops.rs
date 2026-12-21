//! What a chapter's boss leaves behind (`room_flow.boss_drops` of
//! `config/gameplay.yaml`). Every time a boss goes down it drops a shard,
//! the currency the Hub's merchant takes. It falls where the boss fell and
//! lies on the floor until the hero picks it up; the room's bonus waits for
//! it. It is paid into the saved game as it is taken, and says so over the
//! hero's head.

use super::*;
use crate::game::session::Playtest;
use bevy::text::FontSize;

/// The shard a boss drops, tossed off to one side, falling to the floor and
/// lying there until the hero takes it with Interact.
#[derive(Component)]
pub(super) struct BossDrop {
    velocity: Vec2,
    landed: bool,
}

/// Its sprite's key in `SpriteSheets`.
const SHARD_SHEET: &str = "pickup_shard";

/// The label lifting off the head and fading.
#[derive(Component)]
pub(super) struct Lift {
    timer: Timer,
    from: Vec2,
    rise: f32,
}

/// What dropping and picking up what a boss held reads and pays into.
#[derive(SystemParam)]
pub(super) struct DropResources<'w> {
    data: Res<'w, GameData>,
    preferences: Res<'w, PreferencesDir>,
    session: ResMut<'w, RunSession>,
    save: ResMut<'w, PlayerSave>,
    sounds: ResMut<'w, SoundQueue>,
}

/// A boss down tosses its shard off to one side of where it fell (or of the
/// room's bonus spot, with no body to be found), once a room.
pub(super) fn drop_what_the_boss_held(
    mut commands: Commands,
    resources: DropResources,
    (sheets, mut random): (Res<SpriteSheets>, ResMut<RandomState>),
    screen: Res<State<GameScreen>>,
    bosses: Query<(&EnemyBody, &Transform)>,
) {
    let DropResources {
        data,
        preferences,
        mut session,
        mut save,
        ..
    } = resources;
    if *screen.get() != GameScreen::Playing
        || !session.room_cleared
        || !session.in_a_boss_room()
        || session.playtest != Playtest::default()
        || session.boss_dropped
    {
        return;
    }
    session.boss_dropped = true;
    // How far the game has been played.
    if save
        .slot_mut()
        .chapters_cleared
        .insert(u16::from(session.chapter_id))
    {
        save.write(&preferences);
    }
    let drops = &data.gameplay.room_flow.boss_drops;
    let fell_at = bosses
        .iter()
        .find(|(enemy, _)| enemy.behavior == "boss")
        .map(|(enemy, transform)| enemy.hurtbox(transform).center())
        .or_else(|| {
            data.rooms
                .get(&session.room_id)
                .and_then(|room| room.bonus)
                .map(|spot| Vec2::new(spot.x_h, spot.y_h + 1.0) * H_WORLD_UNITS)
        })
        .unwrap_or_default();
    let Some(sheet) = sheets.0.get(SHARD_SHEET) else {
        return;
    };
    let mut sprite = Sprite::from_image(sheet.image.clone());
    sprite.custom_size = Some(Vec2::splat(drops.size_h * H_WORLD_UNITS));
    let side = if random.roll() < 0.5 { -1.0 } else { 1.0 };
    let (slowest, fastest) = (drops.toss_h_s.min, drops.toss_h_s.max);
    let across = side * (slowest + random.roll() * (fastest - slowest));
    commands.spawn((
        sprite,
        Transform::from_translation(fell_at.extend(4.6)),
        Glowing {
            color: Color::from(drops.shard.color),
            radius_h: drops.size_h,
            brightness: 0.7,
        },
        BossDrop {
            velocity: Vec2::new(across, drops.toss_up_h_s) * H_WORLD_UNITS,
            landed: false,
        },
        Interactable {
            reach_h: Vec2::splat(drops.reach_h),
            verb: "take",
        },
        RoomEntity,
    ));
    session.boss_drops_left = session.boss_drops_left.saturating_add(1);
}

/// The shard a boss dropped flies, falls to the floor and lies there, kept
/// out of the platforms on its way; the hero takes it with Interact (or by
/// clicking the prompt's key), and it is paid into the saved game.
pub(super) fn pick_up_what_the_boss_held(
    mut commands: Commands,
    resources: DropResources,
    (time, keys, controls, in_reach): (
        Res<Time>,
        Res<ButtonInput<KeyCode>>,
        Res<ControlBindings>,
        Res<InReach>,
    ),
    (mut clicks, prompt_buttons): (
        MessageReader<PointerClick>,
        Query<(), With<interact::InteractButton>>,
    ),
    platforms: Query<&PlatformSurface>,
    player: Query<&Transform, (With<PlayerBody>, Without<BossDrop>)>,
    mut drops: Query<(Entity, &mut BossDrop, &mut Transform)>,
) {
    let DropResources {
        data,
        preferences,
        mut session,
        mut save,
        mut sounds,
    } = resources;
    let config = &data.gameplay.room_flow.boss_drops;
    let surfaces = Platforms(platforms.iter().collect());
    let half_height = config.size_h * H_WORLD_UNITS / 2.0;
    let gravity = data.gameplay.player.gravity_h_s2 * H_WORLD_UNITS;
    let delta_s = time.delta_secs();
    for (_, mut drop, mut transform) in &mut drops {
        if drop.landed {
            continue;
        }
        let (x, bottom) = (
            transform.translation.x,
            transform.translation.y - half_height,
        );
        let floor = surfaces.floor_below(x, bottom);
        drop.velocity.y -= gravity * delta_s;
        let to_x = x + drop.velocity.x * delta_s;
        let blocked_x = surfaces.blocked_x(x, to_x, bottom);
        // Stopped against a wall, it drops straight down from there.
        if (blocked_x - to_x).abs() > f32::EPSILON {
            drop.velocity.x = 0.0;
        }
        let mut to_bottom = bottom + drop.velocity.y * delta_s;
        if drop.velocity.y > 0.0
            && let Some(underside) = surfaces.ceiling(
                blocked_x,
                bottom + 2.0 * half_height,
                to_bottom + 2.0 * half_height,
            )
        {
            to_bottom = underside - 2.0 * half_height;
            drop.velocity.y = 0.0;
        }
        if let Some(floor) = floor.filter(|floor| to_bottom <= *floor) {
            to_bottom = floor;
            drop.landed = true;
        }
        transform.translation.x = blocked_x;
        transform.translation.y = to_bottom + half_height;
    }
    let clicked = clicks.read().any(|click| {
        click.button == PointerButton::Primary && prompt_buttons.contains(click.entity)
    });
    if !clicked && !controls.just_pressed(GameAction::Interact, &keys) {
        return;
    }
    let (Some(target), Ok(hero)) = (in_reach.0, player.single()) else {
        return;
    };
    let Ok((entity, _, _)) = drops.get(target) else {
        return;
    };
    save.slot_mut().shards += 1;
    save.write(&preferences);
    session.boss_drops_left = session.boss_drops_left.saturating_sub(1);
    sounds.push(SoundCue::Pickup);
    let reward = &config.shard;
    lift_label(
        &mut commands,
        &data,
        hero,
        &reward.text,
        Color::from(reward.color),
    );
    commands.entity(entity).despawn();
}

/// Lifts a word off the hero's head and fades it.
fn lift_label(
    commands: &mut Commands,
    data: &GameData,
    transform: &Transform,
    label: &str,
    color: Color,
) {
    let drops = &data.gameplay.room_flow.boss_drops;
    // The body stands `body_height_h` tall on its feet, half an H below its
    // middle.
    let feet = -H_WORLD_UNITS / 2.0;
    let head = feet + data.player_animations.body_height_h * H_WORLD_UNITS;
    let above = transform.translation.truncate() + Vec2::Y * (head + 0.15 * H_WORLD_UNITS);
    commands.spawn((
        Text2d::new(label.to_owned()),
        TextFont {
            font_size: FontSize::Px(drops.text_px * fonts::FLOATING_TEXT_RESOLUTION),
            ..default()
        },
        TextColor(color),
        FontRole::BoldItalic,
        Transform::from_translation(above.extend(20.0))
            .with_scale(Vec3::splat(fonts::FLOATING_TEXT_RESOLUTION.recip())),
        Lift {
            timer: Timer::from_seconds(drops.text_s.max(0.01), TimerMode::Once),
            from: above,
            rise: drops.text_rise_h * H_WORLD_UNITS,
        },
        Unlit,
        RoomEntity,
    ));
}

/// Lifts the label off the head and fades it out.
pub(super) fn lift_the_labels(
    mut commands: Commands,
    time: Res<Time>,
    mut lifts: Query<(Entity, &mut Lift, &mut Transform, &mut TextColor)>,
) {
    for (entity, mut lift, mut transform, mut color) in &mut lifts {
        lift.timer.tick(time.delta());
        let done = lift.timer.fraction();
        let eased = 1.0 - (1.0 - done).powi(3);
        transform.translation.y = lift.from.y + lift.rise * eased;
        // Held, then fading over the second half.
        color.0.set_alpha(((1.0 - done) * 2.0).min(1.0));
        if lift.timer.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}
