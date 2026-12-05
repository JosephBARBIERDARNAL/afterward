//! What a chapter finished pays. Its boss down, the chapter is cleared: the
//! first time it ever is, the saved game is paid one shard
//! (`room_flow.shard` of `config/gameplay.yaml`), to spend at the Hub's
//! merchant. Then, once the boss room's door opens — its bonus taken, or
//! none left to offer — and the room is back on screen, max health grows
//! (`room_flow.vigor`).
//!
//! Both are shown in gold: a small label lifts off the head, and the vigor
//! flares the health bar's frame as well.

use super::*;
use crate::game::session::Playtest;
use bevy::text::FontSize;

/// The label lifting off the head and fading.
#[derive(Component)]
pub(super) struct Lift {
    timer: Timer,
    from: Vec2,
    rise: f32,
}

/// How long is left of the health bar frame's flare, and its whole length.
#[derive(Resource, Default)]
pub(super) struct FrameFlare {
    left_s: f32,
    length_s: f32,
}

pub(super) fn grow_hardier(
    mut commands: Commands,
    data: Res<GameData>,
    screen: Res<State<GameScreen>>,
    mut session: ResMut<RunSession>,
    mut flare: ResMut<FrameFlare>,
    player: Query<&Transform, With<PlayerBody>>,
) {
    if *screen.get() != GameScreen::Playing || !session.way_open || session.hardier {
        return;
    }
    session.hardier = true;
    if !session.in_a_boss_room() {
        return;
    }
    let vigor = &data.gameplay.room_flow.vigor;
    session.max_health += vigor.max_health;
    session.health += vigor.max_health;
    *flare = FrameFlare {
        left_s: vigor.frame_flash_s,
        length_s: vigor.frame_flash_s.max(f32::EPSILON),
    };
    let Ok(transform) = player.single() else {
        return;
    };
    lift_label(
        &mut commands,
        &data,
        transform,
        &vigor.label,
        Color::from(vigor.color),
    );
}

/// A chapter cleared for the first time — its boss down — pays the saved
/// game one shard, and says so over the hero's head.
pub(super) fn earn_the_chapter_shard(
    mut commands: Commands,
    data: Res<GameData>,
    preferences: Res<PreferencesDir>,
    screen: Res<State<GameScreen>>,
    session: Res<RunSession>,
    mut save: ResMut<PlayerSave>,
    player: Query<&Transform, With<PlayerBody>>,
) {
    if *screen.get() != GameScreen::Playing
        || !session.room_cleared
        || !session.in_a_boss_room()
        || session.playtest != Playtest::default()
    {
        return;
    }
    let chapter = RoomConfig::chapter_index(session.room_id) + 1;
    // A chapter pays once, whatever the run: the insert says it is the first
    // time this game has cleared it.
    if !save.slot_mut().chapters_cleared.insert(chapter) {
        return;
    }
    save.slot_mut().shards += 1;
    save.write(&preferences);
    let shard = &data.gameplay.room_flow.shard;
    let (label, color) = (shard.label.clone(), Color::from(shard.color));
    let Ok(transform) = player.single() else {
        return;
    };
    lift_label(&mut commands, &data, transform, &label, color);
}

/// Lifts a word off the hero's head and fades it, the way a chapter's
/// rewards are shown.
fn lift_label(
    commands: &mut Commands,
    data: &GameData,
    transform: &Transform,
    label: &str,
    color: Color,
) {
    let vigor = &data.gameplay.room_flow.vigor;
    // The body stands `body_height_h` tall on its feet, half an H below its
    // middle.
    let feet = -H_WORLD_UNITS / 2.0;
    let head = feet + data.player_animations.body_height_h * H_WORLD_UNITS;
    let above = transform.translation.truncate() + Vec2::Y * (head + 0.15 * H_WORLD_UNITS);
    commands.spawn((
        Text2d::new(label.to_owned()),
        TextFont {
            font_size: FontSize::Px(vigor.label_px * fonts::FLOATING_TEXT_RESOLUTION),
            ..default()
        },
        TextColor(color),
        FontRole::BoldItalic,
        Transform::from_translation(above.extend(20.0))
            .with_scale(Vec3::splat(fonts::FLOATING_TEXT_RESOLUTION.recip())),
        Lift {
            timer: Timer::from_seconds(vigor.label_s.max(0.01), TimerMode::Once),
            from: above,
            rise: vigor.label_rise_h * H_WORLD_UNITS,
        },
        Unlit,
        RoomEntity,
    ));
}

/// Lifts and fades the label and lets the health bar's frame flare and settle.
pub(super) fn show_the_vigor(
    mut commands: Commands,
    time: Res<Time>,
    mut flare: ResMut<FrameFlare>,
    data: Res<GameData>,
    mut lifts: Query<(Entity, &mut Lift, &mut Transform, &mut TextColor)>,
    mut frames: Query<&mut ImageNode, With<interface::HealthBarFrame>>,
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
    if flare.left_s <= 0.0 {
        return;
    }
    flare.left_s = (flare.left_s - time.delta_secs()).max(0.0);
    let glow = flare.left_s / flare.length_s;
    let gold = Color::from(data.gameplay.room_flow.vigor.color).to_linear();
    for mut frame in &mut frames {
        frame.color = Color::from(LinearRgba::WHITE.mix(&gold, glow));
    }
}
