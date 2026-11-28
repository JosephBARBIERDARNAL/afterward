//! The fading copies the player leaves behind while something speeds them:
//! hits thrown faster, a run faster than the legs alone allow, a Pounce's
//! leap. The middle of a dash, where nothing reaches the player, leaves them
//! too.

use super::*;
use bevy::sprite::Anchor;

/// A copy of a body left where it stood a moment ago.
#[derive(Component)]
pub(crate) struct Afterimage;

/// A sprite fading out from `alpha` over its timer, then taken away.
#[derive(Component)]
pub(crate) struct Fading {
    pub(crate) timer: Timer,
    pub(crate) alpha: f32,
}

pub(crate) fn update_fading(
    mut commands: Commands,
    time: Res<Time>,
    mut fading: Query<(Entity, &mut Sprite, &mut Fading)>,
) {
    for (entity, mut sprite, mut fade) in &mut fading {
        fade.timer.tick(time.delta());
        if fade.timer.is_finished() {
            commands.entity(entity).despawn();
            continue;
        }
        sprite
            .color
            .set_alpha(fade.alpha * fade.timer.fraction_remaining());
    }
}

pub(crate) fn leave_afterimages(
    mut commands: Commands,
    time: Res<Time>,
    data: Res<GameData>,
    players: Query<(&Sprite, Option<&Anchor>, &Transform, &PlayerBody)>,
    // When the player last left a copy behind.
    mut last: Local<f32>,
) {
    let config = &data.gameplay.effects.tells;
    let tuning = &data.gameplay.player;
    let now = time.elapsed_secs();
    let Ok((sprite, anchor, transform, player)) = players.single() else {
        return;
    };
    let untouchable = player.dash_s.is_some_and(|elapsed_s| {
        (tuning.dash.invulnerable_from_s..=tuning.dash.invulnerable_to_s).contains(&elapsed_s)
    });
    let fast_hits = matches!(
        player.action,
        Some(PlayerAction::Strike { speed, .. }) if speed > 1.02
    );
    let fast_run =
        player.grounded && player.velocity.x.abs() > tuning.max_speed_h_s * H_WORLD_UNITS * 1.02;
    let tint = if untouchable {
        Color::from(config.speed_color).mix(&Color::WHITE, 0.4)
    } else if player.pounce.is_some() {
        Color::from(config.power_color)
    } else if fast_hits {
        Color::from(config.boosted_color)
    } else if fast_run {
        Color::from(config.speed_color)
    } else {
        return;
    };
    if now - *last < config.afterimage_every_s {
        return;
    }
    *last = now;
    let mut copy = sprite.clone();
    copy.color = tint.with_alpha(config.afterimage_alpha);
    commands.spawn((
        copy,
        anchor.copied().unwrap_or_default(),
        Transform::from_translation(transform.translation - Vec3::Z * 0.2),
        Afterimage,
        Fading {
            timer: Timer::from_seconds(config.afterimage_s, TimerMode::Once),
            alpha: config.afterimage_alpha,
        },
        RoomEntity,
    ));
}
