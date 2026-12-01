use super::*;

/// The Hub, laid out here: a floor, the hero's spawn, and the spot their
/// mask lies on a few steps to the right.
fn bare_hub() -> RoomConfig {
    yaml_serde::from_str::<RoomConfig>(
        "
room_id: 0
chapter_id: 1
size: { width_h: 24, height_h: 13.5 }
background_profiles: [sci_fi_industrial]
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_riveted_wall, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns: []
bonus: { x_h: 8, y_h: 1 }
",
    )
    .expect("the Hub should parse")
}

/// A run opens in the Hub with the hero's face bare and the mask lying on
/// the floor, no bonus on offer and no fist thrown. Walking into the mask
/// puts it on, with its own clip; then the face is back and the way on
/// opens, into room 1.
#[test]
fn the_hub_is_left_once_the_hero_has_put_their_mask_back_on() {
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&RoomConfig::HUB_ID)
        .expect("the Hub should exist") = bare_hub();
    game.begin_run();
    assert_eq!(game.session().room_id, RoomConfig::HUB_ID);
    game.run_seconds(0.3);
    let world = game.app.world_mut();
    assert_eq!(
        world
            .query_filtered::<(), With<BareFace>>()
            .iter(world)
            .count(),
        1,
        "the hero comes in bare-faced"
    );
    assert_eq!(
        world.query::<&mask::LyingMask>().iter(world).count(),
        1,
        "their mask lies waiting"
    );
    assert_eq!(
        world
            .query_filtered::<(), With<BonusPickup>>()
            .iter(world)
            .count(),
        0,
        "the Hub offers no bonus"
    );
    let bare_idle = sheet_image(&mut game, "player_bare_idle");
    assert_eq!(
        hero_image(&mut game),
        bare_idle,
        "drawn from the bare sheets"
    );

    // Bare-faced, the hero does not fight.
    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.1);
    let world = game.app.world_mut();
    let body = world
        .query::<&PlayerBody>()
        .single(world)
        .expect("the hero stands in the Hub");
    assert!(body.strike.is_none() && body.action.is_none());
    assert!(!game.session().way_open, "the way on waits for the mask");

    // Walking into the mask takes it up.
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    let mut donned = false;
    for _ in 0..240 {
        game.app.update();
        let world = game.app.world_mut();
        let (body, sprite) = world
            .query::<(&PlayerBody, &AnimatedSprite)>()
            .single(world)
            .expect("the hero stands in the Hub");
        // The clip shows from the frame after the mask is taken up.
        donned = body.action == Some(PlayerAction::Don) && sprite.sheet == "player_don";
        if donned {
            break;
        }
    }
    game.key(KeyCode::KeyD, ButtonState::Released);
    assert!(donned, "the mask is put on with its own clip");
    let world = game.app.world_mut();
    assert_eq!(world.query::<&mask::LyingMask>().iter(world).count(), 0);

    let mut waited_s = 0.0;
    while !game.session().way_open {
        assert!(waited_s < 2.0, "the mask should go on");
        game.app.update();
        waited_s += FRAME_S;
    }
    let world = game.app.world_mut();
    assert_eq!(
        world
            .query_filtered::<(), With<BareFace>>()
            .iter(world)
            .count(),
        0,
        "the face is back"
    );
    game.run_seconds(0.05);
    let idle = sheet_image(&mut game, "player_idle");
    assert_eq!(hero_image(&mut game), idle, "drawn masked again");

    // There is no door to find: the room carries the player on by itself.
    game.drift_on();
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().room_id, 1);
    assert!(game.session().owned_bonuses.is_empty());
    let world = game.app.world_mut();
    assert_eq!(
        world
            .query_filtered::<(), With<BareFace>>()
            .iter(world)
            .count(),
        0,
        "the hero keeps their face in the rooms of the run"
    );
}

/// The image the hero is drawn from.
fn hero_image(game: &mut HeadlessGame) -> Handle<Image> {
    let world = game.app.world_mut();
    world
        .query_filtered::<&Sprite, With<PlayerBody>>()
        .single(world)
        .expect("the hero stands in the room")
        .image
        .clone()
}

/// The image of the sheet loaded under `key`.
fn sheet_image(game: &mut HeadlessGame, key: &str) -> Handle<Image> {
    game.app
        .world()
        .resource::<SpriteSheets>()
        .0
        .get(key)
        .expect("the sheet is loaded")
        .image
        .clone()
}

/// The opening music carries the menu and the opening room, and hands over to
/// a chapter track as the run crosses into room 1, where the city it opened
/// under keeps playing.
#[test]
fn the_opening_music_gives_way_to_a_chapter_track_on_the_way_into_room_one() {
    let mut game = HeadlessGame::new();
    assert_eq!(
        game.layers(AudioClass::IntroMusic),
        1,
        "the game opens on its own music"
    );
    assert_eq!(game.layers(AudioClass::Ambience), 0);
    assert_eq!(game.layers(AudioClass::Music), 0);

    game.begin_run();
    assert_eq!(game.session().room_id, 0);
    assert_eq!(
        game.layers(AudioClass::IntroMusic),
        1,
        "and keeps playing through the opening room"
    );
    assert_eq!(
        game.layers(AudioClass::Music),
        0,
        "where no chapter track stands over it"
    );
    assert_eq!(
        game.layers(AudioClass::Ambience),
        1,
        "with the city rising under it"
    );

    game.put_on_the_mask();
    game.drift_on();
    game.wait_for_screen(GameScreen::Playing, 15.0);
    assert_eq!(game.session().room_id, 1);
    assert_eq!(
        game.layers(AudioClass::Music),
        1,
        "room 1 opens on a chapter track"
    );
    assert_eq!(
        game.layers(AudioClass::Ambience),
        1,
        "the city plays on under it"
    );

    // The opening music takes `intro_music_fade_out_s` to bow out, and is gone
    // once it has.
    let fade_out_s = game.data().gameplay.audio.intro_music_fade_out_s;
    game.run_seconds(fade_out_s + 0.5);
    assert_eq!(
        game.layers(AudioClass::IntroMusic),
        0,
        "and the opening music has faded away"
    );
}
