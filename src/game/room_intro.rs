//! Room entrance: the hero forms out of smoke on the room's spawn point and
//! holds idle (input locked) while the enemies come in one after another (each
//! in its chapter's way, `entrances.rs`),
//! then the fight starts. Timings live in `room_flow.room_intro` of
//! `config/gameplay.yaml`.

use super::*;
use crate::game::entrances::EnemyEntrance;

pub(super) fn start_room_intro(
    data: Res<GameData>,
    mut session: ResMut<RunSession>,
    mut timer: ResMut<PhaseTimer>,
) {
    let intro = &data.gameplay.room_flow.room_intro;
    // The hero falls in from the main menu's roof only where no enemies
    // wait to come in after them.
    session.falling_in &= !session.has_enemies(&data);
    // Nobody materializes in a room without enemies: it opens as soon as the
    // player has walked in, or has fallen to their spawn.
    let falling_in = session
        .falling_in
        .then(|| data.rooms.get(&session.room_id))
        .flatten();
    let duration_s = if let Some(room) = falling_in {
        fall_in(&data, room).1
    } else if !session.has_enemies(&data) {
        intro.enemies_start_s()
    } else {
        intro.duration_s()
    };
    timer.0 = Timer::from_seconds(duration_s, TimerMode::Once);
    if session.walked_in {
        // The hero is standing there already: the enemies come in at once.
        timer
            .0
            .tick(std::time::Duration::from_secs_f32(intro.enemies_start_s()));
    }
}

/// Where the hero falling into the room from the main menu's roof starts,
/// their feet `fall_in_h` over the room's top, in H, and how long they take,
/// thrown down at `fall_in_speed_h_s` under the player's gravity, to reach
/// its spawn.
fn fall_in(data: &GameData, room: &RoomConfig) -> (f32, f32) {
    let intro = &data.gameplay.room_flow.room_intro;
    let gravity = data.gameplay.player.gravity_h_s2;
    let from_h = room.size.height_h + intro.fall_in_h;
    let drop_h = (from_h - room.spawn().y_h).max(0.0);
    let speed = intro.fall_in_speed_h_s;
    let fall_s = ((speed * speed + 2.0 * gravity * drop_h).sqrt() - speed) / gravity;
    (from_h, fall_s)
}

/// How far into the room's entrance we are: nowhere yet while the smoke is
/// still crossing the dark towards it.
pub(super) fn entrance_elapsed_s(screen: GameScreen, timer: &PhaseTimer) -> f32 {
    if screen == GameScreen::RoomIntro {
        timer.0.elapsed_secs()
    } else {
        0.0
    }
}

pub(super) fn update_room_intro(
    time: Res<Time>,
    data: Res<GameData>,
    mut session: ResMut<RunSession>,
    mut timer: ResMut<PhaseTimer>,
    mut next_screen: ResMut<NextState<GameScreen>>,
    mut sounds: ResMut<SoundQueue>,
) {
    let enemies_start_s = data.gameplay.room_flow.room_intro.enemies_start_s();
    let has_enemies = session.has_enemies(&data);
    let before_s = timer.0.elapsed_secs();
    timer.0.tick(time.delta());
    if has_enemies && before_s < enemies_start_s && timer.0.elapsed_secs() >= enemies_start_s {
        sounds.push(SoundCue::enemies_appear(data.chapter(session.chapter_id)));
    }
    if timer.0.is_finished() {
        // The fall goes on into the room, under the player's own gravity.
        session.falling_in = false;
        next_screen.set(GameScreen::Playing);
    }
}

/// The room has opened. Only told once the intro is over, so that its last
/// frame does not stand a hero who walked in back on the spawn.
pub(super) fn end_room_intro(mut session: ResMut<RunSession>) {
    session.walked_in = false;
}

#[derive(SystemParam)]
pub(super) struct RoomIntroPoseResources<'w> {
    screen: Res<'w, State<GameScreen>>,
    timer: Res<'w, PhaseTimer>,
    data: Res<'w, GameData>,
    session: Res<'w, RunSession>,
    sheets: Res<'w, SpriteSheets>,
}

type IntroPlayers<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut PlayerBody,
        &'static mut Transform,
        &'static mut Sprite,
        &'static mut AnimatedSprite,
    ),
    Without<EnemyBody>,
>;
type IntroEnemies<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static EnemyBody,
        &'static mut EnemyEntrance,
        &'static mut Transform,
        &'static mut Sprite,
        &'static mut AnimatedSprite,
    ),
    Without<PlayerBody>,
