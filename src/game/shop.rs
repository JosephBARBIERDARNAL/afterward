//! The Hub's merchant and their wares (`GameScreen::Shop`): Interact on the
//! merchant opens their list over the paused Hub, the room still in sight
//! behind, darkened, and Interact held on a ware under the focus buys it.
//!
//! What is bought is the saved game's, not the run's: a technique bought
//! here is held by every run that follows
//! (`RunSession::grant_bought_bonuses`), a weapon joins those the Hub turns
//! through (`hub::switch_weapon`), and a supply's levels pay every run
//! that follows (`screens::reset_run`). Everything is paid for in shards,
//! which every boss drops (`boss_drops.rs`).
//!
//! The wares stand in one list, under the heading of each category of
//! `shop.categories`, each beside its icon. It is longer than the panel is
//! tall: walking the focus with Up and Down scrolls it to keep the focus in
//! sight, and the mouse wheel scrolls it too. An upgrade shows, and is sold,
//! once the technique it builds on is owned. How many levels a ware has left
//! is never shown.
//!
//! Nothing is bought by a click: shards are too dearly won for that. Interact
//! is held down on a ware for [`HOLD_TO_BUY_S`], and while it is held the
//! ware fills with the merchant's gold from its left edge, its frame warming
//! to the same gold as it goes; letting go before the fill reaches the end
//! empties it again and buys nothing. A hint under the list says so.

