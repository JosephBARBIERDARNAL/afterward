//! What a chapter's boss leaves behind (`room_flow.boss_drops` of
//! `config/gameplay.yaml`). Every time a boss goes down it drops a shard,
//! the currency the Hub's merchant takes, and a dust orb, which the merchant
//! turns into more dust held. Both fall where the boss fell and lie on the
//! floor until the hero picks them up; the room's bonus waits for them. Each
//! is paid into the saved game as it is taken, and says so over the hero's
//! head.

use super::*;
use crate::{data::BossDropConfig, game::session::Playtest};
use bevy::text::FontSize;

/// One of what a boss drops, falling to the floor and lying there.
#[derive(Component)]
pub(super) struct BossDrop {
    kind: DropKind,
    fall_speed: f32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DropKind {
    Shard,
    DustOrb,
}

impl DropKind {
    const ALL: [Self; 2] = [Self::Shard, Self::DustOrb];

    fn config(self, data: &GameData) -> &BossDropConfig {
        let drops = &data.gameplay.room_flow.boss_drops;
        match self {
            Self::Shard => &drops.shard,
            Self::DustOrb => &drops.orb,
        }
    }

    fn sheet(self) -> &'static str {
        match self {
            Self::Shard => "pickup_shard",
            Self::DustOrb => "pickup_dust_orb",
        }
    }
}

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

/// A boss down drops its shard and its dust orb where it fell (or on the
/// room's bonus spot, with no body to be found), once a room.
pub(super) fn drop_what_the_boss_held(
    mut commands: Commands,
    resources: DropResources,
    sheets: Res<SpriteSheets>,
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
                .map(|room| Vec2::new(room.bonus.x_h, room.bonus.y_h + 1.0) * H_WORLD_UNITS)
        })
        .unwrap_or_default();
    for (place, kind) in DropKind::ALL.into_iter().enumerate() {
        let Some(sheet) = sheets.0.get(kind.sheet()) else {
            continue;
        };
        let side = if place == 0 { -1.0 } else { 1.0 };
        let at = fell_at + Vec2::X * side * drops.spread_h / 2.0 * H_WORLD_UNITS;
        let mut sprite = Sprite::from_image(sheet.image.clone());
        sprite.custom_size = Some(Vec2::splat(drops.size_h * H_WORLD_UNITS));
        let config = kind.config(&data);
        commands.spawn((
            sprite,
            Transform::from_translation(at.extend(4.6)),
            Glowing {
                color: Color::from(config.color),
                radius_h: drops.size_h,
                brightness: 0.7,
            },
            BossDrop {
                kind,
                fall_speed: 0.0,
            },
            RoomEntity,
        ));
        session.boss_drops_left = session.boss_drops_left.saturating_add(1);
    }
}

/// What a boss dropped falls to the floor and bobs there; the hero takes it
/// by touching it, and it is paid into the saved game.
pub(super) fn pick_up_what_the_boss_held(
    mut commands: Commands,
    resources: DropResources,
    time: Res<Time>,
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
    let hero = player.single().ok();
    for (entity, mut drop, mut transform) in &mut drops {
        let bottom = transform.translation.y - half_height;
        if let Some(floor) = surfaces.floor_below(transform.translation.x, bottom)
            && bottom > floor
        {
            drop.fall_speed += gravity * time.delta_secs();
            transform.translation.y =
                (bottom - drop.fall_speed * time.delta_secs()).max(floor) + half_height;
        }
        let Some(hero) = hero else {
            continue;
        };
        if transform
            .translation
            .truncate()
            .distance(hero.translation.truncate())
            > config.reach_h * H_WORLD_UNITS
        {
            continue;
        }
        let slot = save.slot_mut();
        match drop.kind {
            DropKind::Shard => slot.shards += 1,
            DropKind::DustOrb => slot.dust_orbs += 1,
        }
        save.write(&preferences);
        session.boss_drops_left = session.boss_drops_left.saturating_sub(1);
        sounds.push(SoundCue::Pickup);
        let reward = drop.kind.config(&data);
        lift_label(
            &mut commands,
            &data,
            hero,
            &reward.label,
            Color::from(reward.color),
        );
        commands.entity(entity).despawn();
    }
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
            font_size: FontSize::Px(drops.label_px * fonts::FLOATING_TEXT_RESOLUTION),
            ..default()
        },
        TextColor(color),
        FontRole::BoldItalic,
        Transform::from_translation(above.extend(20.0))
            .with_scale(Vec3::splat(fonts::FLOATING_TEXT_RESOLUTION.recip())),
        Lift {
            timer: Timer::from_seconds(drops.label_s.max(0.01), TimerMode::Once),
            from: above,
            rise: drops.label_rise_h * H_WORLD_UNITS,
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
