//! The player's death, staged before the run ends (`moments.death` of
//! `config/gameplay.yaml`). The fatal blow holds the game still; the enemies
//! give up the fight and walk off the body, fading out; the camera closes on
//! it while the death clip burns the body away, embers of the run's build
//! rising off it, and drops the mask, whose eye goes out; the dark closes in
//! on the mask, and the run ends without a word. The Hub opens out of the
//! dark from the mask lying there, the camera easing back from it.
//!
//! `PlayerBody::dying_s` is the whole state: the fatal blow sets it, and
//! everything here reads the scene off it. A fall out of the room skips the
//! scene, as there is nothing left in sight to stage it on.

use super::*;
use crate::{
    data::BonusPath,
    game::{
        combat::{EnemyHealthBar, EnemyHealthBarBackground, EnemyShieldIcon},
        crossing::{Iris, IrisHole},
        screens::return_to_the_hub,
    },
};

/// The far edge of a body, from its middle, for a walk's ledge test: the same
/// stride the enemy AI tests a floor with.
const STRIDE: f32 = HALF_BODY_WIDTH;

/// The dark closing in on the mask as a run dies, or opening out from it in
/// the Hub.
#[derive(Component)]
pub(super) struct OnTheMask;

/// The dark opening out from the Hub's mask: how long it has been opening.
#[derive(Component, Default)]
pub(super) struct OpeningOnTheMask {
    opening_s: f32,
}

#[derive(SystemParam)]
pub(super) struct DeathResources<'w> {
    time: Res<'w, Time>,
    data: Res<'w, GameData>,
    session: Res<'w, RunSession>,
    hole: Res<'w, IrisHole>,
    focus: ResMut<'w, CameraFocus>,
    sounds: ResMut<'w, SoundQueue>,
    next_screen: ResMut<'w, NextState<GameScreen>>,
}

/// A number from 0 to 1 of its own for each `k` and `salt`, so the embers
/// differ without a random state to hand.
fn scatter(k: u32, salt: f32) -> f32 {
    ((k as f32 * 12.989 + salt * 78.233).sin() * 43_758.547)
        .fract()
        .abs()
}

