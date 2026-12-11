//! The Hub's merchant and their shelves (`GameScreen::Shop`): Interact on
//! the merchant opens them over the paused Hub, the room still in sight
//! behind, darkened, and Interact on a ware already under the focus buys it.
//!
//! What is bought is the saved game's, not the run's: a technique bought
//! here is held by every run that follows
//! (`RunSession::grant_bought_bonuses`), and a supply's levels pay every run
//! that follows (`screens::reset_run`). They are paid for in shards and dust
//! orbs, which every boss drops (`boss_drops.rs`).
//!
//! The shelves are tabs, walked with Left and Right: the first holds the
//! supplies, a level at a time, the second the techniques, then their
//! upgrades, and last what is already owned. An upgrade shows, and is sold,
//! once the technique it builds on is owned.
//!
//! Nothing is bought by a click: shards are too dearly won for that. Interact
//! is held down on a ware for [`HOLD_TO_BUY_S`], and while it is held the
//! ware fills with the merchant's gold from its left edge, its frame warming
//! to the same gold as it goes; letting go before the fill reaches the end
//! empties it again and buys nothing. A hint under the shelf says so.

use super::*;
use crate::{
    data::{Currency, DeviceKind},
    game::{
        bonus_text::Description,
        devices::Device,
        dialogue::Talk,
        ui_motion::{FocusBlend, mix},
        ui_style::{
            ACCENT, BODY_PX, BORDER, CAPTION_PX, HEADING_PX, PanelFrames, TEXT, TEXT_MUTED,
            focus_ring, load_pixel_art, overlay_root, panel_node,
        },
    },
};
use bevy::text::FontSize;

const DESCRIPTION_FONT_PX: f32 = BODY_PX;
const WARE_FONT_PX: f32 = HEADING_PX - 2.0;
/// The line marking the ware the focus stands on, as in a list, and how far
/// its name steps aside.
const WARE_MARK_PX: f32 = 16.0;
const WARE_SHIFT_PX: f32 = 4.0;
/// The shard, drawn at twice its pixels beside a count of them.
const SHARD_IMAGE: &str = "ui/shard.png";
const SHARD_SCALE: f32 = 2.0;
/// The panel's size, the same whatever shelf is on show so it never moves
/// between them: tall enough for every technique and upgrade at once, and
/// narrow enough to stay clear of the glossary's column at the bottom right.
const PANEL_WIDTH_PX: f32 = 860.0;
const PANEL_HEIGHT_PX: f32 = 780.0;

/// The dust orb, drawn at its own pixels beside a count of them.
const ORB_IMAGE: &str = "pickups/dust_orb.png";
const ORB_PX: f32 = 24.0;

/// The icon of what the merchant is paid in, beside a count of it.
fn currency_icon(asset_server: &AssetServer, currency: Currency) -> impl Bundle {
    let (image, width, height) = match currency {
        Currency::Shards => (SHARD_IMAGE, 9.0 * SHARD_SCALE, 13.0 * SHARD_SCALE),
        Currency::DustOrbs => (ORB_IMAGE, ORB_PX, ORB_PX),
    };
    (
        Node {
            width: px(width),
            height: px(height),
            ..default()
        },
        ImageNode::new(load_pixel_art(asset_server, image)),
        Pickable::IGNORE,
    )
}

/// How long Interact is held on a ware before it is bought.
const HOLD_TO_BUY_S: f32 = 0.6;
/// How much of its own gold a ware has filled with when the hold is full.
const HOLD_FILL_ALPHA: f32 = 0.35;

/// A ware being bought: shards leave the saved game only once the press has
/// been held [`HOLD_TO_BUY_S`] on one and the same ware.
#[derive(Resource, Default)]
pub(super) struct ShopPurchase {
    /// The ware being held, by its id, so walking to another starts over.
    held: Option<String>,
    held_s: f32,
    /// The ware the pointer is pressed on, by its place on the shelf: the
    /// mouse holds a ware down the way Interact does.
    pressed_on: Option<usize>,
}

