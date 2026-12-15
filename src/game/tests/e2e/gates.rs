use super::*;
use crate::game::passage::{Gate, GateMarker, LeftBehind, Section};

/// A room with its gates: in on the left, `entrance_h` high, and out on the
/// right, `exit_h` high.
fn gated(room_id: u16, height_h: f32, exit_h: f32, entrance_h: f32) -> RoomConfig {
    yaml_serde::from_str(&format!(
        "
room_id: {room_id}
playable: true
size: {{ width_h: 24, height_h: {height_h} }}
entrance: {{ y_h: {entrance_h} }}
exit: {{ y_h: {exit_h} }}
platforms:
  - {{ material: sci_fi_green_edge, rect_h: {{ x: 1, y: 0, width: 22, height: 1 }} }}
  - {{ material: sci_fi_dark_rivets, rect_h: {{ x: 0, y: 0, width: 1, height: {height_h} }} }}
  - {{ material: sci_fi_dark_rivets, rect_h: {{ x: 23, y: 0, width: 1, height: {height_h} }} }}
  - {{ material: sci_fi_green_edge, rect_h: {{ x: 1, y: {}, width: 4, height: 0.5 }} }}
enemy_spawns:
  - {{ slot: 1, position_h: {{ x: 16, y: 1 }}, facing: left }}
bonus: {{ x_h: 12, y_h: 1 }}
",
        entrance_h - 0.5
    ))
    .expect("an inline room with gates")
}

/// Plays room 1, its gate at the floor, up to its bonus being taken; room 2
/// comes next, walked into four H higher up.
fn at_the_open_gate() -> HeadlessGame {
    let mut game = HeadlessGame::new();
    {
        let mut data = game.app.world_mut().resource_mut::<GameData>();
        data.rooms.insert(1, gated(1, 13.5, 1.0, 1.0));
        data.rooms.insert(2, gated(2, 16.0, 1.0, 5.0));
    }
    game.start_run();
    game.app
        .world_mut()
        .resource_mut::<RunSession>()
        .room_order
        .get_mut(2)
        .expect("a second room")
        .room_id = 2;
    assert!(!game.exit_open(), "the gate is locked during the fight");
    game.defeat_enemies();
    game.wait_for_the_clear(3.0);
    game.take_bonus();
    game.choose_bonus(0);
    game.wait_for_screen(GameScreen::Playing, 3.0);
    game.run_seconds(2.5);
    game
}

impl HeadlessGame {
    fn exit_open(&mut self) -> bool {
        let world = self.app.world_mut();
        world
            .query::<&Gate>()
            .iter(world)
            .any(|gate| gate.exit && gate.way >= 1.0)
    }

    fn hero_h(&mut self) -> Vec2 {
        let world = self.app.world_mut();
        world
            .query_filtered::<&Transform, With<PlayerBody>>()
            .single(world)
            .expect("one hero")
            .translation
            .truncate()
            / H_WORLD_UNITS
    }

    fn view_h(&mut self) -> Vec2 {
        let world = self.app.world_mut();
        world
            .query_filtered::<&Transform, With<RoomCamera>>()
            .single(world)
            .expect("one camera")
            .translation
            .truncate()
            / H_WORLD_UNITS
    }

    /// Where every layer of the skyline stands on screen, wrapped round its
    /// tile.
    fn skyline_on_screen(&mut self) -> Vec<f32> {
        let camera = self.view_h().x * H_WORLD_UNITS;
        let world = self.app.world_mut();
        let mut layers = world
            .query::<(&Transform, &BackgroundParallax)>()
            .iter(world)
            .filter(|(_, layer)| layer.factor < 1.0)
            .map(|(at, layer)| (at.translation.x - camera).rem_euclid(layer.tile.x))
            .collect::<Vec<_>>();
        layers.sort_by(f32::total_cmp);
        layers.dedup_by(|a, b| (*a - *b).abs() < 1.0);
        layers
    }
}