/// Runs the scene's clock: closes the camera on the mask, lets the build's
/// embers off the burning body, closes the dark in on the mask once its eye
/// is going out, and ends the run once the dark has been shut a beat.
pub(super) fn stage_the_death(
    mut commands: Commands,
    resources: DeathResources,
    mut players: Query<(&mut PlayerBody, &Transform)>,
    mut irises: Query<&mut Iris, With<OnTheMask>>,
    camera: Query<&Transform, With<RoomCamera>>,
) {
    let DeathResources {
        time,
        data,
        session,
        hole,
        mut focus,
        mut sounds,
        mut next_screen,
    } = resources;
    let Ok((mut player, transform)) = players.single_mut() else {
        return;
    };
    let facing = player.facing;
    let Some(dying_s) = player.dying_s.as_mut() else {
        return;
    };
    let scene = &data.gameplay.moments.death;
    let before = *dying_s;
    *dying_s += time.delta_secs();
    let now = *dying_s;

    let feet = transform.translation.truncate() - Vec2::Y * H_WORLD_UNITS / 2.0;
    let mask = feet + Vec2::new(facing * scene.mask_ahead_h, scene.mask_up_h) * H_WORLD_UNITS;
    let closing = (now / scene.zoom_s).min(1.0);
    let eased = closing * closing * (3.0 - 2.0 * closing);
    focus.hold(
        mask / H_WORLD_UNITS,
        1.0 + (scene.zoom - 1.0) * eased,
        eased,
    );
    if before < scene.vanish_sound_at_s && now >= scene.vanish_sound_at_s {
        sounds.push(SoundCue::DeathVanish);
    }

    // The build burns off the body, each ember of the colour of a bonus the
    // run held, so the more of a path, the more of its colour.
    let embers = &scene.embers;
    let let_go = |at_s: f32| {
        let done = ((at_s - embers.from_s) / embers.over_s).clamp(0.0, 1.0);
        u32::try_from((done * embers.count as f32) as i64).unwrap_or(0)
    };
    let (sent, due) = (let_go(before), let_go(now));
    if due > sent {
        let paths = &data.bonuses.paths;
        let mut colors: Vec<Color> = session
            .owned(&data)
            .filter(|(bonus, _)| bonus.path != BonusPath::Technique)
            .map(|(bonus, _)| paths[bonus.path].color.into())
            .collect();
        if colors.is_empty() {
            colors = data
                .gameplay
                .room_flow
                .hub
                .mask
                .mote_colors
                .iter()
                .map(|color| (*color).into())
                .collect();
        }
        let [least_rise, most_rise] = embers.rise_h;
        let [least_life, most_life] = embers.life_s;
        for (k, color) in (sent..due).zip(colors.iter().cycle().skip(sent as usize)) {
            let (a, b, c, d) = (
                scatter(k, 1.0),
                scatter(k, 2.0),
                scatter(k, 3.0),
                scatter(k, 4.0),
            );
            // Anywhere on the kneeling body, rising and blown back.
            let from = feet + Vec2::new((a - 0.5) * 0.5, 0.1 + b * 0.6) * H_WORLD_UNITS;
            let rise = least_rise + (most_rise - least_rise) * c;
            let to = from + Vec2::new(-facing * rise * 0.35 * (d + 0.3), rise) * H_WORLD_UNITS;
            motes::Mote::send(
                &mut commands,
                (from, to),
                (d - 0.5) * 1.2,
                false,
                (0.0, least_life + (most_life - least_life) * d),
                *color,
            );
        }
    }

    // The dark closes in on the mask: to a pool round it, then shut.
    if now >= scene.iris_from_s {
        let shutting = ((now - scene.iris_from_s) / scene.iris_s).min(1.0);
        let camera = camera
            .single()
            .map_or(mask, |camera| camera.translation.truncate());
        let radius = crossing::opened(
            1.0 - shutting,
            data.gameplay.room_flow.drift.hug_h * H_WORLD_UNITS,
            crossing::wide_open(&data, mask, camera),
        );
        if let Ok(mut iris) = irises.single_mut() {
            iris.center = mask;
            iris.radius = radius;
        } else {
            let iris = Iris::spawn(&mut commands, &hole, mask, radius);
            commands.entity(iris).insert(OnTheMask);
        }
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
        let keeps_its_floor = surfaces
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

/// The run ends without a word: the room is taken down behind a black that
/// holds until the Hub opens, and the next run begins there.
pub(super) fn back_to_the_hub(
    mut commands: Commands,
    (data, preferences): (Res<GameData>, Res<PreferencesDir>),
    (mut save, mut session, mut random): (
        ResMut<PlayerSave>,
        ResMut<RunSession>,
        ResMut<RandomState>,
    ),
    mut next_screen: ResMut<NextState<GameScreen>>,
) {
    wash::Wash::spawn(&mut commands, Color::BLACK, (1.0, 1.0), f32::EPSILON);
    next_screen.set(return_to_the_hub(
        &mut save,
        &preferences,
        &mut session,
        &data,
        &mut random,
    ));
}

/// Where the Hub's mask lies, in world units: where the dark opens from.
fn hub_mask(data: &GameData) -> Option<Vec2> {
    let room = data.rooms.get(&RoomConfig::HUB_ID)?;
    let up = data.gameplay.moments.death.mask_up_h;
    Some(Vec2::new(room.bonus.x_h, room.bonus.y_h + up) * H_WORLD_UNITS)
}

/// As the Hub opens after a death, the dark stands shut on the mask lying
/// there, in place of the black the run ended on.
pub(super) fn shut_on_the_mask(
    mut commands: Commands,
    (data, hole): (Res<GameData>, Res<IrisHole>),
    washes: Query<Entity, With<wash::Wash>>,
) {
    let Some(mask) = hub_mask(&data) else {
        return;
    };
    for wash in &washes {
        commands.entity(wash).despawn();
    }
    let iris = Iris::spawn(&mut commands, &hole, mask, 0.0);
    commands
        .entity(iris)
        .insert((OnTheMask, OpeningOnTheMask::default()));
}

/// Opens the Hub out of the dark from its mask, the camera held close on it
/// and easing back to its usual view, then lets the camera go.
pub(super) fn open_out_from_the_mask(
    mut commands: Commands,
    (time, data): (Res<Time>, Res<GameData>),
    mut focus: ResMut<CameraFocus>,
    mut irises: Query<(Entity, &mut Iris, &mut OpeningOnTheMask)>,
    camera: Query<&Transform, With<RoomCamera>>,
) {
    let Some(mask) = hub_mask(&data) else {
        return;
    };
    let scene = &data.gameplay.moments.death;
    for (entity, mut iris, mut opening) in &mut irises {
        opening.opening_s += time.delta_secs();
        let t = opening.opening_s / scene.open_s;
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let camera = camera
            .single()
            .map_or(mask, |camera| camera.translation.truncate());
        iris.center = mask;
        iris.radius = crossing::opened(
            t,
            data.gameplay.room_flow.drift.hug_h * H_WORLD_UNITS,
            crossing::wide_open(&data, mask, camera),
        );
        let back = t * t * (3.0 - 2.0 * t);
        focus.hold(
            mask / H_WORLD_UNITS,
            scene.zoom + (1.0 - scene.zoom) * back,
            1.0 - back,
        );
    }
}