impl ShopPurchase {
    /// How far the hold has come on the ware at `index` of `focus`, 0 to 1;
    /// 0 for every other ware.
    fn filled(&self, focus: &ShopFocus, index: usize) -> f32 {
        if index != focus.index || self.held.is_none() || self.held != focus.focused_id() {
            return 0.0;
        }
        (self.held_s / HOLD_TO_BUY_S).clamp(0.0, 1.0)
    }

    /// Lets go of whatever was being held.
    fn let_go(&mut self) {
        self.held = None;
        self.held_s = 0.0;
    }
}

/// Which shelf is on show, and which of its wares the focus stands on.
#[derive(Resource, Default)]
pub(super) struct ShopFocus {
    pub(super) tab: usize,
    /// The ids of what the shelf on show holds, in the order they stand.
    pub(super) wares: Vec<String>,
    pub(super) index: usize,
}

impl ShopFocus {
    /// The id of the ware the focus stands on.
    pub(super) fn focused_id(&self) -> Option<String> {
        self.wares.get(self.index).cloned()
    }
}

/// What the merchant sells on the techniques shelf: every technique, then
/// the upgrades of those owned, and last whatever of them is already owned.
fn techniques_on_sale(data: &GameData, save: &PlayerSave) -> Vec<String> {
    let bought = &save.slot().bought;
    let mut wares = data
        .bonuses
        .bonuses
        .iter()
        .filter(|bonus| {
            bonus.path == BonusPath::Technique
                && bonus.requires.iter().all(|id| bought.contains(id))
        })
        .collect::<Vec<_>>();
    // A stable sort keeps the order the YAML gives within each group.
    wares.sort_by_key(|bonus| (bought.contains(&bonus.id), !bonus.requires.is_empty()));
    wares.into_iter().map(|bonus| bonus.id.clone()).collect()
}

/// What a ware costs and whether it may be bought.
#[derive(Clone, Copy, PartialEq, Eq)]
enum WareState {
    /// A technique already held.
    Bought,
    /// A supply bought to its last level.
    SoldOut,
    /// On sale for `price` of `currency`, and whether what is in hand
    /// covers it.
    OnSale {
        price: u32,
        currency: Currency,
        affordable: bool,
    },
}

/// A ware as the shelf shows it: a technique, or a supply at its next level.
struct Ware {
    name: String,
    description: String,
    /// The bonus it is, which its description does not explain again.
    except: Option<String>,
    state: WareState,
}

impl Ware {
    /// The ware `id` stands for, with what the saved game has bought of it.
    fn of(data: &GameData, save: &PlayerSave, id: &str) -> Option<Self> {
        let slot = save.slot();
        let in_hand = |currency| match currency {
            Currency::Shards => slot.shards,
            Currency::DustOrbs => slot.dust_orbs,
        };
        if let Some(supply) = data.gameplay.shop.supplies.iter().find(|s| s.id == id) {
            let level = slot.supply_level(id);
            let most = supply.prices.len();
            let state =
                supply
                    .prices
                    .get(usize::from(level))
                    .map_or(WareState::SoldOut, |&price| WareState::OnSale {
                        price,
                        currency: supply.currency,
                        affordable: in_hand(supply.currency) >= price,
                    });
            return Some(Self {
                name: format!("{} {level}/{most}", supply.name),
                description: supply.description.clone(),
                except: None,
                state,
            });
        }
        let bonus = data.bonuses.bonus(id)?;
        let price = data.gameplay.shop.technique_price;
        Some(Self {
            name: bonus.name.clone(),
            description: bonus
                .rarities
                .keys()
                .next()
                .map(|rarity| bonus.describe(*rarity))
                .unwrap_or_default(),
            except: Some(bonus.id.clone()),
            state: if slot.bought.contains(&bonus.id) {
                WareState::Bought
            } else {
                WareState::OnSale {
                    price,
                    currency: Currency::Shards,
                    affordable: slot.shards >= price,
                }
            },
        })
    }
}

#[derive(Component)]
pub(super) struct ShopRoot;