/// The bonus taken, the gate opens and the hero walks out over the gangway
/// into the next room, at the controls all the way: nobody turns to smoke,
/// nothing on screen jumps, and the gate shuts behind them.
#[test]
fn a_room_is_left_through_its_gate_and_over_the_gangway_into_the_next() {
    let mut game = at_the_open_gate();
    assert!(game.exit_open(), "the bonus taken, the way out opens");
    assert_eq!(game.screen(), GameScreen::Playing, "and waits for the hero");
    assert_eq!(game.session().room_id, 1);
    let markers = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world.query::<&GateMarker>().iter(world).count()
    };
    assert_eq!(markers(&mut game), 1, "pointed to while it is out of view");

    game.key(KeyCode::KeyD, ButtonState::Pressed);
    let mut before = (Vec2::ZERO, Vec::new());
    let mut furthest_h = 0.0_f32;
    let mut before_risen = false;
    for _ in 0..600 {
        if game.screen() != GameScreen::Playing {
            break;
        }
        before = (game.hero_h() - game.view_h(), game.skyline_on_screen());
        furthest_h = furthest_h.max(game.view_h().x);
        before_risen = {
            let world = game.app.world_mut();
            world
                .query_filtered::<&Visibility, With<Section>>()
                .iter(world)
                .any(|shown| *shown != Visibility::Hidden)
        };
        game.app.update();
    }
    assert_eq!(game.screen(), GameScreen::Passage, "out through the gate");
    game.app.update();
    assert_eq!(markers(&mut game), 0, "and no longer once reached");
    assert_eq!(game.session().room_id, 2, "the next room stands already");
    let on_screen = game.hero_h() - game.view_h();
    assert!(
        on_screen.distance(before.0) < 0.8,
        "the hero keeps their place on screen: from {} to {on_screen}",
        before.0
    );
    let skyline = game.skyline_on_screen();
    assert_eq!(skyline.len(), before.1.len());
    for (now, then) in skyline.iter().zip(&before.1) {
        assert!(
            (now - then).abs() < 12.0,
            "every layer of the skyline goes on from where it was: {then} to {now}"
        );
    }

    // The room is 24 H wide, the gangway 12 H long and the view 20 H wide.
    assert!(
        furthest_h > 14.5,
        "the way out open, the camera follows the hero past the room's wall before they step out: {furthest_h}"
    );
    assert!(
        furthest_h <= 26.01,
        "and shows no more than the gangway: {furthest_h}"
    );
    assert!(
        before_risen,
        "the gangway rises ahead of the hero before they step out"
    );
    let mut seen = game.view_h();
    let mut led_s = None;
    let mut crossed_s = 0.0;
    let mut faster = 0.0_f32;
    for _ in 0..600 {
        if game.screen() != GameScreen::Passage {
            break;
        }
        assert!(
            (game.hero_h().y - 5.5).abs() < 0.05,
            "the gangway is level with the next room's entrance, at {}",
            game.hero_h()
        );
        game.app.update();
        faster = faster.max(game.view_h().distance(seen));
        crossed_s += FRAME_S;
        if led_s.is_none() && game.view_h().x > game.hero_h().x + 2.0 {
            led_s = Some(crossed_s);
        }
        seen = game.view_h();
    }
    assert!(
        faster < 1.0,
        "the camera never jumps: {faster} H in a frame"
    );
    assert!(
        led_s.is_some_and(|led_s| led_s < 0.6),
        "it turns to what lies ahead right away: {led_s:?}"
    );
    assert_eq!(game.screen(), GameScreen::RoomIntro);
    let entered = game.hero_h().x;
    assert!(entered > 1.5, "the hero is in, at {entered}");
    game.run_seconds(0.2);
    assert!(
        game.hero_h().x > entered,
        "and goes on walking while the enemies come in"
    );
    // Nothing takes the hero back, neither as the room opens nor after.
    let mut at = game.hero_h().x;
    for _ in 0..90 {
        game.app.update();
        let now = game.hero_h().x;
        assert!(
            now > at - 0.01 && now < at + 0.5,
            "the hero walks on from where they are: {at} to {now}"
        );
        at = now;
    }
    game.key(KeyCode::KeyD, ButtonState::Released);
    game.wait_for_screen(GameScreen::Playing, 3.0);
    let world = game.app.world_mut();
    assert_eq!(
        world.query::<&LeftBehind>().iter(world).count(),
        0,
        "nothing of the room left is still there"
    );
    assert_eq!(world.query::<&PlayerBody>().iter(world).count(), 1);
    assert!(
        world.query::<&Gate>().iter(world).all(|gate| !gate.open),
        "both gates are shut for the fight"
    );
    assert!(!game.session().room_cleared, "which is still to be won");
    assert!(game.session().health > 0.0);

    // Shut in: back against the gate they came through.
    game.key(KeyCode::KeyA, ButtonState::Pressed);
    game.run_seconds(2.0);
    assert!(game.hero_h().x > 0.9, "the gate holds: {}", game.hero_h());
}

/// The hero may turn back on the gangway, but not into the room they left,
/// and can still go on from there.
#[test]
fn there_is_no_going_back_over_the_gangway() {
    let mut game = at_the_open_gate();
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.wait_for_screen(GameScreen::Passage, 10.0);
    game.run_seconds(0.4);
    game.key(KeyCode::KeyD, ButtonState::Released);
    game.key(KeyCode::KeyA, ButtonState::Pressed);
    game.run_seconds(2.0);
    let length_h = game.data().gameplay.room_flow.gangway.length_h;
    let stopped = game.hero_h().x;
    assert!(
        (-length_h - 0.1..-length_h + 1.0).contains(&stopped),
        "the gate behind is shut: {stopped}"
    );
    assert_eq!(game.screen(), GameScreen::Passage);
    game.key(KeyCode::KeyA, ButtonState::Released);
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.wait_for_screen(GameScreen::RoomIntro, 8.0);
}