>;
type IntroHealthBars<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Sprite,
        AnyOf<(
            &'static EnemyHealthBar,
            &'static EnemyHealthBarBackground,
            &'static EnemyShieldIcon,
        )>,
    ),
    (Without<PlayerBody>, Without<EnemyBody>),
>;

/// Poses the player and enemies for the current point of the intro. It also
/// runs while the room fades in, holding everyone at the intro's start so the
/// room opens empty.
pub(super) fn pose_room_intro(
    resources: RoomIntroPoseResources,
    mut players: IntroPlayers,
    mut enemies: IntroEnemies,
    mut health_bars: IntroHealthBars,
) {
    let RoomIntroPoseResources {
        screen,
        timer,
        data,
        session,
        sheets,
    } = resources;
    let intro = &data.gameplay.room_flow.room_intro;
    let elapsed_s = entrance_elapsed_s(*screen.get(), &timer);

    if let Ok((mut player, mut transform, mut sprite, mut animation)) = players.single_mut()
        && let Some(room) = data.rooms.get(&session.room_id)
        && session.falling_in
    {
        // Hopped off the main menu's roof: still falling as they were when
        // they dropped out of it, in through the top of the view onto the
        // spawn, and handed to the player's own gravity at the speed the
        // drop has reached.
        let gravity = data.gameplay.player.gravity_h_s2 * H_WORLD_UNITS;
        let speed = intro.fall_in_speed_h_s * H_WORLD_UNITS;
        let fallen_s = timer.0.elapsed_secs();
        let (from_h, _) = fall_in(&data, room);
        transform.translation.x = room.spawn().x_h * H_WORLD_UNITS;
        transform.translation.y =
            (from_h + 0.5) * H_WORLD_UNITS - speed * fallen_s - 0.5 * gravity * fallen_s * fallen_s;
        player.velocity = Vec2::new(0.0, -speed - gravity * fallen_s);
        player.facing = 1.0;
        sprite.flip_x = false;
        sprite.color = Color::WHITE;
        set_animation(&mut sprite, &mut animation, &sheets, "player_descend", true);
    } else if let Ok((mut player, mut transform, mut sprite, mut animation)) = players.single_mut()
        && let Some(room) = data.rooms.get(&session.room_id)
        && !session.walked_in
    {
        transform.translation.x = room.spawn().x_h * H_WORLD_UNITS;
        player.velocity = Vec2::ZERO;
        player.facing = 1.0;
        sprite.flip_x = false;
        // Nobody stands in the room until the smoke gives them back: the hero
        // forms out of it over `player_form_s`, then stands. The clip is set
        // only once the entrance has begun, so it starts on its first frame
        // rather than playing itself out while the camera is still crossing.
        sprite.color = Color::WHITE.with_alpha(if elapsed_s > 0.0 { 1.0 } else { 0.0 });
        if elapsed_s > 0.0 {
            let forming = elapsed_s < intro.player_form_s;
            let key = if forming {
                "player_materialize"
            } else {
                "player_idle"
            };
            let fresh = animation.sheet != key;
            set_animation(&mut sprite, &mut animation, &sheets, key, !forming);
            // The swirls are spread over the window the hero is given back in,
            // rather than played at the sheet's own pace.
            if fresh && forming {
                animation.timer = Timer::from_seconds(
                    (intro.player_form_s / animation.frames as f32).max(f32::EPSILON),
                    TimerMode::Repeating,
                );
            }
        }
    }

    let mut appearances = BTreeMap::new();
    for (entity, enemy, mut entrance, mut transform, mut sprite, mut animation) in &mut enemies {
        let appear = ((elapsed_s - intro.enemies_start_s() - entrance.delay_s)
            / intro.enemy_appear_s)
            .clamp(0.0, 1.0);
        entrance.pose(
            appear,
            enemy,
            &mut transform,
            (&mut sprite, &mut animation, &sheets),
            &data.gameplay.moments.enemy_entrance,
        );
        appearances.insert(entity, appear);
    }
    for (mut sprite, (fill, background, shield)) in &mut health_bars {
        let enemy = fill
            .map(|bar| bar.enemy)
            .or_else(|| background.map(|bar| bar.enemy))
            .or_else(|| shield.map(|icon| icon.enemy));
        if let Some(appear) = enemy.and_then(|enemy| appearances.get(&enemy)) {
            sprite.color = sprite.color.with_alpha(*appear);
        }
    }
}