/// Where the wares of the shelf on show are laid, afresh each time a shelf
/// opens.
#[derive(Component)]
pub(super) struct ShopShelf;

/// One shelf's tab, by its place in `shop.tabs`.
#[derive(Component)]
pub(super) struct ShopTab(pub(super) usize);

/// One ware on the shelf, by its place in `ShopFocus::wares`.
#[derive(Component)]
#[require(Outline)]
pub(super) struct ShopWare(pub(super) usize);

/// A word the shop writes afresh each frame, and what it says. They are one
/// component so that one query writes them all and none can conflict with
/// another over `Text`.
#[derive(Component, Clone, Copy)]
pub(super) enum ShopWords {
    /// The shards and the dust orbs in hand, at the end of the tabs' row.
    Shards,
    Orbs,
    /// A shelf's name, by its place in `shop.tabs`.
    Tab(usize),
    /// A ware's name, and its price or what stands in its place.
    Name(usize),
    Price(usize),
    /// The line under the shelf saying how a ware is bought.
    Hint,
}

/// The gold filling a ware from its left edge while it is held down, by its
/// place in `ShopFocus::wares`.
#[derive(Component)]
pub(super) struct ShopWareFill(pub(super) usize);

/// The icon before a ware's price, by its place in `ShopFocus::wares`, and
/// which currency it shows: shown only while the ware is on sale for that.
#[derive(Component)]
pub(super) struct ShopPriceIcon(usize, Currency);

/// The line marking a ware, by its place on the shelf.
#[derive(Component)]
pub(super) struct WareMark(pub(super) usize);

/// The description of the ware under the focus.
#[derive(Component)]
pub(super) struct ShopDescription;

pub(super) fn spawn_the_shop(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    frames: Res<PanelFrames>,
) {
    commands
        .spawn((overlay_root(), ShopRoot))
        .with_children(|root| {
            root.spawn(panel_node(Node {
                width: px(PANEL_WIDTH_PX),
                height: px(PANEL_HEIGHT_PX),
                flex_direction: FlexDirection::Column,
                row_gap: px(14),
                ..default()
            }))
            .with_children(|panel| {
                panel.spawn(frames.frame(false));
                // The shelves' tabs, with what is in hand at the right of
                // the same row.
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(8),
                        ..default()
                    })
                    .with_children(|row| {
                        for index in 0..2 {
                            row.spawn((
                                Node {
                                    padding: UiRect::axes(px(14), px(7)),
                                    border: UiRect::bottom(px(2)),
                                    ..default()
                                },
                                BorderColor::all(BORDER),
                                ShopTab(index),
                            ))
                            .with_child((
                                Text::default(),
                                TextFont {
                                    font_size: FontSize::Px(BODY_PX),
                                    ..default()
                                },
                                TextColor(TEXT_MUTED),
                                FontRole::Display,
                                ShopWords::Tab(index),
                                Pickable::IGNORE,
                            ));
                        }
                        row.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: px(8),
                            margin: UiRect::left(Val::Auto),
                            ..default()
                        })
                        .with_children(|in_hand| {
                            for (currency, words) in [
                                (Currency::Shards, ShopWords::Shards),
                                (Currency::DustOrbs, ShopWords::Orbs),
                            ] {
                                in_hand.spawn(currency_icon(&asset_server, currency));
                                in_hand.spawn((
                                    Text::default(),
                                    TextFont {
                                        font_size: FontSize::Px(HEADING_PX),
                                        ..default()
                                    },
                                    TextColor(TEXT),
                                    words,
                                    Pickable::IGNORE,
                                ));
                            }
                        });
                    });
                panel.spawn((
                    Node {
                        // The shelf takes what the panel leaves, so its wares
                        // hang from the top and what follows stays put.
                        flex_grow: 1.0,
                        flex_direction: FlexDirection::Column,
                        row_gap: px(6),
                        ..default()
                    },
                    ShopShelf,
                ));
                // How a ware is bought, said plainly under the shelf.
                panel.spawn((
                    Text::default(),
                    TextFont {
                        font_size: FontSize::Px(CAPTION_PX),
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                    FontRole::Italic,
                    ShopWords::Hint,
                    Pickable::IGNORE,
                ));
                panel
                    .spawn((
                        Node {
                            min_height: px(96),
                            flex_direction: FlexDirection::Column,
                            row_gap: px(4),
                            padding: UiRect::top(px(10)),
                            border: UiRect::top(px(1)),
                            ..default()
                        },
                        BorderColor::all(BORDER),
                        Pickable::IGNORE,
                    ))
                    .with_child((
                        Pickable::IGNORE,
                        Description {
                            font_px: DESCRIPTION_FONT_PX,
                            ..default()
                        },
                        ShopDescription,
                    ));
            });
        });
}

