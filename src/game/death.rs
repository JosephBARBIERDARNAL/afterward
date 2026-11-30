//! The player's death, staged before the run ends (`moments.death` of
//! `config/gameplay.yaml`). The enemies give up the fight and walk off the
//! body, fading out; the camera closes on it; the body fades away where it
//! lies with sparks rising off it; the screen goes black, and the run ends on
//! the screen the black then lifts off.
//!
//! `PlayerBody::dying_s` is the whole state: the fatal blow sets it, and
//! everything here reads the scene off it. A fall out of the room skips the
//! scene, as there is nothing left in sight to stage it on.

use super::*;
use crate::game::combat::{EnemyHealthBar, EnemyHealthBarBackground, EnemyShieldIcon};

/// The far edge of a body, from its middle, for a walk's ledge test: the same
/// stride the enemy AI tests a floor with.
const STRIDE: f32 = HALF_BODY_WIDTH;

#[derive(SystemParam)]
pub(super) struct DeathResources<'w> {
    time: Res<'w, Time>,
    data: Res<'w, GameData>,
    random: ResMut<'w, RandomState>,
    focus: ResMut<'w, CameraFocus>,
    sounds: ResMut<'w, SoundQueue>,
    next_screen: ResMut<'w, NextState<GameScreen>>,
}

/// Runs the scene's clock: closes the camera on the body, fades it out with
/// the sparks rising off it, brings the black down once it is gone, and ends the
/// run when the screen is black.
pub(super) fn stage_the_death(
    mut commands: Commands,
    resources: DeathResources,
    mut players: Query<(&mut PlayerBody, &Transform, &mut Sprite)>,
) {
    let DeathResources {
        time,
        data,
        mut random,
        mut focus,
        mut sounds,
        mut next_screen,
    } = resources;
    let Ok((mut player, transform, mut sprite)) = players.single_mut() else {
        return;
    };
    let Some(dying_s) = player.dying_s.as_mut() else {
        return;
    };
    let scene = &data.gameplay.moments.death;
    let before = *dying_s;
    *dying_s += time.delta_secs();
    let now = *dying_s;

    // Slow off the mark and slow onto it.
    let closing = (now / scene.zoom_s).min(1.0);
    let eased = closing * closing * (3.0 - 2.0 * closing);
    let body = transform.translation.truncate();
    focus.hold(
        body / H_WORLD_UNITS,
        1.0 + (scene.zoom - 1.0) * eased,
        eased,
    );

    // The body fades where it lies, and the sparks leave it as it goes.
    let vanished = |at: f32| ((at - scene.vanish_at_s) / scene.vanish_s).clamp(0.0, 1.0);
    sprite.color = Color::WHITE.with_alpha(1.0 - vanished(now));
    if before < scene.vanish_at_s && now >= scene.vanish_at_s {
        sounds.push(SoundCue::DeathVanish);
    }
    let sent = |at: f32| {
        u16::try_from((f32::from(scene.motes) * vanished(at)).floor() as i32).unwrap_or(0)
    };
    let color = Color::from(scene.mote_color);
    for _ in sent(before)..sent(now) {
        let from = body
            + Vec2::new((random.roll() - 0.5) * 0.6, (random.roll() - 0.5) * 0.9) * H_WORLD_UNITS;
        let to = from
            + Vec2::new((random.roll() - 0.5) * 1.2, 2.0 + 2.5 * random.roll()) * H_WORLD_UNITS;
        let swirl = (random.roll() - 0.5) * 1.4;
        let life_s = 0.9 + 0.9 * random.roll();
        motes::Mote::send(
            &mut commands,
            (from, to),
            swirl,
            false,
            (0.0, life_s),
            color,
        );
    }

    let gone_at_s = scene.vanish_at_s + scene.vanish_s;
    if before < gone_at_s && now >= gone_at_s {
        wash::Wash::spawn(&mut commands, Color::BLACK, (0.0, 1.0), scene.black_s);
    }
    if now >= scene.ends_at_s() {
        next_screen.set(GameScreen::Dead);
    }
}

