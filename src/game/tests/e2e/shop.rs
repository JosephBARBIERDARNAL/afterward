use super::*;
use crate::{
    data::{DeviceConfig, DeviceKind, Placement, SpawnPosition},
    game::shop::{ShopFocus, ShopWare},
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

#[test]
fn the_merchant_sells_a_technique_that_every_later_run_holds() {
    let mut game = HeadlessGame::new();
    game.stand_the_merchant_in_the_hub();
    game.begin_run();
    assert_eq!(game.session().room_id, RoomConfig::HUB_ID);
    // Two chapters cleared, so two cells were paid and no upgrade is sold yet.
    {
        let mut save = game.app.world_mut().resource_mut::<PlayerSave>();
        let slot = save.slot_mut();
        slot.cells = 2;
        slot.chapters_cleared.extend([1, 2]);
    }
    game.step_up_to_the_merchant();

    // Interact opens the shelves on the first one, which holds nothing yet.
    game.tap(KeyCode::KeyE);
    game.run_seconds(0.1);
    assert_eq!(game.screen(), GameScreen::Shop);
    assert_eq!(game.shop_focus().tab, 0);
    assert!(game.shop_focus().wares.is_empty(), "nothing on that shelf");
    let empty = game.data().gameplay.shop.empty.clone();
    assert!(game.shop_words().contains(&empty));

    // Right walks to the techniques, each with its upgrade under it.
    game.tap(KeyCode::ArrowRight);
    game.run_seconds(0.1);
    assert_eq!(game.shop_focus().tab, 1);
    let wares = game.shop_focus().wares.clone();
    assert!(wares.contains(&String::from("grab")));
    let place = |id: &str| wares.iter().position(|ware| ware == id);
    assert!(
        place("grab") < place("double_grab"),
        "an upgrade stands under the technique it builds on: {wares:?}"
    );
    let world = game.app.world_mut();
    assert_eq!(
        world.query::<&ShopWare>().iter(world).count(),
        wares.len(),
        "every ware is laid out"
    );

    // An upgrade is not sold until the game has been played further, and
    // says so in place of its price.
    let locked = game.data().gameplay.shop.locked.clone();
    assert!(game.shop_words().contains(&locked));

    // Interact buys what the focus stands on, and the cells are paid.
    let bought = wares.first().cloned().expect("a technique on sale");
    game.tap(KeyCode::KeyE);
    game.run_seconds(0.1);
    let slot = game.save().slot();
    assert_eq!(slot.cells, 1, "one cell paid");
    assert!(slot.bought.contains(&bought));
    assert!(game.shop_words().contains(&String::from("BOUGHT")));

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
    game.tap(KeyCode::KeyM);
    game.tap(KeyCode::KeyM);
    assert_eq!(game.screen(), GameScreen::MainMenu);
    game.begin_run();
    assert!(
        game.session().has_bonus(&bought),
        "the technique bought is held by the runs that follow"
    );
}
