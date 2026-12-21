use super::*;
use crate::{
    data::{DeviceConfig, DeviceKind, Placement, SpawnPosition},
    game::{
        devices::Device,
        shop::{ShopFocus, ShopList, ShopWare, ShopWareFill, ShopWords},
    },
};

/// Where this scenario stands the merchant, whatever the Hub's authored
/// layout.
const MERCHANT_AT: SpawnPosition = SpawnPosition { x_h: 8.0, y_h: 2.0 };

impl HeadlessGame {
    /// Stands one merchant in the Hub, and no other device but its rift,
    /// before the room is laid out.
    fn stand_the_merchant_in_the_hub(&mut self) {
        if let Some(hub) = self
            .app
            .world_mut()
            .resource_mut::<GameData>()
            .rooms
            .get_mut(&RoomConfig::HUB_ID)
        {
            hub.devices.retain(|device| device.kind == DeviceKind::Rift);
            hub.devices.push(DeviceConfig {
                position_h: MERCHANT_AT,
                kind: DeviceKind::Merchant,
                placement: Placement::default(),
            });
        }
    }

    /// Puts the hero in front of the merchant.
    fn step_up_to_the_merchant(&mut self) {
        self.stand_at(MERCHANT_AT.x_h, MERCHANT_AT.y_h);
        self.run_seconds(0.1);
    }

    fn shop_focus(&self) -> &ShopFocus {
        self.app.world().resource::<ShopFocus>()
    }

    /// Walks the focus down the list to the ware `id`.
    fn walk_the_focus_to(&mut self, id: &str) {
        for _ in 0..self.shop_focus().wares.len() {
            if self.shop_focus().focused_id().as_deref() == Some(id) {
                return;
            }
            self.tap(KeyCode::ArrowDown);
            self.app.update();
        }
        assert_eq!(self.shop_focus().focused_id().as_deref(), Some(id));
    }

    /// How far the ware under the focus has filled with the merchant's gold.
    fn ware_fill(&mut self) -> Val {
        let focused = self.shop_focus().index;
        let world = self.app.world_mut();
        world
            .query::<(&ShopWareFill, &Node)>()
            .iter(world)
            .find(|(fill, _)| fill.0 == focused)
            .map(|(_, node)| node.width)
            .expect("the ware under the focus has its gold")
    }

    /// Holds Interact on the ware under the focus for `seconds`, then lets
    /// go: long enough buys it, a tap does not.
    fn hold_interact(&mut self, seconds: f32) {
        self.key(KeyCode::KeyE, ButtonState::Pressed);
        self.run_seconds(seconds);
        self.key(KeyCode::KeyE, ButtonState::Released);
        self.app.update();
    }

    /// The words the shop has on screen.
    fn shop_words(&mut self) -> Vec<String> {
        let world = self.app.world_mut();
        world
            .query::<&Text>()
            .iter(world)
            .map(|text| text.0.clone())
            .collect()
    }
}

