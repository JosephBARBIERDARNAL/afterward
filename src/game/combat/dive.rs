//! A flier's dive (its attack's `dive`, Chapter 6's Inkwing): over the
//! wind-up a thin line runs from its body to its mark, following them; as
//! the wind-up ends the flier throws itself down that line
//! (`Stance::Diving`), then glides back up (`Stance::Gliding`).
//! `update_enemy_ai` moves it.

use bevy::sprite::Anchor;

use super::*;
use crate::data::HexColor;

/// How far over its mark's feet a dive aims its own, so one at a mark on a
/// floor skims it rather than stopping short.
const SKIM: f32 = 0.05 * H_WORLD_UNITS;
/// How thick the line is, in world units, and how dark it is as the wind-up
/// begins and as it ends.
const LINE_WIDTH: f32 = 2.0;
const LINE_ALPHA: [f32; 2] = [0.3, 0.95];

/// The line a dive will take, shown while `diver` winds up.
#[derive(Component)]
pub(in crate::game) struct DiveLine {
    diver: Entity,
    color: Color,
}

type LinesQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static DiveLine,
        &'static mut Transform,
        &'static mut Sprite,
    ),
    (Without<PlayerBody>, Without<EnemyBody>),
>;

/// Where a diver's feet make for, with its mark's at `mark_feet`.
pub(super) fn aim(mark_feet: Vec2) -> Vec2 {
    mark_feet + Vec2::Y * SKIM
}

/// Sets a flier down with its feet at `feet`.
pub(super) fn carry(enemy: &mut EnemyBody, transform: &mut Transform, feet: Vec2) {
    transform.translation.x = feet.x;
    enemy.home_y = feet.y + enemy.feet_offset + enemy.hover;
    transform.translation.y = enemy.home_y;
}

/// Starts the line `diver` shows while it winds up.
pub(super) fn draw_the_line(commands: &mut Commands, diver: Entity, color: HexColor) {
    let color = Color::from(color);
    commands.spawn((
        Transform::from_xyz(0.0, 0.0, 2.9),
        Sprite::from_color(color.with_alpha(0.0), Vec2::ONE),
        Anchor::CENTER_LEFT,
        DiveLine { diver, color },
        RoomEntity,
    ));
}

/// Runs each line from its diver to where it would dive now, darkening as the
/// wind-up ends, and takes it away once the dive begins or is knocked out of
/// it.
pub(in crate::game) fn show_the_dive_lines(
    mut commands: Commands,
    players: Query<&Transform, With<PlayerBody>>,
    divers: Query<(&EnemyBody, &Transform), Without<DeadEnemy>>,
    mut lines: LinesQuery,
) {
    let Ok(player) = players.single() else {
        return;
    };
    let mark_feet = player.translation.truncate() - Vec2::Y * 0.5 * H_WORLD_UNITS;
    for (entity, line, mut transform, mut sprite) in &mut lines {
        let Some((enemy, at, attack)) = divers
            .get(line.diver)
            .ok()
            .filter(|(enemy, _)| enemy.windup_remaining > 0.0)
            .and_then(|(enemy, at)| {
                let attack = enemy.attacks.get(enemy.active_attack)?;
                attack.dive.is_some().then_some((enemy, at, attack))
            })
        else {
            commands.entity(entity).despawn();
            continue;
        };
        let from = at.translation.truncate();
        let feet = from - Vec2::Y * (enemy.feet_offset + enemy.hover);
        let way = aim(mark_feet) - feet;
        let [faint, dark] = LINE_ALPHA;
        let nearness = (1.0 - enemy.windup_remaining / attack.windup_s).clamp(0.0, 1.0);
        transform.translation = from.extend(transform.translation.z);
        transform.rotation = Quat::from_rotation_z(way.to_angle());
        sprite.custom_size = Some(Vec2::new(way.length(), LINE_WIDTH));
        sprite.color = line.color.with_alpha(faint + (dark - faint) * nearness);
    }
}
