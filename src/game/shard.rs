//! What a chapter finished pays. Its boss down, the chapter is cleared: the
//! first time it ever is, the saved game is paid one shard
//! (`room_flow.shard` of `config/gameplay.yaml`), to spend at the Hub's
//! merchant. Max health is left alone here: it grows with the level a run's
//! experience pays for (`progression.rs`).
//!
//! The shard is shown in gold: a small label lifts off the hero's head and
//! fades.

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
    let chapter = u16::from(session.chapter_id);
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
/// reward is shown.
fn lift_label(
    commands: &mut Commands,
    data: &GameData,
    transform: &Transform,
    label: &str,
    color: Color,
) {
    let shard = &data.gameplay.room_flow.shard;
    // The body stands `body_height_h` tall on its feet, half an H below its
    // middle.
    let feet = -H_WORLD_UNITS / 2.0;
    let head = feet + data.player_animations.body_height_h * H_WORLD_UNITS;
    let above = transform.translation.truncate() + Vec2::Y * (head + 0.15 * H_WORLD_UNITS);
    commands.spawn((
        Text2d::new(label.to_owned()),
        TextFont {
            font_size: FontSize::Px(shard.label_px * fonts::FLOATING_TEXT_RESOLUTION),
            ..default()
        },
        TextColor(color),
        FontRole::BoldItalic,
        Transform::from_translation(above.extend(20.0))
            .with_scale(Vec3::splat(fonts::FLOATING_TEXT_RESOLUTION.recip())),
        Lift {
            timer: Timer::from_seconds(shard.label_s.max(0.01), TimerMode::Once),
            from: above,
            rise: shard.label_rise_h * H_WORLD_UNITS,
        },
        Unlit,
        RoomEntity,
    ));
}

/// Lifts the label off the head and fades it out.
pub(super) fn show_the_shard(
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