/// Interact on the merchant opens their shelves, once the hero has brought
/// something back to trade; until then the merchant says so.
pub(super) fn open_the_shop_at_the_merchant(
    (keys, controls, in_reach): (
        Res<ButtonInput<KeyCode>>,
        Res<ControlBindings>,
        Res<InReach>,
    ),
    (data, save): (Res<GameData>, Res<PlayerSave>),
    devices: Query<&Device>,
    mut talk: ResMut<Talk>,
    mut focus: ResMut<ShopFocus>,
    mut sounds: ResMut<SoundQueue>,
    mut next_screen: ResMut<NextState<GameScreen>>,
) {
    if !controls.just_pressed(GameAction::Interact, &keys) {
        return;
    }
    let Some(entity) = in_reach.0 else {
        return;
    };
    if !devices
        .get(entity)
        .is_ok_and(|device| device.config.kind == DeviceKind::Merchant)
    {
        return;
    }
    // The merchant began talking as the hero came near, this very frame.
    if talk.said.is_some() {
        return;
    }
    if !save.slot().brought_back() {
        talk.begin(&data, &data.dialogue.merchant.empty_handed, None);
        next_screen.set(GameScreen::Dialogue);
        return;
    }
    focus.index = 0;
    next_screen.set(GameScreen::Shop);
    sounds.push(SoundCue::UiConfirm);
}

/// Lays the wares of the shelf on show out, afresh.
pub(super) fn open_the_shelf(
    mut commands: Commands,
    (data, save, asset_server): (Res<GameData>, Res<PlayerSave>, Res<AssetServer>),
    mut focus: ResMut<ShopFocus>,
    mut purchase: ResMut<ShopPurchase>,
    shelves: Query<Entity, With<ShopShelf>>,
) {
    *purchase = ShopPurchase::default();
    focus.wares = match focus.tab {
        1 => techniques_on_sale(&data, &save),
        // The first shelf holds the supplies, in the order the YAML gives.
        _ => data
            .gameplay
            .shop
            .supplies
            .iter()
            .map(|supply| supply.id.clone())
            .collect(),
    };
    focus.index = focus.index.min(focus.wares.len().saturating_sub(1));
    let Ok(shelf) = shelves.single() else {
        return;
    };
    commands.entity(shelf).despawn_children();
    commands.entity(shelf).with_children(|shelf| {
        if focus.wares.is_empty() {
            shelf.spawn((
                Text::new(data.gameplay.shop.empty.clone()),
                TextFont {
                    font_size: FontSize::Px(16.0),
                    ..default()
                },
                TextColor(TEXT_MUTED),
            ));
        }
        for index in 0..focus.wares.len() {
            shelf
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(12),
                        min_height: px(40),
                        padding: UiRect::right(px(8)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    BorderColor::all(Color::NONE),
                    ShopWare(index),
                    FocusBlend::default(),
                ))
                .with_children(|ware| {
                    // Under the words: the gold the hold pours in from the
                    // left edge.
                    ware.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0),
                            top: px(0),
                            bottom: px(0),
                            width: percent(0),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        ShopWareFill(index),
                        Pickable::IGNORE,
                    ));
                    ware.spawn((
                        Node {
                            width: px(0),
                            height: px(2),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        BackgroundColor(ACCENT),
                        WareMark(index),
                        Pickable::IGNORE,
                    ));
                    ware.spawn((
                        Text::default(),
                        TextFont {
                            font_size: FontSize::Px(WARE_FONT_PX),
                            ..default()
                        },
                        TextColor(TEXT_MUTED),
                        FontRole::Display,
                        Node {
                            flex_grow: 1.0,
                            ..default()
                        },
                        UiTransform::default(),
                        ShopWords::Name(index),
                        Pickable::IGNORE,
                    ));
                    ware.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(6),
                        ..default()
                    })
                    .with_children(|price| {
                        for currency in [Currency::Shards, Currency::DustOrbs] {
                            price.spawn((
                                currency_icon(&asset_server, currency),
                                ShopPriceIcon(index, currency),
                            ));
                        }
                        price.spawn((
                            Text::default(),
                            TextFont {
                                font_size: FontSize::Px(BODY_PX),
                                ..default()
                            },
                            TextColor(TEXT_MUTED),
                            ShopWords::Price(index),
                            Pickable::IGNORE,
                        ));
                    });
                });
        }
    });
}

