//! The run's clock in the corner, turned on from the settings.

use super::*;
use crate::game::run_timer::RunTimer;

/// Whether the clock is drawn, and what it reads.
fn clock(game: &mut HeadlessGame) -> (Visibility, String) {
    let world = game.app.world_mut();
    world
        .query_filtered::<(&Visibility, &Text), With<RunTimer>>()
        .iter(world)
        .map(|(visibility, text)| (*visibility, text.0.clone()))
        .next()
        .expect("the clock is spawned")
}

#[test]
fn the_run_timer_is_off_until_turned_on_and_stands_still_over_a_pause() {
    let mut game = HeadlessGame::new();
    assert!(
        !game.app.world().resource::<PlayerSettings>().run_timer,
        "off by default"
    );
    game.start_run();
    game.run_seconds(0.3);
    assert_eq!(clock(&mut game).0, Visibility::Hidden);

    // Turned on in the settings, it shows the run's time once back in it.
    game.tap(KeyCode::Escape);
    game.press_menu(MenuAction::OpenSettings);
    game.press_menu(MenuAction::Toggle(Switch::RunTimer));
    assert!(game.app.world().resource::<PlayerSettings>().run_timer);
    game.tap(KeyCode::Escape);
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::Playing);
    game.run_seconds(0.3);
    let (shown, reading) = clock(&mut game);
    assert_eq!(shown, Visibility::Inherited);
    assert!(reading.starts_with("0:0"), "a fresh run's time: {reading}");

    // A pause stops the run's clock, and hides it with the HUD.
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::Paused);
    let played_s = game.stats().run_time_s();
    game.run_seconds(1.0);
    assert_eq!(game.stats().run_time_s(), played_s);
    assert_eq!(clock(&mut game).0, Visibility::Hidden);

    // The Hub is not part of a run: given up, the clock goes.
    game.press_menu(MenuAction::GiveUp);
    game.press_menu(MenuAction::ConfirmLeave);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(clock(&mut game).0, Visibility::Hidden);
}