/// What hangs over an enemy: its health bar and the icons of its armor.
type EnemyOverheads = Or<(
    With<EnemyHealthBar>,
    With<EnemyHealthBarBackground>,
    With<EnemyShieldIcon>,
)>;

/// Turns every enemy still standing away from the body: the fight is over.
/// Each drops what it was winding up and walks off at
/// `moments.death.enemies_leave_pace` of its pace, keeping to its floor,
/// fading out as it goes; their health bars and shields go at once.
pub(super) fn leave_the_fallen(
    mut commands: Commands,
    (time, data, sheets, session): (Res<Time>, Res<GameData>, Res<SpriteSheets>, Res<RunSession>),
    players: Query<(&PlayerBody, &Transform), Without<EnemyBody>>,
    mut enemies: Query<(
        &mut EnemyBody,
        &mut Transform,
        &mut Sprite,
        &mut AnimatedSprite,
    )>,
    platforms: Query<&PlatformSurface>,
    bars: Query<Entity, EnemyOverheads>,
) {
    let Ok((player, player_transform)) = players.single() else {
        return;
    };
    let Some(dying_s) = player.dying_s else {
        return;
    };
    for bar in &bars {
        commands.entity(bar).despawn();
    }
    let scene = &data.gameplay.moments.death;
    let dt = time.delta_secs().min(0.05);
    let surfaces = Platforms(platforms.iter().collect());
    let Some(room) = data.rooms.get(&session.room_id) else {
        return;
    };
    let room_width = room.size.width_h * H_WORLD_UNITS;
    let lip_margin = data.enemies.jumping.ledge_margin_h * H_WORLD_UNITS;
    let faded = ((dying_s - scene.enemies_fade_from_s) / scene.enemies_fade_s).clamp(0.0, 1.0);
    for (mut enemy, mut transform, mut sprite, mut animation) in &mut enemies {
        if enemy.health <= 0.0 {
            continue;
        }
        enemy.engaged = false;
        enemy.windup_remaining = 0.0;
        enemy.combo_hit_pending = None;
        enemy.stance = None;
        enemy.knockback_velocity = 0.0;
        let away = match transform.translation.x - player_transform.translation.x {
            offset if offset.abs() > f32::EPSILON => offset.signum(),
            _ => enemy.facing,
        };
        let feet = Vec2::new(transform.translation.x, enemy.home_y - enemy.feet_offset);
        let wanted_x = (feet.x
            + away * enemy.movement_speed_h_s * scene.enemies_leave_pace * H_WORLD_UNITS * dt)
            .clamp(HALF_BODY_WIDTH, room_width - HALF_BODY_WIDTH);
        let next_x = surfaces.blocked_x(feet.x, wanted_x, feet.y);
        let lip = away * lip_margin;
        let keeps_its_floor = enemy.flight.is_some()
            || surfaces
                .standing_on(next_x + lip, feet.y, STRIDE + lip.abs())
                .is_some();
        let walking = keeps_its_floor && (next_x - feet.x).abs() > f32::EPSILON;
        if walking {
            transform.translation.x = next_x;
        }
        sprite.flip_x = away < 0.0;
        sprite.color = Color::WHITE.with_alpha(1.0 - faded);
        combat::set_enemy_animation(
            &mut sprite,
            &mut animation,
            &sheets,
            &enemy.type_id,
            if walking { "walk" } else { "idle" },
        );
    }
}

/// Lifts the black a death ended on off the screen the run ends on. A fall
/// out of the room ends with no black to lift.
pub(super) fn lift_the_black(
    mut commands: Commands,
    data: Res<GameData>,
    washes: Query<Entity, With<wash::Wash>>,
) {
    if washes.is_empty() {
        return;
    }
    for wash in &washes {
        commands.entity(wash).despawn();
    }
    wash::Wash::spawn(
        &mut commands,
        Color::BLACK,
        (1.0, 0.0),
        data.gameplay.moments.death.lift_s,
    );
}
