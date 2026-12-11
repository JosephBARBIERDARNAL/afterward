use super::*;
use crate::{
    data::{DeviceConfig, DeviceKind, Placement, SpawnPosition},
    game::{
        devices::Device,
        shop::{ShopFocus, ShopWare, ShopWareFill},
    },
};

/// Where this scenario stands the merchant, whatever the Hub's authored
/// layout.
const MERCHANT_AT: SpawnPosition = SpawnPosition { x_h: 8.0, y_h: 2.0 };

impl HeadlessGame {
    /// Stands one merchant in the Hub, and no other device, before the room
    /// is laid out.
    fn stand_the_merchant_in_the_hub(&mut self) {
        if let Some(hub) = self
            .app
            .world_mut()
            .resource_mut::<GameData>()
            .rooms
            .get_mut(&RoomConfig::HUB_ID)
        {
            hub.devices = vec![DeviceConfig {
                label: None,
                position_h: MERCHANT_AT,
                kind: DeviceKind::Merchant,
                placement: Placement::default(),
            }];
        }
    }

    /// Puts the hero in front of the merchant.
    fn step_up_to_the_merchant(&mut self) {
        let at = MERCHANT_AT;
        let world = self.app.world_mut();
        for (mut transform, mut body) in world
            .query::<(&mut Transform, &mut PlayerBody)>()
            .iter_mut(world)
        {
            transform.translation.x = at.x_h * H_WORLD_UNITS;
            transform.translation.y = (at.y_h + 0.5) * H_WORLD_UNITS;
            body.velocity = Vec2::ZERO;
            body.grounded = true;
        }
        self.run_seconds(0.1);
    }

    fn shop_focus(&self) -> &ShopFocus {
        self.app.world().resource::<ShopFocus>()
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
    // Two techniques' worth of shards in hand, and nothing bought yet.
    game.app
        .world_mut()
        .resource_mut::<PlayerSave>()
        .slot_mut()
        .shards = 10;
    game.step_up_to_the_merchant();

    // Interact opens the shelves on the first one, the supplies.
    game.tap(KeyCode::KeyE);
    game.run_seconds(0.1);
    assert_eq!(game.screen(), GameScreen::Shop);
    assert_eq!(game.shop_focus().tab, 0);
    assert!(
        game.shop_focus().wares.contains(&String::from("dust_unit")),
        "the supplies stand on the first shelf"
    );

    // Right walks to the techniques, without an upgrade while none of them
    // is owned.
    game.tap(KeyCode::ArrowRight);
    game.run_seconds(0.1);
    assert_eq!(game.shop_focus().tab, 1);
    let wares = game.shop_focus().wares.clone();
    assert!(wares.contains(&String::from("grab")));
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

    // The shelf says how a ware is bought.
    assert!(
        game.shop_words()
            .iter()
            .any(|word| word.starts_with("HOLD ") && word.ends_with(" TO BUY")),
        "the hint names the key"
    );

    // A tap buys nothing: the shard is too dearly won to go on a click.
    let bought = wares.first().cloned().expect("a technique on sale");
    game.tap(KeyCode::KeyE);
    game.run_seconds(0.1);
    assert_eq!(game.save().slot().shards, 10, "a tap pays nothing");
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
    assert_eq!(game.save().slot().shards, 10, "half a hold pays nothing");
    assert!(game.save().slot().bought.is_empty());
    // Interact held on it buys what the focus stands on, and the shards are
    // paid.
    game.hold_interact(0.8);
    game.run_seconds(0.1);
    let slot = game.save().slot();
    assert_eq!(slot.shards, 5, "its price paid");
    assert!(slot.bought.contains(&bought));
    assert!(game.shop_words().contains(&String::from("OWNED")));
    // What is owned goes to the end of the shelf, and the focus stays where
    // it was, on the next ware.
    let shelf = game.shop_focus().wares.clone();
    assert_eq!(shelf.last(), Some(&bought), "owned goes last: {shelf:?}");
    assert_eq!(shelf.first(), wares.get(1));
    assert_eq!(game.shop_focus().index, 0);
    // Its upgrade now shows, after the techniques still on sale, alone.
    let on_shelf = shelf
        .iter()
        .filter_map(|id| upgrade_of(id).map(|of| (id, of)))
        .collect::<Vec<_>>();
    assert!(
        matches!(on_shelf.as_slice(), [(id, of)] if **of == bought && shelf.get(shelf.len() - 2) == Some(*id)),
        "the owned technique's upgrade, before the owned: {shelf:?}"
    );
    // It is on sale at once: Up twice wraps past the owned technique to it,
    // and Interact held on it buys it with the last shards.
    let upgrade = shelf.get(shelf.len() - 2).cloned().expect("the upgrade");
    game.tap(KeyCode::ArrowUp);
    game.tap(KeyCode::ArrowUp);
    game.run_seconds(0.1);
    game.hold_interact(0.8);
    game.run_seconds(0.1);
    let slot = game.save().slot();
    assert!(slot.bought.contains(&upgrade), "the upgrade is sold");
    assert_eq!(slot.shards, 0);

    // The run being played is not given it: what is bought is held from the
    // next run on.
    assert!(!game.session().has_bonus(&bought));
    game.tap(KeyCode::Escape);
    game.run_seconds(0.1);
    assert_eq!(game.screen(), GameScreen::Playing);

    // The next run opens holding it.
    game.put_on_the_mask();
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
fn the_merchant_turns_dust_orbs_into_a_unit_of_dust_every_later_run_holds() {
    let mut game = HeadlessGame::new();
    game.stand_the_merchant_in_the_hub();
    game.begin_run();
    let start = game.data().gameplay.dust.units.start;
    assert_eq!(game.session().dust_units, start, "a run starts on one unit");
    game.app
        .world_mut()
        .resource_mut::<PlayerSave>()
        .slot_mut()
        .dust_orbs = 3;
    game.step_up_to_the_merchant();
    game.tap(KeyCode::KeyE);
    game.run_seconds(0.1);
    assert_eq!(game.shop_focus().tab, 0);
    assert_eq!(
        game.shop_focus().wares.first(),
        Some(&String::from("dust_unit")),
        "the Dust Unit stands first on the supplies"
    );
    game.hold_interact(0.8);
    game.run_seconds(0.1);
    let slot = game.save().slot();
    let price = game
        .data()
        .gameplay
        .shop
        .supplies
        .first()
        .and_then(|supply| supply.prices.first())
        .copied()
        .expect("the Dust Unit has a price");
    assert_eq!(slot.supply_level("dust_unit"), 1);
    assert_eq!(slot.dust_orbs, 3 - price, "its orbs are paid");
    // The next one costs more than is left: nothing more is bought.
    game.hold_interact(0.8);
    game.run_seconds(0.1);
    assert_eq!(game.save().slot().supply_level("dust_unit"), 1);
    assert!(
        game.shop_words()
            .iter()
            .any(|word| word.starts_with("DUST UNIT 1/"))
    );

    // The next run holds one more unit.
    game.tap(KeyCode::Escape);
    game.run_seconds(0.1);
    game.put_on_the_mask();
    game.drift_on();
    game.wait_for_screen(GameScreen::Playing, 10.0);
    game.tap(KeyCode::Escape);
    game.press_menu(MenuAction::GiveUp);
    game.press_menu(MenuAction::ConfirmLeave);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().dust_units, start + 1);
}