use super::*;
use crate::{
    data::{DeviceKind, WeaponConfig, WeaponId},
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
use bevy::{
    input::mouse::{MouseScrollUnit, MouseWheel},
    text::FontSize,
};

const DESCRIPTION_FONT_PX: f32 = BODY_PX;
const WARE_FONT_PX: f32 = HEADING_PX - 2.0;
/// The line marking the ware the focus stands on, as in a list, and how far
/// its name steps aside.
const WARE_MARK_PX: f32 = 16.0;
const WARE_SHIFT_PX: f32 = 4.0;
/// A ware's icon (`ui/shop/<id>.png`, 16 px square) drawn at twice its
/// pixels.
const ICON_PX: f32 = 32.0;
/// The shard, drawn at twice its pixels beside a count of them.
const SHARD_IMAGE: &str = "ui/shard.png";
const SHARD_SCALE: f32 = 2.0;
/// The panel's size: narrow enough to stay clear of the glossary's column
/// at the bottom right. The list scrolls inside it.
const PANEL_WIDTH_PX: f32 = 860.0;
const PANEL_HEIGHT_PX: f32 = 780.0;
/// How far one notch of the mouse wheel scrolls the list.
const WHEEL_LINE_PX: f32 = 46.0;

/// A shard drawn beside a count of them.
fn shard_icon(asset_server: &AssetServer) -> impl Bundle {
    (
        Node {
            width: px(9.0 * SHARD_SCALE),
            height: px(13.0 * SHARD_SCALE),
            flex_shrink: 0.0,
            ..default()
        },
        ImageNode::new(load_pixel_art(asset_server, SHARD_IMAGE)),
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
    /// The ware the pointer is pressed on, by its place in the list: the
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

/// What the list holds, and which of its wares the focus stands on.
#[derive(Resource, Default)]
pub(super) struct ShopFocus {
    /// The ids of what the list holds, in the order they stand.
    pub(super) wares: Vec<String>,
    pub(super) index: usize,
    /// The focus was walked by key and the list has yet to scroll to it.
    reveal: bool,
}

impl ShopFocus {
    /// The id of the ware the focus stands on.
    pub(super) fn focused_id(&self) -> Option<String> {
        self.wares.get(self.index).cloned()
    }
}

/// What the merchant has in their list: every ware of `shop.categories` in
/// order, an upgrade only once the technique it builds on is owned.
fn wares_on_sale(data: &GameData, save: &PlayerSave) -> Vec<String> {
    let bought = &save.slot().bought;
    data.gameplay
        .shop
        .wares()
        .filter(|ware| {
            data.bonuses
                .bonus(&ware.id)
                .is_none_or(|bonus| bonus.requires.iter().all(|id| bought.contains(id)))
        })
        .map(|ware| ware.id.clone())
        .collect()
}

/// What a ware costs and whether it may be bought.
#[derive(Clone, Copy, PartialEq, Eq)]
enum WareState {
    /// A technique or a weapon already held, or a ware of one level bought.
    Bought,
    /// A ware of several levels bought to its last.
    SoldOut,
    /// On sale for `price` shards, and whether those in hand cover it.
    OnSale { price: u32, affordable: bool },
}

/// The weapon the ware `id` is, if it is one.
fn weapon<'a>(data: &'a GameData, id: &str) -> Option<(&'a WeaponId, &'a WeaponConfig)> {
    data.weapons.weapons.get_key_value(&id.parse().ok()?)
}

/// A ware as the list shows it: a technique, a weapon, or a supply at its next level.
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
        let config = data.gameplay.shop.ware(id)?;
        let on_sale = |price: u32| WareState::OnSale {
            price,
            affordable: slot.shards >= price,
        };
        if let Some(bonus) = data.bonuses.bonus(id) {
            return Some(Self {
                name: bonus.name.clone(),
                description: bonus
                    .rarities
                    .keys()
                    .next()
                    .map(|rarity| bonus.describe(*rarity))
                    .unwrap_or_default(),
                except: Some(bonus.id.clone()),
                state: match config.prices.first() {
                    _ if slot.bought.contains(&bonus.id) => WareState::Bought,
                    Some(&price) => on_sale(price),
                    None => WareState::SoldOut,
                },
            });
        }
        if let Some((weapon_id, weapon)) = weapon(data, id) {
            return Some(Self {
                name: weapon.name.clone(),
                description: weapon.description.clone(),
                except: None,
                state: match config.prices.first() {
                    _ if slot.weapons.contains(weapon_id) => WareState::Bought,
                    Some(&price) => on_sale(price),
                    None => WareState::SoldOut,
                },
            });
        }
        let level = usize::from(slot.supply_level(id));
        Some(Self {
            name: config.name.clone().unwrap_or_default(),
            description: config.description.clone().unwrap_or_default(),
            except: None,
            state: match config.prices.get(level) {
                Some(&price) => on_sale(price),
                None if config.prices.len() == 1 => WareState::Bought,
                None => WareState::SoldOut,
            },
        })
    }
}

#[derive(Component)]
pub(super) struct ShopRoot;

/// The scrolling list the wares are laid in, afresh each time it opens and
/// each time a ware is bought.
#[derive(Component)]
pub(super) struct ShopList;

/// One ware in the list, by its place in `ShopFocus::wares`.
#[derive(Component)]
#[require(Outline)]
pub(super) struct ShopWare(pub(super) usize);

/// A word the shop writes afresh each frame, and what it says. They are one
/// component so that one query writes them all and none can conflict with
/// another over `Text`.
#[derive(Component, Clone, Copy)]
pub(super) enum ShopWords {
    /// The shards in hand, over the list.
    Shards,
    /// A ware's name, and its price or what stands in its place.
    Name(usize),
    Price(usize),
    /// The line under the list saying how a ware is bought.
    Hint,
}

/// The gold filling a ware from its left edge while it is held down, by its
/// place in `ShopFocus::wares`.
#[derive(Component)]
pub(super) struct ShopWareFill(pub(super) usize);

/// The shard before a ware's price, by its place in `ShopFocus::wares`:
/// shown only while the ware is on sale.
#[derive(Component)]
pub(super) struct ShopPriceIcon(usize);

