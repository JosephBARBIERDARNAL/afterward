use super::*;
use bevy::audio::{AudioPlayer, PlaybackSettings};

fn sound_count(game: &mut HeadlessGame, path: &str) -> usize {
    let world = game.app.world_mut();
    world
        .query::<&AudioPlayer>()
        .iter(world)
        .filter(|player| {
            player
                .0
                .path()
                .is_some_and(|asset| asset.path() == Path::new(path))
        })
        .count()
}

#[test]
fn ground_and_wall_jumps_play_the_takeoff_sound_and_touchdown_plays_the_landing_sound() {
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 2.5, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
  - { material: city_plating, rect_h: { x: 4, y: 1, width: 2, height: 9 } }
enemy_spawns: []
bonus: { x_h: 20, y_h: 1 }
",
    )
    .expect("the room should parse");
    game.start_run();
    let world = game.app.world_mut();
    let player = world
        .query_filtered::<Entity, With<PlayerBody>>()
        .single(world)
        .expect("one player should spawn");
    let clinging = |game: &HeadlessGame| {
        game.app
            .world()
            .get::<PlayerBody>(player)
            .expect("the player should remain spawned")
            .wall_cling
            .is_some()
    };
    let jump = "audio/sfx/jump.mp3";
    let land = "audio/sfx/jump-land.mp3";
    let before_jump = sound_count(&mut game, jump);
    let before_land = sound_count(&mut game, land);

    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.run_seconds(0.5);
    game.key(KeyCode::Space, ButtonState::Pressed);
    game.app.update();
    assert_eq!(sound_count(&mut game, jump), before_jump + 1);
    assert_eq!(sound_count(&mut game, land), before_land);

    for _ in 0..60 {
        game.app.update();
        if clinging(&game) {
            break;
        }
    }
    assert!(clinging(&game), "the first jump reaches the wall");
    game.key(KeyCode::Space, ButtonState::Released);
    game.app.update();
    game.key(KeyCode::KeyD, ButtonState::Released);
    game.tap(KeyCode::Space);
    assert_eq!(sound_count(&mut game, jump), before_jump + 2);
    assert_eq!(sound_count(&mut game, land), before_land);

    game.run_seconds(1.0);
    assert!(
        game.app
            .world()
            .get::<PlayerBody>(player)
            .expect("the player should remain spawned")
            .grounded
    );
    assert_eq!(sound_count(&mut game, land), before_land + 1);
}

#[test]
fn enemy_shots_play_their_own_sound_when_the_projectile_leaves() {
    // (type, its height off the floor, a gunshot, a discharge): a robot's
    // shot crackles, the Foreman's gun goes off, and a mage casts in silence.
    for (enemy, y, gunshot, discharge) in [
        ("rifle_unit", 1, false, true),
        ("foreman", 1, true, false),
        ("mage", 1, false, false),
    ] {
        let mut game = HeadlessGame::new();
        *game
            .app
            .world_mut()
            .resource_mut::<GameData>()
            .rooms
            .get_mut(&1)
            .expect("room 1 should exist") = yaml_serde::from_str(&format!(
            "
room_id: 1
size: {{ width_h: 24, height_h: 13.5 }}
player_spawn: {{ x_h: 3, y_h: 1 }}
platforms:
  - {{ material: city_pavement, rect_h: {{ x: 0, y: 0, width: 24, height: 1 }} }}
enemy_spawns:
  - {{ type_id: {enemy}, position_h: {{ x: 8, y: {y} }} }}
bonus: {{ x_h: 20, y_h: 1 }}
",
        ))
        .expect("the room should parse");
        game.start_run();
        let mut fired = false;
        for _ in 0..360 {
            game.app.update();
            let world = game.app.world_mut();
            fired = world
                .query::<&CombatProjectile>()
                .iter(world)
                .next()
                .is_some();
            assert_eq!(
                sound_count(&mut game, "audio/sfx/shotgun.mp3"),
                usize::from(gunshot && fired),
                "{enemy}'s gunshot at the first shot",
            );
            assert_eq!(
                sound_count(&mut game, "audio/sfx/electricity-1.wav")
                    + sound_count(&mut game, "audio/sfx/electricity-2.wav")
                    + sound_count(&mut game, "audio/sfx/electricity-3.wav"),
                usize::from(discharge && fired),
                "{enemy}'s discharge at the first shot",
            );
            if fired {
                break;
            }
        }
        assert!(fired, "{enemy} should have fired");
    }
}

/// Choosing a bonus is heard once, on the press, while the screen holds for
/// the spark; nothing more as it lets go.
#[test]
fn choosing_a_bonus_is_heard_on_the_press_alone() {
    let chosen = "audio/sfx/buy-bonus-final.wav";
    let mut game = HeadlessGame::new();
    game.start_run();
    game.defeat_enemies();
    game.take_bonus();
    let before = sound_count(&mut game, chosen);

    game.choose_bonus(0);
    assert_eq!(
        game.screen(),
        GameScreen::Bonus,
        "the screen holds a moment"
    );
    assert_eq!(sound_count(&mut game, chosen), before + 1);

    game.wait_for_screen(GameScreen::Playing, 2.0);
    game.app.update();
    assert_eq!(
        sound_count(&mut game, chosen),
        before + 1,
        "nothing more as it lets go"
    );
}

/// Walking the offers is heard, like walking a menu.
#[test]
fn walking_the_offers_is_heard() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.defeat_enemies();
    game.take_bonus();
    let before = sound_count(&mut game, "audio/sfx/ui-move.wav");
    game.tap(KeyCode::ArrowDown);
    assert_eq!(sound_count(&mut game, "audio/sfx/ui-move.wav"), before + 1);
}

