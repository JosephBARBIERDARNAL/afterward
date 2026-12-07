use super::*;
use crate::game::{
    audio::ExperienceSound,
    interface::{ExperienceBarFrame, ExperienceBarLevel, ExperienceBarText},
    progression::RunReward,
    run_end::{
        ExperienceBar, ExperienceFill, ExperienceLevel, ExperienceTotal, RunEndHero, RunEndPrompt,
        RunEndTally,
    },
};

/// A hall of its own with three robots in it, the first within a hit's
/// reach of the spawn, so a scenario's kills are worth a known amount
/// whatever the authored rooms come to hold.
const HALL: &str = "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { type_id: blade_unit, position_h: { x: 3.9, y: 1 } }
  - { type_id: blade_unit, position_h: { x: 6.5, y: 1 } }
  - { type_id: blade_unit, position_h: { x: 17, y: 1 } }
bonus: { x_h: 21, y_h: 1 }
";

/// Lays `HALL` over room 1 and plays a run into it.
fn in_the_hall() -> HeadlessGame {
    let mut game = HeadlessGame::new();
    let room = yaml_serde::from_str(HALL).expect("the inline hall");
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .insert(1, room);
    game.start_run();
    game
}

/// Puts the two robots standing near the spawn down with the player's own
/// blows, which is what tallies a kill and rolls what it was worth. The
/// third is left standing far off, so the room never clears and the shots a
/// won room puts out still fly.
fn punch_two_down(game: &mut HeadlessGame) {
    // A blow of any weight kills, so the scenario never leans on how many
    // hits a type takes.
    let world = game.app.world_mut();
    for (mut enemy, transform) in world
        .query::<(&mut EnemyBody, &Transform)>()
        .iter_mut(world)
    {
        if transform.translation.x < 10.0 * H_WORLD_UNITS {
            enemy.health = 1.0;
        }
    }
    let mut swung = 0;
    while game.enemies().len() > 1 && swung < 40 {
        game.tap(KeyCode::KeyJ);
        game.run_seconds(0.25);
        swung += 1;
    }
    assert_eq!(game.enemies().len(), 1, "two went down, one stands far off");
}

#[test]
fn a_run_that_ends_in_death_pays_its_kills_into_the_saved_game() {
    let mut game = in_the_hall();
    assert_eq!(
        game.save().slot().experience,
        0,
        "a fresh game has earned nothing"
    );
    // Two of the three go down; the third keeps the room unclear.
    punch_two_down(&mut game);
    assert_eq!(
        game.save().slot().experience,
        0,
        "nothing is paid in while the run is still being played"
    );

    game.hit_player(1000.0);
    game.wait_for_screen(GameScreen::Dead, 10.0);
    let ended = game.stats().ended.clone().expect("the run is summed up");
    assert_eq!(ended.fight.kill_count(), 2, "two of the hall's robots");
    let earned = ended.fight.experience;
    let worth = u64::from(
        game.data()
            .enemies
            .types
            .get("blade_unit")
            .expect("the type is in the data")
            .xp,
    );
    let jitter = u64::from(game.data().gameplay.progression.kill_jitter);
    assert!(
        (worth - jitter) * 2 <= earned && earned <= (worth + jitter) * 2,
        "two kills, each rolled around what the type is worth: {earned}"
    );
    assert_eq!(
        game.save().slot().experience,
        earned,
        "the run's kills are paid into the saved game once it ends"
    );
    let reward = game.app.world().resource::<RunReward>();
    assert_eq!(reward.gained, earned);
    assert_eq!(
        reward.from.level, 1,
        "it sets off at level 1 with an empty bar"
    );
    assert_eq!(reward.from.into_level, 0);
}

#[test]
fn a_run_restarted_or_left_pays_nothing_at_all() {
    let mut game = in_the_hall();
    punch_two_down(&mut game);

    // Restarted from the pause menu: the run is given up, and with it
    // everything it had earned.
    game.tap(KeyCode::Escape);
    game.press_menu(MenuAction::Restart);
    game.press_menu(MenuAction::ConfirmLeave);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(
        game.save().slot().experience,
        0,
        "a run given up pays no experience"
    );
    assert_eq!(game.app.world().resource::<RunReward>().gained, 0);
}