/// The line marking a ware, by its place in the list.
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
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::FlexEnd,
                        column_gap: px(8),
                        ..default()
                    })
                    .with_children(|in_hand| {
                        in_hand.spawn(shard_icon(&asset_server));
                        in_hand.spawn((
                            Text::default(),
                            TextFont {
                                font_size: FontSize::Px(HEADING_PX),
                                ..default()
                            },
                            TextColor(TEXT),
                            ShopWords::Shards,
                            Pickable::IGNORE,
                        ));
                    });
                panel.spawn((
                    Node {
                        flex_grow: 1.0,
                        min_height: px(0),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(6),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                    ScrollPosition::default(),
                    ShopList,
                ));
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

/// Selecting Trade at the merchant plays any conversation due, then opens the
/// list once the hero has brought something back; until then the merchant only
/// says there is nothing to trade.
pub(super) fn open_the_shop_at_the_merchant(
    (mut interact, in_reach): (interact::InteractPress, Res<InReach>),
    (data, save): (Res<GameData>, Res<PlayerSave>),
    devices: Query<&Device>,
    (mut talk, mut focus, mut sounds): (ResMut<Talk>, ResMut<ShopFocus>, ResMut<SoundQueue>),
    mut next_screen: ResMut<NextState<GameScreen>>,
) {
    if !interact.asked() {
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
    if talk.said.is_some() {
        return;
    }
    if let Some((lines, heard)) = dialogue::due(&data.dialogue.merchant, save.slot()) {
        talk.begin(&data, lines, Some(heard));
        talk.resume_trade = save.slot().brought_back();
        next_screen.set(GameScreen::Dialogue);
        return;
    }
    // Nothing new to say, and nothing to trade: the merchant keeps quiet.
    if !save.slot().brought_back() {
        return;
    }
    focus.index = 0;
    next_screen.set(GameScreen::Shop);
    sounds.push(SoundCue::UiConfirm);
}

/// Opens the list at its top.
pub(super) fn open_the_list(
    commands: Commands,
    resources: (Res<GameData>, Res<PlayerSave>, Res<AssetServer>),
    focus: ResMut<ShopFocus>,
    purchase: ResMut<ShopPurchase>,
    lists: Query<Entity, With<ShopList>>,
    mut scrolls: Query<&mut ScrollPosition, With<ShopList>>,
) {
    for mut scroll in &mut scrolls {
        scroll.0 = Vec2::ZERO;
    }
    lay_out_the_wares(commands, resources, focus, purchase, &lists);
}

/// Lays the wares of the list out, afresh, under their categories' headings.
fn lay_out_the_wares(
    mut commands: Commands,
    (data, save, asset_server): (Res<GameData>, Res<PlayerSave>, Res<AssetServer>),
    mut focus: ResMut<ShopFocus>,
    mut purchase: ResMut<ShopPurchase>,
    lists: &Query<Entity, With<ShopList>>,
) {
    *purchase = ShopPurchase::default();
    focus.wares = wares_on_sale(&data, &save);
    focus.index = focus.index.min(focus.wares.len().saturating_sub(1));
    let Ok(list) = lists.single() else {
        return;
    };
    commands.entity(list).despawn_children();
    commands.entity(list).with_children(|list| {
        for category in &data.gameplay.shop.categories {
            let in_list = category
                .wares
                .iter()
                .filter_map(|ware| focus.wares.iter().position(|id| *id == ware.id))
                .collect::<Vec<_>>();
            if in_list.is_empty() {
                continue;
            }
            list.spawn((
                Text::new(category.name.clone()),
                TextFont {
                    font_size: FontSize::Px(CAPTION_PX),
                    ..default()
                },
                TextColor(TEXT_MUTED),
                FontRole::Display,
                Node {
                    margin: UiRect::top(px(if in_list.first() == Some(&0) { 0 } else { 12 })),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ));
            for index in in_list {
                let icon = focus
                    .wares
                    .get(index)
                    .and_then(|id| data.gameplay.shop.ware(id))
                    .map(|ware| ware.icon())
                    .unwrap_or_default();
                list.spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(12),
                        min_height: px(40),
                        flex_shrink: 0.0,
                        padding: UiRect::right(px(8)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    BorderColor::all(Color::NONE),
                    ShopWare(index),
                    FocusBlend::default(),
                ))
                .with_children(|ware| {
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
                        Node {
                            width: px(ICON_PX),
                            height: px(ICON_PX),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        ImageNode::new(load_pixel_art(&asset_server, icon.clone())),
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
                        price.spawn((shard_icon(&asset_server), ShopPriceIcon(index)));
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
    let gold = Color::from(data.bonuses.families.technique);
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

/// A ware was bought: the list is laid out afresh.
#[derive(Message)]
pub(super) struct WareBought;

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
    session: ResMut<'w, RunSession>,
    sounds: ResMut<'w, SoundQueue>,
    next_screen: ResMut<'w, NextState<GameScreen>>,
    bought: MessageWriter<'w, WareBought>,
    wares: Query<'w, 's, &'static ShopWare>,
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

/// Walks the wares, buys what the focus stands on, and closes the list.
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
        mut session,
        mut sounds,
        mut next_screen,
        mut bought,
        wares,
    } = resources;
    let ShopPointer {
        mut overs,
        mut outs,
        mut presses,
        mut releases,
        mut clicks,
    } = pointer;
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
    let clicked: Vec<Entity> = clicks.read().map(|click| click.entity).collect();
    let pressed = |action| controls.just_pressed(action, &keys);
    if pressed(GameAction::Back) || pressed(GameAction::Pause) {
        purchase.let_go();
        next_screen.set(GameScreen::Playing);
        sounds.push(SoundCue::UiCancel);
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
        focus.reveal = true;
    } else if pressed(GameAction::NavigateDown) {
        focus.index = (before + 1) % count;
        focus.reveal = true;
    }
    if focus.index != before {
        purchase.let_go();
        sounds.push(SoundCue::UiMove);
        return;
    }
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
        if holding && (begun || clicked_ware) {
            sounds.push(SoundCue::UiCancel);
        }
        return;
    }
    if !holding {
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
    let (Some(id), Some(WareState::OnSale { price, .. })) = (id, state) else {
        return;
    };
    let slot = save.slot_mut();
    slot.shards = slot.shards.saturating_sub(price);
    if data.bonuses.bonus(&id).is_some() {
        slot.bought.insert(id.clone());
    } else if let Some((weapon, _)) = weapon(&data, &id) {
        slot.weapons.insert(weapon.clone());
    } else {
        *slot.supplies.entry(id.clone()).or_default() += 1;
    }
    apply_purchase_to_session(&data, &id, &mut session);
    save.write(&preferences);
    bought.write(WareBought);
    sounds.push(SoundCue::UiConfirm);
}

/// Applies a saved purchase to the live Hub session at once. The next run
/// rebuilds this session from the save, so these changes are not counted
/// twice.
fn apply_purchase_to_session(data: &GameData, id: &str, session: &mut RunSession) {
    if let Some(bonus) = data.bonuses.bonus(id) {
        let Some(&rarity) = bonus.rarities.keys().next() else {
            return;
        };
        session.take(data, BonusPick::new(id, rarity));
        return;
    }
    let Some(ware) = data.gameplay.shop.wares().find(|ware| ware.id == id) else {
        return;
    };
    let units = format!("{:.0}", ware.per_level)
        .parse::<u8>()
        .unwrap_or_default();
    match id {
        "max_health" => {
            session.max_health += ware.per_level;
            session.health += ware.per_level;
        }
        "dust_unit" => {
            session.dust_units = session
                .dust_units
                .saturating_add(units)
                .min(data.gameplay.dust.units.most);
        }
        "reroll" => session.rerolls = session.rerolls.saturating_add(units),
        "afterlife" => session.afterlives = session.afterlives.saturating_add(units),
        "critical_hits" => session.critical_hits = true,
        _ => {}
    }
}

/// Lays the list out again once a ware was bought, where it was scrolled.
pub(super) fn lay_out_the_list_again(
    commands: Commands,
    resources: (Res<GameData>, Res<PlayerSave>, Res<AssetServer>),
    focus: ResMut<ShopFocus>,
    purchase: ResMut<ShopPurchase>,
    lists: Query<Entity, With<ShopList>>,
    mut bought: MessageReader<WareBought>,
) {
    if bought.read().count() == 0 {
        return;
    }
    lay_out_the_wares(commands, resources, focus, purchase, &lists);
}

/// Scrolls the list under the mouse wheel, and to the ware the focus was
/// walked to by key once it stands out of sight.
pub(super) fn scroll_the_list(
    mut focus: ResMut<ShopFocus>,
    mut wheel: MessageReader<MouseWheel>,
    mut lists: Query<(&ComputedNode, &UiGlobalTransform, &mut ScrollPosition), With<ShopList>>,
    wares: Query<(&ShopWare, &ComputedNode, &UiGlobalTransform)>,
) {
    let Ok((list, list_at, mut scroll)) = lists.single_mut() else {
        return;
    };
    let wheeled: f32 = wheel
        .read()
        .map(|turn| match turn.unit {
            MouseScrollUnit::Line => turn.y * WHEEL_LINE_PX,
            MouseScrollUnit::Pixel => turn.y,
        })
        .sum();
    let most = ((list.content_size.y - list.size.y) * list.inverse_scale_factor).max(0.0);
    if wheeled != 0.0 {
        scroll.y = (scroll.y - wheeled).clamp(0.0, most);
    }
    if !focus.reveal {
        return;
    }
    let Some((_, ware, ware_at)) = wares.iter().find(|(ware, ..)| ware.0 == focus.index) else {
        return;
    };
    if ware.size.y <= 0.0 || list.size.y <= 0.0 {
        return;
    }
    focus.reveal = false;
    // The first ware is shown with its category's heading over it.
    if focus.index == 0 {
        scroll.y = 0.0;
        return;
    }
    // In logical pixels, from the top of the list as it stands scrolled.
    let scale = list.inverse_scale_factor;
    let list_top = (list_at.translation.y - list.size.y / 2.0) * scale;
    let top = (ware_at.translation.y - ware.size.y / 2.0) * scale - list_top;
    let bottom = top + ware.size.y * scale;
    let height = list.size.y * scale;
    if top < 0.0 {
        scroll.y = (scroll.y + top).clamp(0.0, most);
    } else if bottom > height {
        scroll.y = (scroll.y + bottom - height).clamp(0.0, most);
    }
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
    ware_boxes: Query<
        'w,
        's,
        (
            &'static ShopWare,
            &'static mut BorderColor,
            &'static mut BackgroundColor,
            &'static mut Outline,
        ),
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

/// Redraws the list: what is in it, what each ware costs, and what the one
/// under the focus does.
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
    let gold = Color::from(data.bonuses.families.technique);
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
                Some(WareState::OnSale { price, affordable }) => (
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
    for (icon, mut node, mut image) in &mut price_icons {
        let (display, alpha) = match state(icon.0) {
            Some(WareState::OnSale { affordable, .. }) => {
                (Display::Flex, if affordable { 1.0 } else { 0.45 })
            }
            _ => (Display::None, 1.0),
        };
        if node.display != display {
            node.display = display;
        }
        image.color = Color::WHITE.with_alpha(alpha);
    }
    for (_, mut border, mut background, mut outline) in &mut ware_boxes {
        border.set_if_neq(BorderColor::all(Color::NONE));
        background.set_if_neq(BackgroundColor(Color::NONE));
        outline.set_if_neq(focus_ring(Color::NONE));
    }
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