/// Eases the focus from ware to ware: its line grows beside the ware the
/// focus stands on, warming to the merchant's gold as the hold fills it,
/// and its name steps aside.
pub(super) fn mark_the_ware(
    screen: Res<State<GameScreen>>,
    (data, time): (Res<GameData>, Res<Time<Real>>),
    (focus, purchase): (Res<ShopFocus>, Res<ShopPurchase>),
    mut wares: Query<(&ShopWare, &mut FocusBlend)>,
    mut marks: Query<(&WareMark, &mut Node, &mut BackgroundColor)>,
    mut names: Query<(&ShopWords, &mut UiTransform)>,
) {
    if *screen.get() != GameScreen::Shop {
        return;
    }
    let gold = Color::from(data.bonuses.paths.technique.color);
    let mut shown = bevy::platform::collections::HashMap::<usize, f32>::default();
    for (ware, mut blend) in &mut wares {
        blend.ease(ware.0 == focus.index, time.delta_secs());
        shown.insert(ware.0, blend.shown());
    }
    let shown = |index: usize| shown.get(&index).copied().unwrap_or(0.0);
    for (mark, mut node, mut color) in &mut marks {
        node.width = px(WARE_MARK_PX * shown(mark.0));
        let filled = purchase.filled(&focus, mark.0);
        color.set_if_neq(BackgroundColor(mix(ACCENT, gold, filled)));
    }
    for (words, mut transform) in &mut names {
        if let ShopWords::Name(index) = *words {
            let shift = Val2::px(WARE_SHIFT_PX * shown(index), 0.0);
            if transform.translation != shift {
                transform.translation = shift;
            }
        }
    }
}

/// A shelf was opened, or a ware on it bought: its wares are laid out
/// afresh.
#[derive(Message)]
pub(super) struct ShelfOpened;

/// What shopping reads and writes.
#[derive(SystemParam)]
pub(super) struct ShopResources<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    controls: Res<'w, ControlBindings>,
    time: Res<'w, Time<Real>>,
    data: Res<'w, GameData>,
    preferences: Res<'w, PreferencesDir>,
    focus: ResMut<'w, ShopFocus>,
    purchase: ResMut<'w, ShopPurchase>,
    save: ResMut<'w, PlayerSave>,
    sounds: ResMut<'w, SoundQueue>,
    next_screen: ResMut<'w, NextState<GameScreen>>,
    opened: MessageWriter<'w, ShelfOpened>,
    wares: Query<'w, 's, &'static ShopWare>,
    tabs: Query<'w, 's, &'static ShopTab>,
}

/// Everything the pointer says about a ware: where it went, what it pressed
/// on, and what it let go of.
#[derive(SystemParam)]
pub(super) struct ShopPointer<'w, 's> {
    overs: MessageReader<'w, 's, PointerOver>,
    outs: MessageReader<'w, 's, PointerOut>,
    presses: MessageReader<'w, 's, PointerPress>,
    releases: MessageReader<'w, 's, PointerRelease>,
    clicks: MessageReader<'w, 's, PointerClick>,
}