/// A step is heard as a foot comes down in the run's clip, not on a clock
/// of its own: every one falls on a footfall frame, one per half-stride.
#[test]
fn running_steps_are_heard_on_the_clips_footfalls() {
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1 should exist") = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 48, height_h: 13.5 }
player_spawn: { x_h: 2.5, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
enemy_spawns: []
bonus: { x_h: 44, y_h: 1 }
",
    )
    .expect("the room should parse");
    game.start_run();
    let step = "audio/sfx/footstep.wav";
    let jog = &game.data().player_animations.clips.jog;
    let (footfalls, frames) = (jog.footfalls.clone(), jog.frames);
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.run_seconds(0.3);

    let mut heard = sound_count(&mut game, step);
    let mut steps = 0;
    for _ in 0..90 {
        game.app.update();
        let now = sound_count(&mut game, step);
        if now > heard {
            let world = game.app.world_mut();
            let shown = world
                .query_filtered::<&AnimatedSprite, With<PlayerBody>>()
                .single(world)
                .expect("one player should spawn");
            assert_eq!(shown.sheet, "player_jog");
            // The clip may move on a frame within the update the step is
            // heard in.
            assert!(
                footfalls
                    .iter()
                    .any(|&fall| shown.frame == fall || shown.frame == (fall + 1) % frames),
                "a step heard on frame {} of the jog",
                shown.frame
            );
            steps += now - heard;
            heard = now;
        }
    }
    // 1.5 s of a 0.8 s clip with four footfalls.
    assert!((7..=8).contains(&steps), "{steps} steps in 1.5 s");
}

/// How fast each copy of `path` still in the headless world plays.
fn speeds(game: &mut HeadlessGame, path: &str) -> BTreeMap<Entity, f32> {
    let world = game.app.world_mut();
    world
        .query::<(Entity, &AudioPlayer, &PlaybackSettings)>()
        .iter(world)
        .filter(|(_, player, _)| {
            player
                .0
                .path()
                .is_some_and(|asset| asset.path() == Path::new(path))
        })
        .map(|(entity, _, settings)| (entity, settings.speed))
        .collect()
}

fn queue(game: &mut HeadlessGame, cue: SoundCue) {
    game.app.world_mut().resource_mut::<SoundQueue>().push(cue);
    game.app.update();
}

/// The same sound fired again on top of itself is heard once; a moment
/// later it is heard again.
#[test]
fn a_sound_on_top_of_itself_is_heard_once() {
    let gained = "audio/sfx/dust-gain.wav";
    let mut game = HeadlessGame::new();
    game.start_run();
    let before = sound_count(&mut game, gained);
    queue(&mut game, SoundCue::DustGained);
    queue(&mut game, SoundCue::DustGained);
    assert_eq!(sound_count(&mut game, gained), before + 1, "stacked");
    game.run_seconds(game.data().gameplay.audio.variety.stacked_s * 2.0);
    queue(&mut game, SoundCue::DustGained);
    assert_eq!(sound_count(&mut game, gained), before + 2, "apart");
}

/// A sound heard over and over strays a little in pitch each time, never
/// further than its variation allows.
#[test]
fn a_repeated_sound_strays_in_pitch() {
    let landing = "audio/sfx/jump-land.mp3";
    let mut game = HeadlessGame::new();
    game.start_run();
    let stray = game.data().gameplay.audio.variety.cues.landing.pitch;
    let before = speeds(&mut game, landing);
    for _ in 0..6 {
        queue(&mut game, SoundCue::Landing);
        game.run_seconds(0.1);
    }
    let heard = speeds(&mut game, landing)
        .into_iter()
        .filter_map(|(entity, speed)| (!before.contains_key(&entity)).then_some(speed))
        .collect::<Vec<_>>();
    assert_eq!(heard.len(), 6);
    assert!(
        heard.iter().all(|speed| (speed - 1.0).abs() <= stray),
        "{heard:?}"
    );
    let first = heard.first().copied().unwrap_or(1.0);
    assert!(
        heard
            .iter()
            .any(|speed| (speed - first).abs() > f32::EPSILON),
        "{heard:?}"
    );
}

/// Dust gained one gain after another climbs in pitch, and starts low again
/// after a quiet moment.
#[test]
fn dust_gained_in_a_streak_climbs() {
    let gained = "audio/sfx/dust-gain.wav";
    let mut game = HeadlessGame::new();
    game.start_run();
    let streak = &game.data().gameplay.audio.variety.dust_streak;
    let (every_s, reset_s) = (streak.reset_s / 4.0, streak.reset_s * 2.0);
    let mut before = speeds(&mut game, gained);
    let mut heard = Vec::new();
    for index in 0..6 {
        if index == 5 {
            game.run_seconds(reset_s);
        }
        queue(&mut game, SoundCue::DustGained);
        let after = speeds(&mut game, gained);
        // A newly played sound may reuse an entity index from an old room.
        heard.extend(
            after
                .iter()
                .filter_map(|(entity, speed)| (!before.contains_key(entity)).then_some(*speed)),
        );
        before = after;
        game.run_seconds(every_s);
    }
    assert_eq!(heard.len(), 6);
    let (first, fifth, again) = (heard.first(), heard.get(4), heard.last());
    assert!(fifth > first, "{heard:?}");
    assert!(again < fifth, "{heard:?}");
}
