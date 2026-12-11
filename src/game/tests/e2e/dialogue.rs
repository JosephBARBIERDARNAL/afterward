use super::*;
use crate::game::dialogue::Talk;

impl HeadlessGame {
    fn talk(&self) -> &Talk {
        self.app.world().resource::<Talk>()
    }

    /// What the line on show says, and whether the hero says it.
    fn said(&self) -> Option<(bool, String)> {
        self.talk()
            .said
            .as_ref()
            .map(|said| (said.by_hero, said.words.clone()))
    }

    /// Puts the hero in front of the Hub's own merchant, on the floor they
    /// stand on, so the hero settles there while the talk goes on.
    fn step_up_to_the_hubs_merchant(&mut self) {
        let at = self
            .data()
            .rooms
            .get(&RoomConfig::HUB_ID)
            .expect("the Hub is made")
            .devices
            .iter()
            .find(|device| device.kind == crate::data::DeviceKind::Merchant)
            .expect("the Hub has its merchant")
            .position_h;
        let world = self.app.world_mut();
        for (mut transform, mut body) in world
            .query::<(&mut Transform, &mut PlayerBody)>()
            .iter_mut(world)
        {
            transform.translation.x = at.x_h * H_WORLD_UNITS;
            transform.translation.y = (at.y_h + 0.5) * H_WORLD_UNITS;
            body.velocity = Vec2::ZERO;
        }
        self.run_seconds(0.1);
    }

    /// Interact once, then waits for the line it brought on to come out.
    fn go_on(&mut self) {
        self.tap(KeyCode::KeyE);
        self.run_seconds(2.0);
    }
}

#[test]
fn the_merchant_speaks_once_as_the_hero_comes_near_and_the_hero_answers() {
    let mut game = HeadlessGame::new();
    game.begin_run();
    game.app
        .world_mut()
        .resource_mut::<PlayerSave>()
        .slot_mut()
        .heard
        .clear();
    game.step_up_to_the_hubs_merchant();
    assert_eq!(
        game.screen(),
        GameScreen::Dialogue,
        "coming near starts the talk"
    );
    let (by_hero, first) = game.said().expect("a line on show");
    assert!(!by_hero);
    assert!(first.contains("this one wasn't different"), "{first}");

    // The letters come out one by one, and Interact shows the rest at once.
    game.run_seconds(0.1);
    let (out, to_come) = game.talk().split();
    assert!(
        !out.is_empty() && !to_come.is_empty(),
        "{out:?} / {to_come:?}"
    );
    game.tap(KeyCode::KeyE);
    assert!(game.talk().split().1.is_empty(), "the whole line is out");

    // On to the hero's answer: Down picks the second, Interact says it.
    game.go_on();
    let answers = game.talk().choosing.clone().expect("the hero answers");
    assert_eq!(
        answers
            .iter()
            .map(|answer| answer.answer.as_str())
            .collect::<Vec<_>>(),
        ["?", "..."]
    );
    game.tap(KeyCode::ArrowDown);
    assert_eq!(game.talk().answer, 1);
    game.go_on();
    assert_eq!(game.said(), Some((true, String::from("..."))));
    game.go_on();
    let (by_hero, reply) = game.said().expect("the merchant replies");
    assert!(!by_hero);
    assert!(reply.contains("The mask"), "{reply}");

    // The last line goes, and with it the talk, saved as heard.
    game.go_on();
    assert_eq!(game.screen(), GameScreen::Playing);
    assert!(game.save().slot().heard.contains("first_return"));

    // Stepping away and back says nothing more on the same visit.
    game.run_seconds(0.2);
    {
        let world = game.app.world_mut();
        for mut transform in world
            .query_filtered::<&mut Transform, With<PlayerBody>>()
            .iter_mut(world)
        {
            transform.translation.x -= 6.0 * H_WORLD_UNITS;
        }
    }
    game.run_seconds(0.2);
    game.step_up_to_the_hubs_merchant();
    assert_eq!(game.screen(), GameScreen::Playing);
}

#[test]
fn the_merchant_trades_only_once_the_hero_brings_something_back() {
    let mut game = HeadlessGame::new();
    game.begin_run();
    assert!(!game.save().slot().brought_back());
    game.step_up_to_the_hubs_merchant();
    assert_eq!(game.screen(), GameScreen::Playing, "nothing due: no talk");

    // Empty-handed, Interact gets a word instead of the shelves.
    game.tap(KeyCode::KeyE);
    game.run_seconds(2.0);
    assert_eq!(game.screen(), GameScreen::Dialogue);
    let (by_hero, words) = game.said().expect("the merchant says so");
    assert!(!by_hero);
    assert!(
        game.data()
            .dialogue
            .merchant
            .empty_handed
            .iter()
            .any(|line| matches!(
                line,
                crate::data::Line::Merchant(variants) if variants.0.contains(&words)
            )),
        "{words}"
    );
    game.go_on();
    assert_eq!(game.screen(), GameScreen::Playing);

    // A shard brought back opens the shelves.
    game.app
        .world_mut()
        .resource_mut::<PlayerSave>()
        .slot_mut()
        .shards = 1;
    game.run_seconds(0.1);
    game.tap(KeyCode::KeyE);
    game.run_seconds(0.1);
    assert_eq!(game.screen(), GameScreen::Shop);
}