/// Walks the shelves and the wares, buys what the focus stands on, and
/// closes the shelves.
pub(super) fn shop_at_the_merchant(resources: ShopResources, pointer: ShopPointer) {
    let ShopResources {
        keys,
        controls,
        time,
        data,
        preferences,
        mut focus,
        mut purchase,
        mut save,
        mut sounds,
        mut next_screen,
        mut opened,
        wares,
        tabs,
    } = resources;
    let ShopPointer {
        mut overs,
        mut outs,
        mut presses,
        mut releases,
        mut clicks,
    } = pointer;
    // The pointer holds a ware down the way Interact does: pressing on one
    // takes hold of it, and letting go or leaving it lets go.
    for press in presses.read() {
        if press.button == PointerButton::Primary
            && let Ok(ware) = wares.get(press.entity)
        {
            purchase.pressed_on = Some(ware.0);
        }
    }
    if releases.read().count() > 0 {
        purchase.pressed_on = None;
    }
    for out in outs.read() {
        if wares
            .get(out.entity)
            .is_ok_and(|ware| Some(ware.0) == purchase.pressed_on)
        {
            purchase.pressed_on = None;
        }
    }
    // Read once: a click says which tab was walked to, and on a ware it says
    // that a click alone buys nothing.
    let clicked: Vec<Entity> = clicks.read().map(|click| click.entity).collect();
    let pressed = |action| controls.just_pressed(action, &keys);
    if pressed(GameAction::Back) || pressed(GameAction::Pause) {
        purchase.let_go();
        next_screen.set(GameScreen::Playing);
        sounds.push(SoundCue::UiCancel);
        return;
    }
    // The shelves stand side by side: Left and Right walk them.
    let shelves = data.gameplay.shop.tabs.len().max(1);
    let clicked_tab = clicked
        .iter()
        .filter_map(|entity| tabs.get(*entity).ok())
        .next_back()
        .map(|tab| tab.0);
    let shelf = match () {
        _ if pressed(GameAction::MoveLeft) => Some((focus.tab + shelves - 1) % shelves),
        _ if pressed(GameAction::MoveRight) => Some((focus.tab + 1) % shelves),
        _ => clicked_tab.filter(|tab| *tab != focus.tab),
    };
    if let Some(tab) = shelf {
        focus.tab = tab;
        focus.index = 0;
        purchase.let_go();
        opened.write(ShelfOpened);
        sounds.push(SoundCue::UiMove);
        return;
    }
    let count = focus.wares.len();
    if count == 0 {
        purchase.let_go();
        return;
    }
    let before = focus.index;
    if let Some(ware) = overs
        .read()
        .filter_map(|over| wares.get(over.entity).ok())
        .last()
    {
        focus.index = ware.0;
    } else if pressed(GameAction::NavigateUp) {
        focus.index = (before + count - 1) % count;
    } else if pressed(GameAction::NavigateDown) {
        focus.index = (before + 1) % count;
    }
    if focus.index != before {
        purchase.let_go();
        sounds.push(SoundCue::UiMove);
        return;
    }
    // A ware is bought by a press held on it, never by a click: a click says
    // so rather than taking the shard. A hold only starts on a press of its
    // own, so the Interact that opened the shelves never buys anything.
    let begun = pressed(GameAction::Interact) || pressed(GameAction::Confirm);
    let holding = controls.pressed(GameAction::Interact, &keys)
        || controls.pressed(GameAction::Confirm, &keys)
        || purchase.pressed_on == Some(focus.index);
    let clicked_ware = clicked
        .iter()
        .any(|entity| wares.get(*entity).is_ok_and(|ware| ware.0 == focus.index));
    let id = focus.focused_id();
    let state = id
        .as_deref()
        .and_then(|id| Ware::of(&data, &save, id))
        .map(|ware| ware.state);
    let on_sale = matches!(
        state,
        Some(WareState::OnSale {
            affordable: true,
            ..
        })
    );
    if !on_sale {
        purchase.let_go();
        if holding
            && (pressed(GameAction::Interact) || pressed(GameAction::Confirm) || clicked_ware)
        {
            sounds.push(SoundCue::UiCancel);
        }
        return;
    }
    if !holding {
        // Let go too soon: the gold drains and no shard is spent.
        if purchase.held.is_some() {
            purchase.let_go();
            sounds.push(SoundCue::UiCancel);
        }
        return;
    }
    if purchase.held != id {
        if !begun && purchase.pressed_on != Some(focus.index) {
            return;
        }
        purchase.held = id.clone();
        purchase.held_s = 0.0;
    }
    purchase.held_s += time.delta_secs();
    if purchase.held_s < HOLD_TO_BUY_S {
        return;
    }
    purchase.let_go();
    let (
        Some(id),
        Some(WareState::OnSale {
            price, currency, ..
        }),
    ) = (id, state)
    else {
        return;
    };
    let slot = save.slot_mut();
    match currency {
        Currency::Shards => slot.shards = slot.shards.saturating_sub(price),
        Currency::DustOrbs => slot.dust_orbs = slot.dust_orbs.saturating_sub(price),
    }
    if data
        .gameplay
        .shop
        .supplies
        .iter()
        .any(|supply| supply.id == id)
    {
        *slot.supplies.entry(id).or_default() += 1;
    } else {
        slot.bought.insert(id);
    }
    save.write(&preferences);
    // What is bought goes to the end of the shelf, and the focus stays where
    // it was, on the ware that took its place.
    opened.write(ShelfOpened);
    sounds.push(SoundCue::UiConfirm);
}

