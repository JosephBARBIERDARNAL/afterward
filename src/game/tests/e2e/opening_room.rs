use super::*;

/// The bare-faced hero must deliberately take the mask before fighting,
/// dashing, or leaving the Hub.
#[test]
fn the_hub_is_left_once_the_hero_has_put_their_mask_back_on() {
    let hub = yaml_serde::from_str::<RoomConfig>(
        "
room_id: 0
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_riveted_wall, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns: []
bonus: { x_h: 8, y_h: 1 }
",
    )
    .expect("the Hub should parse");
    let mut game = HeadlessGame::new();
    *game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&RoomConfig::HUB_ID)
        .expect("the Hub should exist") = hub;
    game.begin_run();
    assert_eq!(game.session().room_id, RoomConfig::HUB_ID);
    // Long enough to have landed from the fall in and stood up.
    game.run_seconds(0.7);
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

    // Interact is out of reach, and neither combat input works bare-faced:
    // Attack only throws a blow that comes to nothing.
    game.tap(KeyCode::KeyE);
    game.tap(KeyCode::KeyJ);
    game.tap(KeyCode::KeyL);
    let world = game.app.world_mut();
    let (body, sprite) = world
        .query::<(&PlayerBody, &AnimatedSprite)>()
        .single(world)
        .expect("the hero stands in the Hub");
    assert!(body.strike.is_none() && body.dash_s.is_none());
    assert_eq!(body.action, Some(PlayerAction::Fizzle));
    assert_eq!(sprite.sheet, "player_fizzle");
    assert!(!game.session().way_open, "the way on waits for the mask");
    game.run_seconds(0.6);
    let world = game.app.world_mut();
    let body = world
        .query::<&PlayerBody>()
        .single(world)
        .expect("the hero stands in the Hub");
    assert!(body.action.is_none(), "the empty blow passes");

    // Walk into reach and come to a stop without picking the mask up.
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    let mut waited_s = 0.0;
    while game.app.world().resource::<InReach>().0.is_none() {
        assert!(waited_s < 2.0, "the hero should reach the mask");
        game.app.update();
        waited_s += FRAME_S;
    }
    game.key(KeyCode::KeyD, ButtonState::Released);
    game.run_seconds(0.3);
    let world = game.app.world_mut();
    assert_eq!(world.query::<&mask::LyingMask>().iter(world).count(), 1);
    assert!(!world.resource::<RunSession>().way_open);
    let prompt = world
        .query_filtered::<&Text, With<InteractVerb>>()
        .single(world)
        .expect("the interaction prompt should exist");
    assert_eq!(prompt.0, "Put on");
    let (button, pickable) = world
        .query_filtered::<(Entity, &Pickable), With<interact::InteractButton>>()
        .single(world)
        .expect("the prompt should have an interaction button");
    assert!(pickable.is_hoverable);

    game.click_mouse_on(button, Vec2::new(640.0, 675.0));
    let world = game.app.world_mut();
    let (body, sprite) = world
        .query::<(&PlayerBody, &AnimatedSprite)>()
        .single(world)
        .expect("the hero stands in the Hub");
    assert_eq!(body.action, Some(PlayerAction::Don));
    assert_eq!(sprite.sheet, "player_don");
    assert_eq!(world.query::<&mask::LyingMask>().iter(world).count(), 0);

    game.tap(KeyCode::KeyJ);
    game.tap(KeyCode::KeyL);
    let world = game.app.world_mut();
    let body = world
        .query::<&PlayerBody>()
        .single(world)
        .expect("the hero is putting on the mask");
    assert_eq!(body.action, Some(PlayerAction::Don));
    assert!(body.strike.is_none() && body.dash_s.is_none());

    let mut waited_s = 0.0;
    while !game.session().way_open {
        assert!(waited_s < 4.0, "the mask should go on");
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
    assert_eq!(
        world
            .query::<&ManagedAudio>()
            .iter(world)
            .filter(|audio| audio.class == AudioClass::Music)
            .count(),
        1,
        "the run's music strikes up as the mask goes on, still in the Hub"
    );
    game.run_seconds(0.05);
    let idle = sheet_image(&mut game, "player_idle");
    assert_eq!(hero_image(&mut game), idle, "drawn masked again");

    // There is no door to find: the room carries the player on by itself.
    game.drift_on();
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(
        Some(game.session().room_id),
        game.session()
            .room_order
            .get(1)
            .map(|planned| planned.room_id),
        "the first room the run drew"
    );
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
    game.run_seconds(0.35);
    game.tap(KeyCode::KeyJ);
    let world = game.app.world_mut();
    assert!(
        world
            .query::<&PlayerBody>()
            .single(world)
            .expect("the hero has entered room 1")
            .strike
            .is_some()
    );
    game.tap(KeyCode::KeyL);
    let world = game.app.world_mut();
    assert!(
        world
            .query::<&PlayerBody>()
            .single(world)
            .expect("the hero has entered room 1")
            .dash_s
            .is_some()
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
    assert_eq!(
        Some(game.session().room_id),
        game.session()
            .room_order
            .get(1)
            .map(|planned| planned.room_id),
        "the first room the run drew"
    );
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
