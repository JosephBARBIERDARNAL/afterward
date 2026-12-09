use super::*;
use crate::game::stats::Tally;

impl HeadlessGame {
    pub(super) fn stats(&self) -> &PlayerStats {
        self.app.world().resource::<PlayerStats>()
    }
}

#[test]
fn a_run_is_added_up_room_by_room_and_summed_up_where_it_ends() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.give_up_every_bonus();
    assert_eq!(
        game.stats().run().map(|run| run.rooms_cleared),
        Some(0),
        "the run is counted from the moment it opens, room 0 aside"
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
    game.app.world_mut().write_message(Tally::Kill {
        kind: String::from("blade_unit"),
        experience: 5,
    });
    game.defeat_enemies();
    game.run_seconds(0.2);
    let run = game.stats().run().expect("the run is counted").clone();
    assert_eq!(run.rooms_cleared, 1, "the cleared room is added to the run");
    assert_eq!(run.fight.kill_count(), 1);
    assert_eq!(run.fight.dealt_total(), 18.0);
    assert_eq!(run.fight.taken_total(), 5.0);
    assert_eq!(run.fight.criticals, 1);
    assert_eq!((run.fight.swings, run.fight.misses), (3, 1));
    assert_eq!(run.fight.best_streak, 2);
    assert!(run.time_s > 0.0, "the run's time runs");

    // A death ends the run, and the screen it ends on sums it up. A won
    // room puts its shots out, so the shot is fired in the next one.
    game.take_bonus();
    game.choose_bonus(0);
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
    let ended = game.stats().ended.clone().expect("the run is summed up");
    assert_eq!(ended.killed_by.as_deref(), Some("rifle_unit"));
    assert_eq!(ended.rooms_cleared, 1);

    // The saved game keeps the death: the Hub stands an echo for it and a
    // terminal tells how it ended.
    let slot = game.save().slot();
    assert_eq!(slot.deaths, 1);
    assert_eq!(
        slot.last_death.as_ref().map(|death| death.killer.as_str()),
        Some("rifle_unit")
    );

    game.app.update();
    let world = game.app.world_mut();
    let written = world
        .query::<&Text>()
        .iter(world)
        .map(|text| text.0.clone())
        .collect::<Vec<_>>();
    for line in ["Rooms cleared", "Rifle unit"] {
        assert!(
            written.iter().any(|text| text == line),
            "the end of the run shows {line:?}"
        );
    }

    // Death leads back to the Hub alone; Escape does nothing there. The
    // first press runs the experience out rather than pressing Continue.
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::Dead);
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::Dead, "the first press skips");
    game.tap(KeyCode::Enter);
    assert_eq!(game.session().room_id, RoomConfig::HUB_ID);
}

#[test]
fn a_run_left_is_given_up_and_the_next_one_starts_over() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.defeat_enemies();
    game.take_bonus();
    game.choose_bonus(0);
    game.wait_for_screen(GameScreen::Playing, 3.0);
    assert_eq!(game.session().owned_bonuses.len(), 1, "room 1's bonus");

    // Given up, the run makes way for a new one in the Hub, which starts
    // over with nothing of its own yet.
    game.tap(KeyCode::Escape);
    game.press_menu(MenuAction::GiveUp);
    game.press_menu(MenuAction::ConfirmLeave);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(
        game.stats().run().map(|run| run.rooms_cleared),
        Some(0),
        "the new run starts over"
    );
    assert!(
        game.stats().ended.is_none(),
        "the run being played is not a run that ended"
    );
    assert_eq!(game.save().slot().deaths, 0, "giving up is not dying");

    // The Hub is left for the main menu without asking, and the run waiting
    // there is given up too.
    assert_eq!(game.session().room_id, RoomConfig::HUB_ID);
    game.tap(KeyCode::Escape);
    game.press_menu(MenuAction::MainMenu);
    assert_eq!(game.screen(), GameScreen::MainMenu);
    assert!(
        game.stats().ended.is_some(),
        "the run left is summed up where it ended"
    );
    assert!(game.stats().run().is_none(), "no run is being counted");
}