/// Whether the merchant is drawn mirrored, looking right.
fn merchant_looks_right(game: &mut HeadlessGame) -> bool {
    let world = game.app.world_mut();
    let merchants = world
        .query::<(&Device, &Children)>()
        .iter(world)
        .filter(|(device, _)| device.config.kind == DeviceKind::Merchant)
        .flat_map(|(_, children)| children.iter().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    merchants
        .into_iter()
        .filter_map(|child| world.get::<Sprite>(child))
        .any(|sprite| sprite.flip_x)
}

#[test]
fn the_merchant_turns_to_look_at_the_hero() {
    let mut game = HeadlessGame::new();
    game.stand_the_merchant_in_the_hub();
    game.begin_run();
    for (side, looks_right) in [(-3.0, false), (3.0, true), (-2.0, false)] {
        let world = game.app.world_mut();
        for (mut transform, mut body) in world
            .query::<(&mut Transform, &mut PlayerBody)>()
            .iter_mut(world)
        {
            transform.translation.x = (MERCHANT_AT.x_h + side) * H_WORLD_UNITS;
            body.velocity = Vec2::ZERO;
        }
        game.run_seconds(0.1);
        assert_eq!(
            merchant_looks_right(&mut game),
            looks_right,
            "the hero {side} H to the merchant's side"
        );
    }
}

#[test]
fn the_merchant_sells_a_technique_that_every_later_run_holds() {
    let mut game = HeadlessGame::new();
    game.stand_the_merchant_in_the_hub();
    game.begin_run();
    assert_eq!(game.session().room_id, RoomConfig::HUB_ID);
    // Shards in hand, and nothing bought yet.
    game.app
        .world_mut()
        .resource_mut::<PlayerSave>()
        .slot_mut()
        .shards = 20;
    game.step_up_to_the_merchant();

    // Interact opens the one list, every category in it, on its first ware.
    game.tap(KeyCode::KeyE);
    game.run_seconds(0.1);
    assert_eq!(game.screen(), GameScreen::Shop);
    let wares = game.shop_focus().wares.clone();
    for id in [
        "grab",
        "max_health",
        "dust_unit",
        "reroll",
        "afterlife",
        "critical_hits",
    ] {
        assert!(wares.contains(&String::from(id)), "{id} is on sale");
    }
    let words = game.shop_words();
    for category in &game.data().gameplay.shop.categories {
        assert!(
            words.contains(&category.name),
            "{} heads its wares",
            category.name
        );
    }
    // How many levels a ware has left is never told.
    let names = {
        let world = game.app.world_mut();
        world
            .query::<(&ShopWords, &Text)>()
            .iter(world)
            .filter(|(words, _)| matches!(words, ShopWords::Name(_) | ShopWords::Price(_)))
            .map(|(_, text)| text.0.clone())
            .collect::<Vec<_>>()
    };
    assert!(
        names.iter().all(|name| !name.contains('/')),
        "no count of levels: {names:?}"
    );
    // Each upgrade, by the technique it builds on.
    let upgrades = game
        .data()
        .bonuses
        .bonuses
        .iter()
        .filter_map(|bonus| Some((bonus.id.clone(), bonus.requires.first()?.clone())))
        .collect::<std::collections::HashMap<_, _>>();
    let upgrade_of = |id: &String| upgrades.get(id);
    assert!(
        wares.iter().all(|id| upgrade_of(id).is_none()),
        "no upgrade before its technique is owned: {wares:?}"
    );
    let world = game.app.world_mut();
    assert_eq!(
        world.query::<&ShopWare>().iter(world).count(),
        wares.len(),
        "every ware is laid out"
    );

    // The list says how a ware is bought.
    assert!(
        game.shop_words()
            .iter()
            .any(|word| word.starts_with("HOLD ") && word.ends_with(" TO BUY")),
        "the hint names the key"
    );

    // A tap buys nothing: the shard is too dearly won to go on a click.
    let bought = wares.first().cloned().expect("a technique on sale");
    let price = |game: &HeadlessGame, id: &str| {
        game.data()
            .gameplay
            .shop
            .ware(id)
            .and_then(|ware| ware.prices.first().copied())
            .expect("a price")
    };
    game.tap(KeyCode::KeyE);
    game.run_seconds(0.1);
    assert_eq!(game.save().slot().shards, 20, "a tap pays nothing");
    assert!(game.save().slot().bought.is_empty());
    // Letting go partway through pays nothing either, and the gold drains.
    game.key(KeyCode::KeyE, ButtonState::Pressed);
    game.run_seconds(0.3);
    let poured = game.ware_fill();
    assert!(
        matches!(poured, Val::Percent(along) if (10.0..100.0).contains(&along)),
        "the ware fills while it is held: {poured:?}"
    );
    game.key(KeyCode::KeyE, ButtonState::Released);
    game.app.update();
    assert_eq!(game.ware_fill(), percent(0), "and drains on letting go");
    assert_eq!(game.save().slot().shards, 20, "half a hold pays nothing");
    assert!(game.save().slot().bought.is_empty());
    // Interact held on it buys what the focus stands on, and the shards are
    // paid.
    game.hold_interact(0.8);
    game.run_seconds(0.1);
    let left = 20 - price(&game, &bought);
    let slot = game.save().slot();
    assert_eq!(slot.shards, left, "its price paid");
    assert!(slot.bought.contains(&bought));
    assert!(game.shop_words().contains(&String::from("OWNED")));
    // It keeps its place, and the focus with it; its upgrade now shows.
    let list = game.shop_focus().wares.clone();
    assert_eq!(list.first(), Some(&bought));
    assert_eq!(game.shop_focus().index, 0);
    let upgrade = list
        .iter()
        .find(|id| upgrade_of(id) == Some(&bought))
        .cloned()
        .expect("the owned technique's upgrade is on sale");
    // Walked down to, and held, it is bought with more of the shards.
    game.walk_the_focus_to(&upgrade);
    game.hold_interact(0.8);
    game.run_seconds(0.1);
    let slot = game.save().slot();
    assert!(slot.bought.contains(&upgrade), "the upgrade is sold");
    assert_eq!(slot.shards, left - price(&game, &upgrade));

    // The run about to leave the Hub holds it at once.
    assert!(game.session().has_bonus(&bought));
    game.tap(KeyCode::Escape);
    game.run_seconds(0.1);
    assert_eq!(game.screen(), GameScreen::Playing);

    // So does every run that follows.
    game.enter_the_rift();
    game.drift_on();
    game.wait_for_screen(GameScreen::Playing, 10.0);
    game.tap(KeyCode::Escape);
    game.press_menu(MenuAction::GiveUp);
    game.press_menu(MenuAction::ConfirmLeave);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert!(
        game.session().has_bonus(&bought),
        "the technique bought is held by the runs that follow"
    );
}

#[test]
fn a_weapon_bought_joins_the_ones_the_hub_turns_through_at_once() {
    let mut game = HeadlessGame::new();
    game.stand_the_merchant_in_the_hub();
    game.begin_run();
    let price = {
        let ware = game.data().gameplay.shop.ware("axe").expect("on sale");
        *ware.prices.first().expect("a price")
    };
    game.app
        .world_mut()
        .resource_mut::<PlayerSave>()
        .slot_mut()
        .shards = price;
    game.step_up_to_the_merchant();
    game.tap(KeyCode::KeyE);
    game.run_seconds(0.1);
    let wares = &game.shop_focus().wares;
    assert!(
        !wares.iter().any(|id| id == "hands" || id == "sword"),
        "what every game starts with is not sold: {wares:?}"
    );
    game.walk_the_focus_to("axe");
    game.hold_interact(0.8);
    game.run_seconds(0.1);
    assert_eq!(game.save().slot().shards, 0, "its price paid");
    assert!(game.shop_words().contains(&String::from("OWNED")));
    game.tap(KeyCode::Escape);
    game.run_seconds(0.1);

    let mut turned = Vec::new();
    for _ in 0..3 {
        game.tap(KeyCode::KeyO);
        turned.push(game.session().held_weapon(game.data()).to_string());
    }
    assert_eq!(turned, ["sword", "axe", "hands"]);
}

#[test]
fn the_merchants_list_scrolls_to_keep_the_focus_in_sight() {
    let mut game = HeadlessGame::new();
    game.stand_the_merchant_in_the_hub();
    game.begin_run();
    {
        let mut save = game.app.world_mut().resource_mut::<PlayerSave>();
        let slot = save.slot_mut();
        slot.shards = 1;
        // Every technique held, so their upgrades lengthen the list past
        // the merchant's window.
        slot.bought = ["grab", "pounce", "dash_strike", "double_jump"]
            .map(String::from)
            .into();
    }
    game.step_up_to_the_merchant();
    game.tap(KeyCode::KeyE);
    game.run_seconds(0.1);
    let scrolled = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query_filtered::<&ScrollPosition, With<ShopList>>()
            .single(world)
            .expect("the list scrolls")
            .y
    };
    assert_eq!(scrolled(&mut game), 0.0, "it opens at its top");
    // Up from the first ware wraps to the last, out of sight below.
    game.tap(KeyCode::ArrowUp);
    game.run_seconds(0.2);
    assert_eq!(
        game.shop_focus().index,
        game.shop_focus().wares.len() - 1,
        "on the last ware"
    );
    assert!(scrolled(&mut game) > 0.0, "the list scrolled down to it");
    // And back down past it to the first, at the top again.
    game.tap(KeyCode::ArrowDown);
    game.run_seconds(0.2);
    assert_eq!(scrolled(&mut game), 0.0, "back at its top");
}

