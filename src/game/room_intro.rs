//! Room entrance: the hero forms out of smoke on the room's spawn point and
//! holds idle (input locked) while the enemies come in one after another (each
//! in its chapter's way, `entrances.rs`),
//! then the fight starts. Timings live in `room_flow.room_intro` of
//! `config/gameplay.yaml`.

use super::*;
use crate::game::entrances::EnemyEntrance;

pub(super) fn start_room_intro(
    data: Res<GameData>,
    session: Res<RunSession>,
    pan: Res<RoomPan>,
    mut timer: ResMut<PhaseTimer>,
) {
    let intro = &data.gameplay.room_flow.room_intro;
    // Nobody materializes in a room without enemies: it opens as soon as the
    // player has walked in.
    let duration_s = if !session.has_enemies(&data) {
        intro.enemies_start_s()
    } else {
        intro.duration_s()
    };
    timer.0 = Timer::from_seconds(duration_s, TimerMode::Once);
    // A room drifted into has been forming the player since before the camera
    // landed; the entrance picks up where the slide left it rather than
    // starting over.
    if pan.drifted_in {
        timer
            .0
            .set_elapsed(std::time::Duration::from_secs_f32(intro.early_start_s));
    }
}

/// How far into the room's entrance we are. It begins `early_start_s` before
/// the camera lands, so the player is already forming out of the smoke while
/// the room slides into frame.
pub(super) fn entrance_elapsed_s(
    screen: GameScreen,
    timer: &PhaseTimer,
    early_start_s: f32,
) -> f32 {
    match screen {
        GameScreen::RoomIntro => timer.0.elapsed_secs(),
        GameScreen::Panning => {
            (timer.0.elapsed_secs() - (timer.0.duration().as_secs_f32() - early_start_s)).max(0.0)
        }
        _ => 0.0,
    }
}

pub(super) fn update_room_intro(
    time: Res<Time>,
    data: Res<GameData>,
    session: Res<RunSession>,
    mut timer: ResMut<PhaseTimer>,
    mut next_screen: ResMut<NextState<GameScreen>>,
    mut sounds: ResMut<SoundQueue>,
) {
    let enemies_start_s = data.gameplay.room_flow.room_intro.enemies_start_s();
    let has_enemies = session.has_enemies(&data);
    let before_s = timer.0.elapsed_secs();
    timer.0.tick(time.delta());
    if has_enemies
        && before_s < enemies_start_s
        && timer.0.elapsed_secs() >= enemies_start_s
        && let Some(room) = data.rooms.get(&session.room_id)
    {
        sounds.push(SoundCue::enemies_appear(&data, room.chapter_id));
    }
    if timer.0.is_finished() {
        next_screen.set(if session.room_id == 10 {
            GameScreen::BossIntro
        } else {
            GameScreen::Playing
        });
    }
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
    let elapsed_s = entrance_elapsed_s(*screen.get(), &timer, intro.early_start_s);

    if let Ok((mut player, mut transform, mut sprite, mut animation)) = players.single_mut()
        && let Some(room) = data.rooms.get(&session.room_id)
    {
        transform.translation.x = room.player_spawn.x_h * H_WORLD_UNITS;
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
    for (entity, enemy, mut entrance, mut transform, mut sprite) in &mut enemies {
        let appear = ((elapsed_s - intro.enemies_start_s() - entrance.delay_s)
            / intro.enemy_appear_s)
            .clamp(0.0, 1.0);
        entrance.pose(
            appear,
            enemy,
            &mut transform,
            &mut sprite,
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
