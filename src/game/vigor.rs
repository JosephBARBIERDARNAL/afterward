//! A room finished makes the player hardier (`room_flow.vigor` of
//! `config/gameplay.yaml`): once its door opens — its bonus taken, or none
//! left to offer — and the room is back on screen, max health grows. It is
//! shown in gold, where healing is green: a line sweeps up the body, a small
//! label lifts off the head, and the health bar's frame flares.

use super::*;
use bevy::text::FontSize;

/// The line sweeping up the body, from the feet to the top of the head.
#[derive(Component)]
pub(super) struct Sweep {
    timer: Timer,
    from: f32,
    to: f32,
}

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
    player: Query<(Entity, &Transform), With<PlayerBody>>,
) {
    if *screen.get() != GameScreen::Playing || !session.door_open || session.hardier {
        return;
    }
    session.hardier = true;
    let vigor = &data.gameplay.room_flow.vigor;
    session.max_health += vigor.max_health;
    session.health += vigor.max_health;
    *flare = FrameFlare {
        left_s: vigor.frame_flash_s,
        length_s: vigor.frame_flash_s.max(f32::EPSILON),
    };
    let Ok((entity, transform)) = player.single() else {
        return;
    };
    let color = Color::from(vigor.color);
    // The body stands `body_height_h` tall on its feet, half an H below its
    // middle.
    let feet = -H_WORLD_UNITS / 2.0;
    let head = feet + data.player_animations.body_height_h * H_WORLD_UNITS;
    commands.entity(entity).with_child((
        // Burning past white, so it blooms.
        Sprite::from_color(
            Color::from(LinearRgba::from(color) * 2.0),
            Vec2::new(0.9 * H_WORLD_UNITS, H_WORLD_UNITS / 16.0),
        ),
        Transform::from_xyz(0.0, feet, 0.5),
        Sweep {
            timer: Timer::from_seconds(vigor.sweep_s.max(0.01), TimerMode::Once),
            from: feet,
            to: head,
        },
        Unlit,
    ));
    let above = transform.translation.truncate() + Vec2::Y * (head + 0.15 * H_WORLD_UNITS);
    commands.spawn((
        Text2d::new(vigor.label.clone()),
        TextFont {
            font_size: FontSize::Px(vigor.label_px),
            ..default()
        },
        TextColor(color),
        FontRole::BoldItalic,
        Transform::from_translation(above.extend(20.0)),
        Lift {
            timer: Timer::from_seconds(vigor.label_s.max(0.01), TimerMode::Once),
            from: above,
            rise: vigor.label_rise_h * H_WORLD_UNITS,
        },
        Unlit,
        RoomEntity,
    ));
}

/// Sweeps the line up the body and lifts the label off it, each fading as it
/// goes, and lets the health bar's frame flare and settle.
pub(super) fn show_the_vigor(
    mut commands: Commands,
    time: Res<Time>,
    mut flare: ResMut<FrameFlare>,
    data: Res<GameData>,
    mut sweeps: Query<(Entity, &mut Sweep, &mut Transform, &mut Sprite), Without<Lift>>,
    mut lifts: Query<(Entity, &mut Lift, &mut Transform, &mut TextColor)>,
    mut frames: Query<&mut ImageNode, With<interface::HealthBarFrame>>,
) {
    for (entity, mut sweep, mut transform, mut sprite) in &mut sweeps {
        sweep.timer.tick(time.delta());
        let done = sweep.timer.fraction();
        // Quick off the feet, easing as it reaches the head.
        let eased = 1.0 - (1.0 - done) * (1.0 - done);
        transform.translation.y = sweep.from + (sweep.to - sweep.from) * eased;
        sprite.color.set_alpha(1.0 - done * done);
        if sweep.timer.is_finished() {
            commands.entity(entity).despawn();
        }
    }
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
