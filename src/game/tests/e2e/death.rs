use super::*;
use crate::{
    data::{DeviceConfig, DeviceKind, Placement, SpawnPosition, TerminalConfig},
    game::{crossing::Iris, death::OnTheHero, devices::Device, run_end::RunEndOverlay},
};

#[test]
fn a_lethal_hit_plays_the_dissolve_then_the_hub_opens_without_a_word() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.give_up_every_bonus();
    // The Hub the death leads to, with somewhere to stand an echo and a
    // terminal to tell how the run ended.
    if let Some(hub) = game
        .app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&RoomConfig::HUB_ID)
    {
        // Far enough from the wall for the close view to stand over the hero,
        // and near enough for the usual one not to.
        if let Some(spawn) = &mut hub.player_spawn {
            spawn.x_h = 6.0;
        }
        hub.echo_spots = vec![
            SpawnPosition { x_h: 6.0, y_h: 2.0 },
            SpawnPosition { x_h: 9.0, y_h: 2.0 },
        ];
        hub.devices.push(DeviceConfig {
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

    game.hit_player(1000.0);
    assert_eq!(
        game.screen(),
        GameScreen::Playing,
        "the death animation plays before the run ends"
    );
    let scene = &game.data().gameplay.moments.death;
    let scene_freeze_s = scene.freeze_s;
    // The fatal blow holds the game still first.
    let (faded_s, zoom_s, zoom, iris_from_s, death_s, open_s) = (
        scene.freeze_s + scene.enemies_fade_from_s + scene.enemies_fade_s,
        scene.zoom_s,
        scene.zoom,
        scene.iris_from_s,
        scene.ends_at_s(),
        scene.open_s,
    );
    game.run_seconds(faded_s.max(zoom_s.max(iris_from_s) + scene_freeze_s) + 0.1);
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
    assert!(
        world
            .query_filtered::<&motes::Mote, ()>()
            .iter(world)
            .count()
            > 0,
        "embers rise off the body"
    );
    assert_eq!(
        world
            .query_filtered::<(), (With<Iris>, With<OnTheHero>)>()
            .iter(world)
            .count(),
        1,
        "the dark closes in on the hero"
    );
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
    {
        let world = game.app.world_mut();
        let iris = world
            .query::<&Iris>()
            .single(world)
            .map(|i| (i.center, i.radius))
            .ok();
        let body = world
            .query_filtered::<&Transform, With<PlayerBody>>()
            .single(world)
            .map(|t| t.translation)
            .ok();
        eprintln!("DEBUG iris {iris:?} body {body:?} H {H_WORLD_UNITS}");
    }
    let close = game.app.world().resource::<CameraFocus>().zoom;
    assert!(
        (close - zoom).abs() < 1e-3,
        "the camera closed on the dissolving hero: {close}"
    );

    // No summary of the run: the Hub opens straight from the dark.
    game.wait_for_screen(GameScreen::RoomIntro, death_s - iris_from_s + 0.5);
    assert_eq!(game.session().room_id, RoomConfig::HUB_ID);
    assert!(game.enemies().is_empty(), "the room given up is cleared");
    assert!(game.session().owned_bonuses.is_empty());
    assert_eq!(game.session().health, game.session().max_health);
    assert_eq!(
        game.save().slot().deaths,
        1,
        "the saved game keeps the death"
    );
    game.app.update();
    {
        let world = game.app.world_mut();
        let words: Vec<_> = world
            .query::<&Text>()
            .iter(world)
            .map(|text| text.0.clone())
            .collect();
        assert!(
            !words
                .iter()
                .any(|text| text.starts_with("Fell in") || text == "Rooms cleared"),
            "no numbers of the run: {words:?}"
        );
        assert_eq!(world.query::<&RunEndOverlay>().iter(world).count(), 0);
        assert_eq!(world.query::<&Wash>().iter(world).count(), 0);
        let hero = world
            .query_filtered::<&Transform, With<PlayerBody>>()
            .single(world)
            .expect("the hero stands in the Hub")
            .translation
            .truncate();
        let iris = world
            .query_filtered::<&Iris, With<OnTheHero>>()
            .single(world)
            .expect("the Hub opens out of the dark");
        assert!(
            (iris.center.x - hero.x).abs() < 1.0 && iris.radius < H_WORLD_UNITS,
            "from the Hub's starting spot"
        );
    }
    game.app.update();
    let world = game.app.world_mut();
    let camera = world
        .query_filtered::<&Transform, With<RoomCamera>>()
        .single(world)
        .expect("one camera")
        .translation;
    let hero = world
        .query_filtered::<&Transform, With<PlayerBody>>()
        .single(world)
        .expect("the hero stands in the Hub")
        .translation
        .truncate();
    assert!(
        (camera.x - hero.x).abs() < 3.0 * H_WORLD_UNITS,
        "the camera stands over the hero: {} against {}",
        camera.x,
        hero.x
    );
    let focus = game.app.world().resource::<CameraFocus>();
    assert!(
        focus.zoom > 1.5,
        "the camera holds close on the hero: {}",
        focus.zoom
    );

    game.run_seconds(open_s + 0.1);
    let world = game.app.world_mut();
    assert_eq!(
        world.query::<&Iris>().iter(world).count(),
        0,
        "the Hub is open"
    );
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
    assert_eq!(game.layers(AudioClass::IntroMusic), 1);
}