#[test]
fn a_level_raises_max_health_for_every_run_that_follows() {
    let mut game = in_the_hall();
    let progression = &game.data().gameplay.progression;
    let starting = game.data().gameplay.player.max_health;
    let per_level = progression.per_level.max_health;
    let two_levels = progression.level_cost(1) + progression.level_cost(2);
    assert_eq!(game.session().max_health, starting);

    // A game that has earned two levels' worth of experience.
    game.app
        .world_mut()
        .resource_mut::<PlayerSave>()
        .slot_mut()
        .experience = two_levels;
    game.hit_player(1000.0);
    game.wait_for_screen(GameScreen::Dead, 10.0);
    // Enter runs the bar out; the next press goes back to the Hub.
    game.tap(KeyCode::Enter);
    game.tap(KeyCode::Enter);
    game.wait_for_screen(GameScreen::RoomIntro, 10.0);
    assert_eq!(game.session().room_id, RoomConfig::HUB_ID);
    assert_eq!(
        game.session().max_health,
        starting + per_level * 2.0,
        "level 3 carries two levels' worth of health into the run"
    );
    assert_eq!(
        game.session().health,
        game.session().max_health,
        "and the run opens whole"
    );
}

#[test]
fn the_experience_bar_shows_in_the_hub_alone() {
    let mut game = in_the_hall();
    let shown = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        *world
            .query_filtered::<&Visibility, With<ExperienceBarFrame>>()
            .single(world)
            .expect("the bar is laid out at startup")
    };
    assert_eq!(
        shown(&mut game),
        Visibility::Hidden,
        "a run being played shows no bar: it earns nothing until it ends"
    );
    game.hit_player(1000.0);
    game.wait_for_screen(GameScreen::Dead, 10.0);
    game.tap(KeyCode::Enter);
    game.tap(KeyCode::Enter);
    game.wait_for_screen(GameScreen::RoomIntro, 10.0);
    game.run_seconds(0.2);
    assert_eq!(game.session().room_id, RoomConfig::HUB_ID);
    assert_eq!(
        shown(&mut game),
        Visibility::Visible,
        "the Hub shows where the saved game stands"
    );
    let standing = game
        .data()
        .gameplay
        .progression
        .standing(game.save().slot().experience);
    let world = game.app.world_mut();
    assert_eq!(
        world
            .query_filtered::<&Text, With<ExperienceBarText>>()
            .single(world)
            .expect("the XP reading")
            .0,
        standing.reading()
    );
    assert_eq!(
        world
            .query_filtered::<&Text, With<ExperienceBarLevel>>()
            .single(world)
            .expect("the separate level label")
            .0,
        format!("LVL {}", standing.level)
    );
}