#[test]
fn the_merchant_sells_dust_orbs_rerolls_afterlives_and_health_for_the_runs_that_follow() {
    let mut game = HeadlessGame::new();
    game.stand_the_merchant_in_the_hub();
    game.begin_run();
    let data = game.data();
    let start = data.gameplay.dust.units.start;
    let max_health = data.gameplay.player.max_health;
    assert_eq!(game.session().dust_units, start, "a run starts on one unit");
    assert_eq!(
        game.session().rerolls,
        0,
        "and no reroll before one is bought"
    );
    assert_eq!(game.session().afterlives, 0);
    assert!(!game.session().critical_hits, "nor critical hits");
    game.app
        .world_mut()
        .resource_mut::<PlayerSave>()
        .slot_mut()
        .shards = 100;
    game.step_up_to_the_merchant();
    game.tap(KeyCode::KeyE);
    game.run_seconds(0.1);
    for id in [
        "dust_unit",
        "reroll",
        "afterlife",
        "max_health",
        "critical_hits",
    ] {
        let before = game.save().slot().shards;
        game.walk_the_focus_to(id);
        game.hold_interact(0.8);
        game.run_seconds(0.1);
        let price = game
            .data()
            .gameplay
            .shop
            .ware(id)
            .and_then(|ware| ware.prices.first().copied())
            .expect("a price");
        assert_eq!(game.save().slot().supply_level(id), 1, "{id} is bought");
        assert_eq!(game.save().slot().shards, before - price, "for shards");
    }
    // Critical hits are bought once.
    game.walk_the_focus_to("critical_hits");
    game.hold_interact(0.8);
    game.run_seconds(0.1);
    assert_eq!(game.save().slot().supply_level("critical_hits"), 1);

    // The next run holds them all.
    game.tap(KeyCode::Escape);
    game.run_seconds(0.1);
    game.enter_the_rift();
    game.drift_on();
    game.wait_for_screen(GameScreen::Playing, 10.0);
    game.tap(KeyCode::Escape);
    game.press_menu(MenuAction::GiveUp);
    game.press_menu(MenuAction::ConfirmLeave);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    let session = game.session();
    assert_eq!(session.dust_units, start + 1);
    assert_eq!(session.rerolls, 1);
    assert_eq!(session.afterlives, 1);
    assert!(session.critical_hits);
    assert!((session.max_health - (max_health + 10.0)).abs() < 0.01);
}

