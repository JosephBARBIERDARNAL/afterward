use super::*;

/// A hall of its own with a Sparring Post within a hit's reach of the spawn
/// and a Hanged Hull far behind it, hung 3 H below where its chain is fixed.
const HALL: &str = "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 4, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
devices:
  - { kind: sparring_post, position_h: { x: 4.9, y: 1 } }
  - { kind: hanged_hull, position_h: { x: 16, y: 1.6 }, chain_h: 3 }
enemy_spawns: []
bonus: { x_h: 20, y_h: 1 }
";

/// The game in `HALL`, with the hall's spawn moved to `spawn_x_h`.
fn in_the_hall(spawn_x_h: f32) -> HeadlessGame {
    let mut game = HeadlessGame::new();
    let mut data = game.app.world_mut().resource_mut::<GameData>();
    let mut room: RoomConfig = yaml_serde::from_str(HALL).expect("the hall should parse");
    if let Some(spawn) = room.player_spawn.as_mut() {
        spawn.x_h = spawn_x_h;
    }
    *data.rooms.get_mut(&1).expect("room 1 should exist") = room;
    game.start_run();
    game.give_up_every_bonus();
    game
}

/// Each target's type, place, health and clip.
fn targets(game: &mut HeadlessGame) -> Vec<(String, Vec2, f32, f32, String)> {
    let world = game.app.world_mut();
    let mut found = world
        .query::<(&EnemyBody, &Transform, &AnimatedSprite)>()
        .iter(world)
        .filter(|(enemy, ..)| enemy.training())
        .map(|(enemy, transform, animation)| {
            (
                enemy.type_id.to_string(),
                transform.translation.truncate() / H_WORLD_UNITS,
                enemy.health,
                enemy.max_health,
                animation.sheet.clone(),
            )
        })
        .collect::<Vec<_>>();
    found.sort_by(|a, b| a.1.x.total_cmp(&b.1.x));
    found
}

fn damage_numbers(game: &mut HeadlessGame) -> usize {
    let world = game.app.world_mut();
    world
        .query::<&crate::game::combat::DamageNumber>()
        .iter(world)
        .count()
}

#[test]
fn the_sparring_post_takes_every_blow_rocks_and_stands_whole() {
    let mut game = in_the_hall(4.0);
    game.run_seconds(0.5);
    let found = targets(&mut game);
    assert_eq!(found.len(), 2, "the hall raises its two targets");
    let post = found.first().expect("the post stands first");
    let at = post.1;
    assert_eq!(post.4, "sparring_post_idle", "it idles until struck");
    assert!(
        game.session().room_cleared,
        "and keeps no room from clearing"
    );

    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.12);
    let post = targets(&mut game).remove(0);
    assert!(damage_numbers(&mut game) > 0, "the blow lands as on a foe");
    assert!(
        post.4.starts_with("sparring_post_hurt"),
        "it rocks: {}",
        post.4
    );
    assert_eq!(post.2, post.3, "its health is whole again at once");
    assert!(
        post.1.distance(at) < 0.05,
        "and it stays bolted where it stood"
    );

    // A whole combo and more: it never falls.
    for _ in 0..6 {
        game.tap(KeyCode::KeyJ);
        game.run_seconds(0.3);
    }
    game.run_seconds(1.0);
    let post = targets(&mut game).remove(0);
    assert_eq!(post.2, post.3, "it never wears down");
    assert_eq!(post.4, "sparring_post_idle", "and idles once it settles");
}

#[test]
fn the_hanged_hull_swings_away_from_a_blow_and_hangs_back() {
    let mut game = in_the_hall(15.1);
    game.run_seconds(0.5);
    let hull = targets(&mut game).remove(1);
    assert_eq!(hull.0, "hanged_hull");
    let rest = hull.1;

    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.25);
    let swung = targets(&mut game).remove(1);
    assert!(
        swung.1.x - rest.x > 0.15,
        "the blow swings it away from the hero: {} from {}",
        swung.1.x,
        rest.x
    );
    assert!(
        swung.1.y >= rest.y - 0.01,
        "and its chain lifts it as it swings"
    );
    assert_eq!(swung.2, swung.3, "its health is whole again at once");
    let chain = {
        let world = game.app.world_mut();
        world
            .query::<&crate::game::training::ChainLink>()
            .iter(world)
            .count()
    };
    assert!(chain > 0, "it hangs on its chain");

    game.run_seconds(20.0);
    let settled = targets(&mut game).remove(1);
    assert!(
        settled.1.distance(rest) < 0.1,
        "it comes to hang where it did: {} against {}",
        settled.1,
        rest
    );
}

/// The Hub, small: the hero beside a Sparring Post.
const HUB: &str = "
room_id: 0
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 4, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
devices:
  - { kind: sparring_post, position_h: { x: 4.9, y: 1 } }
enemy_spawns: []
bonus: { x_h: 20, y_h: 1 }
";

#[test]
fn in_the_hub_the_targets_wear_no_health_bar_and_fill_the_dust_shown_there() {
    let mut game = HeadlessGame::new();
    let hub: RoomConfig = yaml_serde::from_str(HUB).expect("the hub should parse");
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .insert(RoomConfig::HUB_ID, hub);
    game.begin_run();
    assert_eq!(game.session().room_id, RoomConfig::HUB_ID);
    game.run_seconds(3.0);
    let bars = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<&crate::game::combat::EnemyHealthBar>()
            .iter(world)
            .count()
            + world
                .query::<&crate::game::combat::EnemyHealthBarBackground>()
                .iter(world)
                .count()
    };
    assert_eq!(game.session().dust, 0.0, "the hero comes in empty");
    let entering = {
        let world = game.app.world_mut();
        world
            .query::<&crate::game::entrances::GlitchPiece>()
            .iter(world)
            .count()
    };
    assert_eq!(
        entering, 0,
        "the targets stand there, no entrance hung on them"
    );

    game.tap(KeyCode::KeyJ);
    game.run_seconds(0.3);
    assert_eq!(bars(&mut game), 0, "the post wears no health bar");
    assert!(game.session().dust > 0.0, "a blow on it fills the dust");
    let gauge = {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Visibility, With<crate::game::interface::DustBarFrame>>()
            .iter(world)
            .all(|visibility| *visibility == Visibility::Visible)
    };
    assert!(gauge, "and the dust gauge shows it in the Hub");

    let unit = game.data().gameplay.dust.unit;
    while game.session().dust < unit {
        game.tap(KeyCode::KeyJ);
        game.run_seconds(0.3);
    }
    game.tap(KeyCode::KeyK);
    game.run_seconds(0.5);
    assert!(
        game.session().dust < unit,
        "Release lets it go: {}",
        game.session().dust
    );
    assert_eq!(bars(&mut game), 0, "still no health bar");
}