/// Lays the shelf out again once another was opened, or a ware bought.
pub(super) fn lay_out_an_opened_shelf(
    commands: Commands,
    resources: (Res<GameData>, Res<PlayerSave>, Res<AssetServer>),
    focus: ResMut<ShopFocus>,
    purchase: ResMut<ShopPurchase>,
    shelves: Query<Entity, With<ShopShelf>>,
    mut opened: MessageReader<ShelfOpened>,
) {
    if opened.read().count() == 0 {
        return;
    }
    open_the_shelf(commands, resources, focus, purchase, shelves);
}

/// The gold poured into a ware under the hold: how wide it stands and what
/// shade it is.
type WareFill = (
    &'static ShopWareFill,
    &'static mut Node,
    &'static mut BackgroundColor,
);

/// Everything the shop redraws.
#[derive(SystemParam)]
pub(super) struct ShopParts<'w, 's> {
    roots: Query<'w, 's, &'static mut Visibility, With<ShopRoot>>,
    /// Every word it writes, in one query so no two conflict over `Text`.
    words: Query<
        'w,
        's,
        (
            &'static ShopWords,
            &'static mut Text,
            &'static mut TextColor,
        ),
    >,
    tabs: Query<'w, 's, (&'static ShopTab, &'static mut BorderColor)>,
    ware_boxes: Query<
        'w,
        's,
        (
            &'static ShopWare,
            &'static mut BorderColor,
            &'static mut BackgroundColor,
            &'static mut Outline,
        ),
        Without<ShopTab>,
    >,
    price_icons: Query<
        'w,
        's,
        (
            &'static ShopPriceIcon,
            &'static mut Node,
            &'static mut ImageNode,
        ),
    >,
    ware_fills: Query<'w, 's, WareFill, (Without<ShopPriceIcon>, Without<ShopWare>)>,
    descriptions: Query<'w, 's, &'static mut Description, With<ShopDescription>>,
}

