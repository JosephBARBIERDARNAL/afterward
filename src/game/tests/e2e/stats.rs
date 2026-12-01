use super::*;
use crate::game::stats::{Best, Outcome, Tally};

impl HeadlessGame {
    fn stats(&self) -> &PlayerStats {
        self.app.world().resource::<PlayerStats>()
    }
}

#[test]
fn a_run_is_counted_room_by_room_and_summed_up_where_it_ends() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.give_up_every_bonus();
    let room = game.session().room_id;
    let stats = &game.stats().saved;
    assert_eq!(stats.lifetime.runs, 1, "the run is counted as it opens");
    assert_eq!(stats.runs.len(), 1);
    assert!(
        stats.runs.iter().all(|run| run.rooms.is_empty()) && stats.rooms.is_empty(),
        "room 0 is not a room of the stats"
    );

    // What the game says happens is added up as the room is played.
    game.hit_player(5.0);
    game.app.world_mut().write_message(Tally::Dealt {
        damage: 18.0,
        source: "combo",
        critical: true,
    });
    for landed in [true, true, false] {
        game.app.world_mut().write_message(Tally::Blow {
            landed,
            combo: true,
        });
    }
    game.app
        .world_mut()
        .write_message(Tally::Kill(String::from("blade_unit")));
    game.defeat_enemies();
    game.run_seconds(0.2);
    let run = game.stats().saved.runs.first().expect("the run is kept");
    assert_eq!(run.rooms.len(), 1, "the cleared room is added to the run");
    let cleared = run.rooms.first().expect("the cleared room");
    assert_eq!(cleared.room, room);
    assert_eq!(cleared.kills, 1);
    assert_eq!(cleared.dealt, 18.0);
    assert_eq!(cleared.taken, 5.0);
    assert!(!cleared.untouched, "the player was hit");
    assert_eq!(run.fight.criticals, 1);
    assert_eq!((run.fight.swings, run.fight.misses), (3, 1));
    assert_eq!(run.fight.best_streak, 2);
    assert!(run.time_s > 0.0, "the run's time runs");
    let lifetime = &game.stats().saved.lifetime;
    assert_eq!(lifetime.rooms_cleared, 1);
    assert_eq!(
        game.stats()
            .saved
            .rooms
            .get(&room)
            .expect("the stats keep the room")
            .cleared,
        1
    );

    // The bonuses put on offer, and the one chosen, are counted.
    game.take_bonus();
    let offered = game.session().offered_bonuses.clone();
    game.tap(KeyCode::Digit1);
    game.app.update();
    let stats = &game.stats().saved;
    assert_eq!(
        stats
            .runs
            .first()
            .and_then(|run| run.rooms.first())
            .and_then(|cleared| cleared.picked.as_ref())
            .map(|pick| &pick.id),
        offered.first().map(|offer| &offer.id),
        "the room remembers the bonus it gave"
    );
    let picked = offered.first().expect("three offers");
    assert_eq!(
        stats.bonuses.get(&picked.id).map(|bonus| bonus.picked),
        Some(1)
    );
    assert!(
        offered
            .iter()
            .all(|offer| stats.bonuses.get(&offer.id).map(|bonus| bonus.offered) == Some(1))
    );

    // A death ends the run, and the screen it ends on sums it up. A won
    // room puts its shots out, so the shot is fired in the next one.
    game.drift_on();
    game.wait_for_screen(GameScreen::Playing, 10.0);
    let world = game.app.world_mut();
    let at = world
        .query_filtered::<&Transform, With<PlayerBody>>()
        .single(world)
        .expect("one player")
        .translation;
    world.spawn((
        Transform::from_translation(at + Vec3::X * 10.0),
        CombatProjectile {
            velocity_x: -H_WORLD_UNITS,
            velocity_y: 0.0,
            damage: 1000.0,
            life_s: 1.0,
            remaining_range: H_WORLD_UNITS,
            half_size: Vec2::splat(4.0),
            cause: Cause(String::from("rifle_unit")),
        },
    ));
    game.wait_for_screen(GameScreen::Dead, 10.0);
    let (run, bests) = game.stats().ended.clone().expect("the run is summed up");
    assert_eq!(run.outcome, Outcome::Died);
    assert_eq!(run.killed_by.as_deref(), Some("rifle_unit"));
    assert!(bests.contains(&Best::Rooms), "a first run sets records");
    let saved = &game.stats().saved;
    assert_eq!(saved.lifetime.deaths, 1);
    assert_eq!(saved.lifetime.killed_by.get("rifle_unit"), Some(&1));
    assert_eq!(saved.bests.rooms, 1);
    game.app.update();
    let world = game.app.world_mut();
    let written = world
        .query::<&Text>()
        .iter(world)
        .map(|text| text.0.clone())
        .collect::<Vec<_>>();
    for line in ["THIS RUN", "NEW RECORDS", "Rifle unit"] {
        assert!(
            written.iter().any(|text| text == line),
            "the end of the run shows {line:?}"
        );
    }

    // Death leads back to the Hub alone; Escape does nothing there.
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::Dead);
    game.tap(KeyCode::Enter);
    assert_eq!(game.session().room_id, RoomConfig::HUB_ID);

    // The main menu's Stats screen shows it on one page: a few numbers, and
    // what share of the damage each source dealt and took. The menu is
    // reached by giving the new run up from the pause menu.
    game.wait_for_screen(GameScreen::Playing, 5.0);
    game.tap(KeyCode::Escape);
    game.tap(KeyCode::KeyM);
    game.tap(KeyCode::KeyM);
    assert_eq!(game.screen(), GameScreen::MainMenu);
    game.tap(KeyCode::KeyT);
    assert_eq!(game.screen(), GameScreen::Stats);
    let world = game.app.world_mut();
    let written = world
        .query::<&Text>()
        .iter(world)
        .map(|text| text.0.clone())
        .collect::<Vec<_>>();
    for line in ["RUNS", "DAMAGE DEALT", "DAMAGE TAKEN", "Rifle unit"] {
        assert!(
            written.iter().any(|text| text == line),
            "the stats show {line:?}"
        );
    }
    assert!(
        written.iter().any(|text| text.ends_with('%')),
        "the damage is shared out in percentages: {written:?}"
    );
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::MainMenu);
}