#[test]
fn the_screen_a_run_ends_on_counts_up_then_runs_the_bar_out_and_a_press_skips_it() {
    let mut game = in_the_hall();
    punch_two_down(&mut game);
    // Enough experience that the bar crosses two levels, so the run-out has
    // levels to announce rather than only creeping along.
    let two_levels = {
        let progression = &game.data().gameplay.progression;
        progression.level_cost(1) + progression.level_cost(2) + 5
    };
    game.app
        .world_mut()
        .resource_mut::<PlayerStats>()
        .set_run_experience(two_levels);
    game.hit_player(1000.0);
    game.wait_for_screen(GameScreen::Dead, 10.0);
    // A frame on the screen, well short of `summary.count_gap_s`.
    game.run_seconds(0.05);

    /// How far along the bar its fill stands.
    fn filled(game: &mut HeadlessGame) -> Val {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Node, With<ExperienceFill>>()
            .single(world)
            .expect("the bar has a fill")
            .width
    }

    // The hero stands beside the card, bare-faced and larger than in a room,
    // with the line that says how to go on under them.
    let world = game.app.world_mut();
    let hero = world
        .query_filtered::<&ComputedNode, With<RunEndHero>>()
        .single(world)
        .expect("the hero stands on the screen the run ends on");
    let drawn = hero.size * hero.inverse_scale_factor;
    assert!(
        drawn.x > 200.0 && drawn.y > 200.0,
        "the hero is drawn large beside the card: {drawn:?}"
    );
    let world = game.app.world_mut();
    let prompt = world
        .query_filtered::<&Text, With<RunEndPrompt>>()
        .single(world)
        .expect("the line that says how to go on")
        .0
        .clone();
    assert!(
        prompt.starts_with("Press ") && prompt.ends_with(" to continue"),
        "the prompt names the key: {prompt:?}"
    );

    // The bar is laid out under the table, with the level beside it and
    // nothing in it yet. A headless game has no window, so a width in
    // percent measures nothing: the bar is read by what it is set to.
    let world = game.app.world_mut();
    let bar = world
        .query_filtered::<&Node, With<ExperienceBar>>()
        .single(world)
        .expect("one bar, under the table");
    assert_eq!(
        (bar.flex_grow, bar.height),
        (1.0, px(28)),
        "the bar takes the width the level and the total leave it"
    );
    let world = game.app.world_mut();
    assert_eq!(
        world
            .query_filtered::<&Text, With<ExperienceLevel>>()
            .single(world)
            .expect("the level stands beside the bar")
            .0,
        "LVL 1",
        "it sets off at the level the game stood at"
    );
    assert_eq!(filled(&mut game), percent(0), "the bar opens empty");

    // Nothing has counted up yet: the numbers and the total open at nothing.
    let total = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<&Text, With<ExperienceTotal>>()
            .single(world)
            .expect("the total stands beside the bar")
            .0
            .clone()
    };
    assert_eq!(total(&mut game), "+0 XP");
    assert!(
        !game.app.world().resource::<RunEndTally>().finished,
        "the run-out is still going"
    );

    // The main action button runs the whole thing out at once rather than
    // pressing Continue.
    game.tap(KeyCode::Enter);
    assert_eq!(
        game.screen(),
        GameScreen::Dead,
        "the press skipped, not went"
    );
    assert!(game.app.world().resource::<RunEndTally>().finished);
    game.run_seconds(0.1);
    assert_eq!(
        total(&mut game),
        format!("+{two_levels} XP"),
        "the whole gain stands at once"
    );
    assert!(
        matches!(filled(&mut game), Val::Percent(along) if along > 0.0),
        "and the bar stands part-filled into level 3: {:?}",
        filled(&mut game)
    );
    assert_eq!(
        game.app.world().resource::<RunReward>().to.level,
        3,
        "two levels' worth and a little over reaches level 3"
    );

    // And the press after it goes back to the Hub.
    game.tap(KeyCode::Enter);
    assert_eq!(game.screen(), GameScreen::RoomIntro);
}

#[test]
fn the_bar_is_heard_filling_and_falls_silent_the_moment_it_stands_still() {
    let mut game = in_the_hall();
    punch_two_down(&mut game);
    let two_levels = {
        let progression = &game.data().gameplay.progression;
        progression.level_cost(1) + progression.level_cost(2) + 5
    };
    game.app
        .world_mut()
        .resource_mut::<PlayerStats>()
        .set_run_experience(two_levels);
    game.hit_player(1000.0);
    game.wait_for_screen(GameScreen::Dead, 10.0);

    let heard = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world.query::<&ExperienceSound>().iter(world).count()
    };
    // The numbers count up first, in silence.
    let sets_off_s = {
        let summary = &game.data().gameplay.progression.summary;
        summary.count_gap_s * 3.0 + summary.count_s * 2.0
    };
    game.run_seconds(sets_off_s - 0.2);
    assert_eq!(heard(&mut game), 0, "nothing until the bar sets off");

    // Then the bar runs in, and is heard doing it.
    game.run_seconds(0.3);
    assert_eq!(heard(&mut game), 1, "the bar is heard filling");

    // The recording runs far longer than the fill, so the moment the bar
    // stands still it is cut off rather than left droning.
    game.tap(KeyCode::Enter);
    game.run_seconds(0.1);
    assert!(game.app.world().resource::<RunEndTally>().finished);
    assert_eq!(heard(&mut game), 0, "and falls silent as the bar lands");
}
