use super::*;
use crate::{
    data::{DeviceConfig, DeviceKind, Placement, SpawnPosition, TerminalConfig},
    game::devices::Device,
};

#[test]
fn a_lethal_hit_plays_the_death_then_ends_the_run_and_a_new_run_starts_fresh() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.give_up_every_bonus();

    game.hit_player(1000.0);
    assert_eq!(
        game.screen(),
        GameScreen::Playing,
        "the death animation plays before the run ends"
    );
    // The enemies give up the fight and fade out walking off, while the
    // camera closes on the body.
    let scene = &game.data().gameplay.moments.death;
    let (faded_s, zoom_s, zoom, death_s) = (
        scene.enemies_fade_from_s + scene.enemies_fade_s,
        scene.zoom_s,
        scene.zoom,
        scene.ends_at_s(),
    );
    game.run_seconds(faded_s.max(zoom_s) + 0.05);
    assert_eq!(game.screen(), GameScreen::Playing, "the scene is still on");
    let world = game.app.world_mut();
    let standing: Vec<(bool, f32)> = world
        .query::<(&EnemyBody, &Sprite)>()
        .iter(world)
        .filter(|(enemy, _)| enemy.health > 0.0)
        .map(|(enemy, sprite)| (enemy.engaged, sprite.color.alpha()))
        .collect();
    assert!(!standing.is_empty(), "room 1 has enemies to walk off");
    assert!(
        standing
            .iter()
            .all(|(engaged, alpha)| !engaged && *alpha == 0.0),
        "every enemy gave up and faded out: {standing:?}"
    );
    // The run's music has already sunk away under the opening music.
    assert_eq!(
        game.layers(AudioClass::Music),
        0,
        "the run's music sank away"
    );
    assert_eq!(
        game.layers(AudioClass::IntroMusic),
        1,
        "the opening music rose"
    );
    let close = game.app.world().resource::<CameraFocus>().zoom;
    assert!(
        (close - zoom).abs() < 1e-3,
        "the camera closed on the body: {close}"
    );
    game.wait_for_screen(GameScreen::Dead, death_s + 0.5);
    {
        let world = game.app.world_mut();
        assert_eq!(
            world.query::<&MenuButton>().iter(world).count(),
            0,
            "only the bottom prompt continues"
        );
        let words: Vec<_> = world
            .query::<&Text>()
            .iter(world)
            .map(|text| text.0.as_str())
            .collect();
        assert!(
            !words
                .iter()
                .any(|text| matches!(*text, "RUN ENDED" | "THIS RUN" | "CONTINUE"))
        );
    }

    let world = game.app.world_mut();
    let projection = world
        .query_filtered::<&Projection, With<RoomCamera>>()
        .single(world)
        .expect("one camera");
    assert!(
        matches!(projection, Projection::Orthographic(view) if (view.scale - 1.0).abs() < f32::EPSILON),
        "the screen the run ends on is seen at the usual view"
    );
    assert_eq!(
        world.query::<&Wash>().iter(world).count(),
        1,
        "the black lifts off it"
    );

    // A run ends over the skyline, with the opening music under it. What the
    // run itself was playing is gone.
    let world = game.app.world_mut();
    let skyline = *world
        .query_filtered::<&Visibility, With<Skyline>>()
        .single(world)
        .expect("the skyline is laid at startup");
    assert_eq!(skyline, Visibility::Visible);
    assert_eq!(game.layers(AudioClass::IntroMusic), 1);
    assert_eq!(game.layers(AudioClass::Music), 0);
    assert_eq!(game.layers(AudioClass::Ambience), 0);

    // The Hub as this test needs it, whatever its authored layout: two spots
    // an echo may stand on, and a terminal that speaks of the last run.
    if let Some(hub) = game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&RoomConfig::HUB_ID)
    {
        hub.echo_spots = vec![
            SpawnPosition { x_h: 6.0, y_h: 2.0 },
            SpawnPosition { x_h: 9.0, y_h: 2.0 },
        ];
        hub.devices.push(DeviceConfig {
            label: None,
            position_h: SpawnPosition {
                x_h: 12.0,
                y_h: 2.0,
            },
            kind: DeviceKind::Terminal(TerminalConfig {
                text: String::from("{last_run}"),
            }),
            placement: Placement::default(),
        });
    }

    // Death leads back to the Hub, where the next run begins whole,
    // under the music already playing. The first press runs the run's
    // experience out; the one after it goes on.
    game.tap(KeyCode::Enter);
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::RoomIntro);
    assert_eq!(game.session().room_id, RoomConfig::HUB_ID);
    assert!(game.enemies().is_empty(), "the room given up is cleared");
    assert!(game.session().owned_bonuses.is_empty());
    assert_eq!(game.session().health, game.session().max_health);
    assert_eq!(game.layers(AudioClass::IntroMusic), 1);

    // The Hub remembers the run: one echo of the hero stands for it, on one
    // of its spots, and a terminal says where it fell. No terminal is left
    // with a placeholder.
    game.app.update();
    let world = game.app.world_mut();
    assert_eq!(world.query::<&hub::Echo>().iter(world).count(), 1);
    let said = world
        .query::<&Device>()
        .iter(world)
        .filter_map(|device| match &device.config.kind {
            DeviceKind::Terminal(terminal) => Some(terminal.text.clone()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(!said.is_empty() && said.iter().all(|text| !text.contains('{')));
    let fell_in = format!("ROOM {:02}", 1);
    assert!(
        said.iter().any(|text| text.contains(&fell_in)),
        "a terminal says where the run fell: {said:?}"
    );
}