/// Redraws the shelves: what is on show, what each ware costs, and what the
/// one under the focus does.
pub(super) fn update_the_shop(
    (screen, data, save, focus): (
        Res<State<GameScreen>>,
        Res<GameData>,
        Res<PlayerSave>,
        Res<ShopFocus>,
    ),
    (controls, purchase): (Res<ControlBindings>, Res<ShopPurchase>),
    parts: ShopParts,
) {
    let ShopParts {
        mut roots,
        mut words,
        mut tabs,
        mut ware_boxes,
        mut price_icons,
        mut ware_fills,
        mut descriptions,
    } = parts;
    let visible = *screen.get() == GameScreen::Shop;
    for mut visibility in &mut roots {
        *visibility = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if !visible {
        return;
    }
    let shop = &data.gameplay.shop;
    // What is bought, and what a technique is offered in, is the techniques'
    // own gold.
    let gold = Color::from(data.bonuses.paths.technique.color);
    let ware = |index: usize| {
        focus
            .wares
            .get(index)
            .and_then(|id| Ware::of(&data, &save, id))
    };
    let state = |index: usize| ware(index).map(|ware| ware.state);
    for (said, mut text, mut color) in &mut words {
        let (written, shade) = match *said {
            ShopWords::Shards => (save.slot().shards.to_string(), TEXT),
            ShopWords::Orbs => (save.slot().dust_orbs.to_string(), TEXT),
            ShopWords::Tab(index) => (
                shop.tabs.get(index).cloned().unwrap_or_default(),
                if index == focus.tab { TEXT } else { TEXT_MUTED },
            ),
            ShopWords::Name(index) => match ware(index) {
                Some(ware) => (
                    ware.name.to_uppercase(),
                    match ware.state {
                        WareState::Bought | WareState::SoldOut => gold,
                        WareState::OnSale { .. } if index == focus.index => TEXT,
                        WareState::OnSale { .. } => TEXT_MUTED,
                    },
                ),
                None => (String::new(), TEXT_MUTED),
            },
            ShopWords::Price(index) => match state(index) {
                Some(WareState::Bought) => (String::from("OWNED"), gold),
                Some(WareState::SoldOut) => (String::from("FULL"), gold),
                Some(WareState::OnSale {
                    price, affordable, ..
                }) => (
                    price.to_string(),
                    if affordable { TEXT } else { TEXT_MUTED },
                ),
                None => (String::new(), TEXT_MUTED),
            },
            ShopWords::Hint => (
                match state(focus.index) {
                    Some(WareState::OnSale { .. }) => format!(
                        "HOLD {} TO BUY",
                        controls.primary_label(GameAction::Interact)
                    ),
                    _ => String::new(),
                },
                TEXT_MUTED,
            ),
        };
        text.0 = written;
        color.0 = shade;
    }
    // What a ware is paid in shows beside its price only, and dims with it
    // when what is in hand does not cover it.
    for (icon, mut node, mut image) in &mut price_icons {
        let (display, alpha) = match state(icon.0) {
            Some(WareState::OnSale {
                currency,
                affordable,
                ..
            }) if currency == icon.1 => (Display::Flex, if affordable { 1.0 } else { 0.45 }),
            _ => (Display::None, 1.0),
        };
        if node.display != display {
            node.display = display;
        }
        image.color = Color::WHITE.with_alpha(alpha);
    }
    for (tab, mut border) in &mut tabs {
        *border = BorderColor::all(if tab.0 == focus.tab {
            ACCENT
        } else {
            Color::NONE
        });
    }
    // A ware is words alone: the focus is the line beside it (`mark_the_ware`).
    for (_, mut border, mut background, mut outline) in &mut ware_boxes {
        border.set_if_neq(BorderColor::all(Color::NONE));
        background.set_if_neq(BackgroundColor(Color::NONE));
        outline.set_if_neq(focus_ring(Color::NONE));
    }
    // The gold pouring into the ware under the hold, from its left edge.
    for (fill, mut node, mut color) in &mut ware_fills {
        let filled = purchase.filled(&focus, fill.0);
        node.width = percent(filled * 100.0);
        color.0 = gold.with_alpha(filled * HOLD_FILL_ALPHA);
    }
    let (text, except) =
        ware(focus.index).map_or_else(Default::default, |ware| (ware.description, ware.except));
    for mut description in &mut descriptions {
        description.set_if_neq(Description {
            text: text.clone(),
            except: except.clone(),
            font_px: DESCRIPTION_FONT_PX,
        });
    }
}