#[test]
fn an_afterlife_brings_the_hero_back_from_a_blow_that_would_end_the_run() {
    let mut game = HeadlessGame::new();
    game.start_run();
    game.app.world_mut().resource_mut::<RunSession>().afterlives = 1;
    game.run_seconds(0.2);
    // Its icon and count stand at the bottom left while one is held.
    let counted = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<(&crate::game::interface::HeldCount, &Text)>()
            .iter(world)
            .find(|(count, _)| count.0 == crate::game::interface::Held::Afterlives)
            .map(|(_, text)| text.0.clone())
    };
    assert_eq!(counted(&mut game).as_deref(), Some("1"));
    let max = game.session().max_health;
    game.hit_player(max * 4.0);
    game.run_seconds(0.1);
    let restore = game.data().gameplay.afterlife.restore;
    assert!(
        (game.session().health - max * restore).abs() < 0.01,
        "back with {restore} of the health, not {}",
        game.session().health
    );
    assert_eq!(game.session().afterlives, 0, "the afterlife is spent");
    let dying = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<&PlayerBody>()
            .single(world)
            .expect("one player")
            .dying_s
            .is_some()
    };
    assert!(!dying(&mut game), "the run goes on");
    assert_eq!(counted(&mut game).as_deref(), Some("0"));
    // Once nothing guards the hero any more, the next such blow ends it.
    game.run_seconds(game.data().gameplay.afterlife.invulnerable_s + 0.5);
    game.hit_player(max * 4.0);
    game.run_seconds(0.1);
    assert!(dying(&mut game), "with none left, the run ends");
}
