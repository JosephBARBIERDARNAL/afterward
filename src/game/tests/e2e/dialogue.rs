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
fn the_merchant_speaks_only_after_trade_is_selected() {
    let mut game = HeadlessGame::new();
    game.begin_run();
    game.app
        .world_mut()
        .resource_mut::<PlayerSave>()
        .slot_mut()
        .heard
        .clear();
    game.step_up_to_the_hubs_merchant();
    assert_eq!(game.screen(), GameScreen::Playing, "approach is silent");
    game.tap(KeyCode::KeyE);
    assert_eq!(game.screen(), GameScreen::Dialogue, "Trade starts the talk");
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

    // The hero's answer comes as written, then the merchant goes on.
    game.go_on();
    assert_eq!(game.said(), Some((true, String::from("?"))));
    game.go_on();
    let (by_hero, reply) = game.said().expect("the merchant goes on");
    assert!(!by_hero);
    assert!(
        reply.contains("first choice") || reply.contains("No rush"),
        "{reply}"
    );

    // The last line goes, and with it the talk, saved as heard. With nothing
    // brought back yet, the shelves stay hidden.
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

    // Once something is brought back, the talk it brings on opens the shelves.
    game.app
        .world_mut()
        .resource_mut::<PlayerSave>()
        .slot_mut()
        .shards = 1;
    game.tap(KeyCode::KeyE);
    assert_eq!(game.screen(), GameScreen::Dialogue);
    while game.screen() == GameScreen::Dialogue {
        game.go_on();
    }
    assert_eq!(game.screen(), GameScreen::Shop);
    assert!(game.save().slot().heard.contains("brought_back"));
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
        matches!(
            game.data().dialogue.merchant.empty_handed.first().map(Vec::as_slice),
            Some([crate::data::Line::Merchant(variants)]) if variants.0.contains(&words)
        ),
        "{words}"
    );
    game.go_on();
    assert_eq!(game.screen(), GameScreen::Playing);
    assert_eq!(game.save().slot().empty_handed_said, 1);

    // Once every empty-handed word is said, the merchant keeps quiet.
    let said_all = game.data().dialogue.merchant.empty_handed.len();
    game.app
        .world_mut()
        .resource_mut::<PlayerSave>()
        .slot_mut()
        .empty_handed_said = u32::try_from(said_all).unwrap_or(u32::MAX);
    game.tap(KeyCode::KeyE);
    game.run_seconds(0.5);
    assert_eq!(game.screen(), GameScreen::Playing, "nothing new to say");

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

#[test]
fn back_from_a_death_the_merchant_speaks_of_it_once() {
    let mut game = HeadlessGame::new();
    game.start_run();
    let chapter = game.session().chapter_id;
    game.hit_player(1000.0);
    game.wait_for_screen(GameScreen::RoomIntro, 15.0);
    game.wait_for_screen(GameScreen::Playing, 15.0);
    assert_eq!(game.session().room_id, RoomConfig::HUB_ID);
    assert_eq!(game.save().slot().room_losses.get(&chapter), Some(&1));
    // Something brought back, so that the talk opens the shelves after.
    game.app
        .world_mut()
        .resource_mut::<PlayerSave>()
        .slot_mut()
        .shards = 1;

    game.step_up_to_the_hubs_merchant();
    game.tap(KeyCode::KeyE);
    game.run_seconds(2.0);
    assert_eq!(game.screen(), GameScreen::Dialogue, "the loss comes first");
    let first = game
        .data()
        .dialogue
        .merchant
        .losses
        .said_of(chapter, false, 1)
        .and_then(|lines| match lines.first() {
            Some(crate::data::Line::Merchant(variants)) => variants.0.first().cloned(),
            _ => None,
        })
        .expect("the chapter's first loss is spoken of");
    assert_eq!(game.said().map(|(_, words)| words), Some(first));
    while game.screen() == GameScreen::Dialogue {
        game.go_on();
    }
    assert_eq!(game.screen(), GameScreen::Shop);
    assert!(
        game.save()
            .slot()
            .last_death
            .as_ref()
            .is_some_and(|death| !death.untold),
        "told, and saved so"
    );
}