#[test]
fn a_run_left_is_given_up() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.defeat_enemies();
    game.take_bonus();
    game.tap(KeyCode::Digit1);
    game.wait_for_screen(GameScreen::Playing, 3.0);
    let build = game.session().owned_bonuses.clone();
    assert_eq!(build.len(), 1, "room 1's bonus");

    // Restarted, the run given up keeps its own build, not the new run's.
    game.tap(KeyCode::Escape);
    game.tap(KeyCode::KeyR);
    game.tap(KeyCode::KeyR);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    let stats = &game.stats().saved;
    assert_eq!(stats.runs.len(), 2);
    let given_up = stats.runs.first().expect("the run given up");
    let new = stats.runs.get(1).expect("the new run");
    assert_eq!(given_up.outcome, Outcome::GaveUp);
    assert_eq!(
        given_up
            .build
            .iter()
            .map(|pick| &pick.id)
            .collect::<Vec<_>>(),
        build.iter().map(|pick| &pick.id).collect::<Vec<_>>()
    );
    assert_eq!(new.outcome, Outcome::Unfinished, "the new run");

    // Left for the main menu, it is given up too.
    game.tap(KeyCode::Escape);
    game.tap(KeyCode::KeyM);
    game.tap(KeyCode::KeyM);
    assert_eq!(game.screen(), GameScreen::MainMenu);
    let stats = &game.stats().saved;
    assert_eq!(stats.lifetime.runs, 2);
    assert_eq!(
        stats.runs.get(1).map(|run| &run.outcome),
        Some(&Outcome::GaveUp)
    );
    assert!(game.stats().ended.is_some());
}
