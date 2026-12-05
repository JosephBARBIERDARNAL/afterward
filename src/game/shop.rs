//! The Hub's merchant and their shelves (`GameScreen::Shop`): Interact on
//! the merchant opens them over the paused Hub, the room still in sight
//! behind, darkened, and Interact on a ware already under the focus buys it.
//!
//! What is bought is the saved game's, not the run's: a technique bought
//! here is held by every run that follows
//! (`RunSession::grant_bought_bonuses`). It is paid for in shards, which a
//! chapter's first clear gives (`vigor::earn_the_chapter_shard`).
//!
//! The shelves are tabs, walked with Left and Right: the first holds the
//! simpler wares and stands empty for now, the second the techniques, then
//! their upgrades, and last what is already bought. An upgrade is only sold
//! once enough chapters have been cleared (`shop.upgrades_after_chapters`),
//! and stands greyed until then.

use super::*;
use crate::{
    data::DeviceKind,
    game::{
        bonus_text::Description,
        devices::Device,
        ui_style::{
            ACTIVE_BORDER, CARD_BACKGROUND, CARD_HIGHLIGHT_BACKGROUND, DIMMED_EDGE_ALPHA, MUTED,
            focus_ring, key_badge, load_pixel_art, overlay_root, title,
        },
    },
};
use bevy::text::FontSize;

const DESCRIPTION_FONT_PX: f32 = 16.0;
const WARE_FONT_PX: f32 = 17.0;
/// The shard, drawn at twice its pixels beside a count of them.
const SHARD_IMAGE: &str = "ui/shard.png";
const SHARD_SCALE: f32 = 2.0;
/// How far below the window's top the panel stands, whatever shelf is on
/// show, so its top never moves between them.
const PANEL_TOP_PX: f32 = 72.0;

/// A number of shards, named as the player reads it: one SHARD, two SHARDS.
fn shards(count: u32) -> String {
    format!("{count} SHARD{}", if count == 1 { "" } else { "S" })
}

/// The shard's icon, beside a count of them.
fn shard_icon(asset_server: &AssetServer) -> impl Bundle {
    (
        Node {
            width: px(9.0 * SHARD_SCALE),
            height: px(13.0 * SHARD_SCALE),
            ..default()
        },
        ImageNode::new(load_pixel_art(asset_server, SHARD_IMAGE)),
        Pickable::IGNORE,
    )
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
    /// The ware the focus stands on.
    pub(super) fn focused<'a>(&self, data: &'a GameData) -> Option<&'a BonusConfig> {
        data.bonuses.bonus(self.wares.get(self.index)?)
    }
}

/// What the merchant sells on the techniques shelf: every technique, then
/// every upgrade, and last whatever of them is already bought.
fn techniques_on_sale(data: &GameData, save: &PlayerSave) -> Vec<String> {
    let mut wares = data
        .bonuses
        .bonuses
        .iter()
        .filter(|bonus| bonus.path == BonusPath::Technique)
        .collect::<Vec<_>>();
    // A stable sort keeps the order the YAML gives within each group.
    wares.sort_by_key(|bonus| {
        (
            save.slot().bought.contains(&bonus.id),
            !bonus.requires.is_empty(),
        )
    });
    wares.into_iter().map(|bonus| bonus.id.clone()).collect()
}

/// What a ware costs and whether it may be bought.
#[derive(Clone, Copy, PartialEq, Eq)]
enum WareState {
    Bought,
    /// On sale, and whether what is in hand covers it.
    OnSale {
        affordable: bool,
    },
    /// Not sold yet: the game has to be played further.
    Locked,
}

impl WareState {
    fn of(data: &GameData, save: &PlayerSave, bonus: &BonusConfig) -> Self {
        let slot = save.slot();
        if slot.bought.contains(&bonus.id) {
            return Self::Bought;
        }
        let shop = &data.gameplay.shop;
        // An upgrade waits for the chapters to be cleared, and then for the
        // technique it builds on to be bought.
        if !bonus.requires.is_empty() && slot.chapters_cleared.len() < shop.upgrades_after_chapters
        {
            return Self::Locked;
        }
        Self::OnSale {
            affordable: slot.shards >= shop.price
                && bonus.requires.iter().all(|id| slot.bought.contains(id)),
        }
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
    /// The shards in hand, beside the title.
    Shards,
    /// The key that closes the shelves.
    Key,
    /// A shelf's name, by its place in `shop.tabs`.
    Tab(usize),
    /// A ware's name, and its price or what stands in its place.
    Name(usize),
    Price(usize),
}

/// The shard before a ware's price, by its place in `ShopFocus::wares`:
/// shown only while it is on sale.
#[derive(Component)]
pub(super) struct ShopPriceShard(usize);

/// The description of the ware under the focus.
#[derive(Component)]
pub(super) struct ShopDescription;

pub(super) fn spawn_the_shop(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn(overlay_root())
        // Hung from the top rather than centred, so a taller shelf grows the
        // panel downwards and its top stays put.
        .insert((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Start,
                align_items: AlignItems::Center,
                padding: UiRect::top(px(PANEL_TOP_PX)),
                ..default()
            },
            ShopRoot,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: percent(58),
                    max_width: px(860),
                    // Clear of the glossary's column at the bottom right.
                    margin: UiRect::right(px(300)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(14),
                    padding: UiRect::all(px(22)),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(10)),
                    ..default()
                },
                BackgroundColor(CARD_BACKGROUND),
                BorderColor::all(MUTED),
            ))
            .with_children(|panel| {
                // The title, with what is in hand at the other end.
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(title("MERCHANT"));
                        row.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: px(8),
                            ..default()
                        })
                        .with_children(|in_hand| {
                            in_hand.spawn(shard_icon(&asset_server));
                            in_hand.spawn((
                                Text::default(),
                                TextFont {
                                    font_size: FontSize::Px(18.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                FontRole::Display,
                                ShopWords::Shards,
                                Pickable::IGNORE,
                            ));
                        });
                    });
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: px(8),
                        ..default()
                    })
                    .with_children(|tabs| {
                        for index in 0..2 {
                            tabs.spawn((
                                Node {
                                    padding: UiRect::axes(px(14), px(7)),
                                    border: UiRect::bottom(px(2)),
                                    ..default()
                                },
                                BorderColor::all(MUTED),
                                ShopTab(index),
                            ))
                            .with_child((
                                Text::default(),
                                TextFont {
                                    font_size: FontSize::Px(16.0),
                                    ..default()
                                },
                                TextColor(MUTED),
                                FontRole::Display,
                                ShopWords::Tab(index),
                                Pickable::IGNORE,
                            ));
                        }
                    });
                panel.spawn((
                    Node {
                        // The shelves are the same height whichever is on
                        // show, so the panel never jumps between them.
                        min_height: px(180),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(6),
                        ..default()
                    },
                    ShopShelf,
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
                        BorderColor::all(MUTED),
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
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        align_self: AlignSelf::End,
                        column_gap: px(10),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(key_badge(32.0)).with_child((
                            Text::default(),
                            TextFont {
                                font_size: FontSize::Px(16.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                            ShopWords::Key,
                            Pickable::IGNORE,
                        ));
                        row.spawn((
                            Text::new("Leave"),
                            TextFont {
                                font_size: FontSize::Px(16.0),
                                ..default()
                            },
                            TextColor(MUTED),
                            Pickable::IGNORE,
                        ));
                    });
            });
        });
}

/// Interact on the merchant opens their shelves.
pub(super) fn open_the_shop_at_the_merchant(
    keys: Res<ButtonInput<KeyCode>>,
    controls: Res<ControlBindings>,
    in_reach: Res<InReach>,
    devices: Query<&Device>,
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
    focus.index = 0;
    next_screen.set(GameScreen::Shop);
    sounds.push(SoundCue::UiConfirm);
}

/// Lays the wares of the shelf on show out, afresh.
pub(super) fn open_the_shelf(
    mut commands: Commands,
    (data, save, asset_server): (Res<GameData>, Res<PlayerSave>, Res<AssetServer>),
    mut focus: ResMut<ShopFocus>,
    shelves: Query<Entity, With<ShopShelf>>,
) {
    focus.wares = match focus.tab {
        1 => techniques_on_sale(&data, &save),
        // The first shelf holds the simpler wares, and nothing yet.
        _ => Vec::new(),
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
                TextColor(MUTED),
            ));
        }
        for index in 0..focus.wares.len() {
            shelf
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: px(16),
                        padding: UiRect::axes(px(12), px(7)),
                        border: UiRect::all(px(2)),
                        border_radius: BorderRadius::all(px(6)),
                        ..default()
                    },
                    BackgroundColor(CARD_BACKGROUND),
                    BorderColor::all(MUTED),
                    ShopWare(index),
                ))
                .with_children(|ware| {
                    ware.spawn((
                        Text::default(),
                        TextFont {
                            font_size: FontSize::Px(WARE_FONT_PX),
                            ..default()
                        },
                        TextColor(MUTED),
                        FontRole::Display,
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
                        price.spawn((shard_icon(&asset_server), ShopPriceShard(index)));
                        price.spawn((
                            Text::default(),
                            TextFont {
                                font_size: FontSize::Px(15.0),
                                ..default()
                            },
                            TextColor(MUTED),
                            FontRole::BoldItalic,
                            ShopWords::Price(index),
                            Pickable::IGNORE,
                        ));
                    });
                });
        }
    });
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
    data: Res<'w, GameData>,
    preferences: Res<'w, PreferencesDir>,
    focus: ResMut<'w, ShopFocus>,
    save: ResMut<'w, PlayerSave>,
    sounds: ResMut<'w, SoundQueue>,
    next_screen: ResMut<'w, NextState<GameScreen>>,
    opened: MessageWriter<'w, ShelfOpened>,
    wares: Query<'w, 's, &'static ShopWare>,
    tabs: Query<'w, 's, &'static ShopTab>,
}

/// Walks the shelves and the wares, buys what the focus stands on, and
/// closes the shelves.
pub(super) fn shop_at_the_merchant(
    resources: ShopResources,
    mut pointer_overs: MessageReader<PointerOver>,
    mut clicks: MessageReader<PointerClick>,
) {
    let ShopResources {
        keys,
        controls,
        data,
        preferences,
        mut focus,
        mut save,
        mut sounds,
        mut next_screen,
        mut opened,
        wares,
        tabs,
    } = resources;
    let pressed = |action| controls.just_pressed(action, &keys);
    if pressed(GameAction::Back) || pressed(GameAction::Pause) {
        next_screen.set(GameScreen::Playing);
        sounds.push(SoundCue::UiCancel);
        return;
    }
    // The shelves stand side by side: Left and Right walk them.
    let shelves = data.gameplay.shop.tabs.len().max(1);
    let clicked_tab = clicks
        .read()
        .filter_map(|click| tabs.get(click.entity).ok())
        .last()
        .map(|tab| tab.0);
    let shelf = match () {
        _ if pressed(GameAction::MoveLeft) => Some((focus.tab + shelves - 1) % shelves),
        _ if pressed(GameAction::MoveRight) => Some((focus.tab + 1) % shelves),
        _ => clicked_tab.filter(|tab| *tab != focus.tab),
    };
    if let Some(tab) = shelf {
        focus.tab = tab;
        focus.index = 0;
        opened.write(ShelfOpened);
        sounds.push(SoundCue::UiMove);
        return;
    }
    let count = focus.wares.len();
    if count == 0 {
        return;
    }
    let before = focus.index;
    if let Some(ware) = pointer_overs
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
        sounds.push(SoundCue::UiMove);
        return;
    }
    // Interact buys what the focus already stands on, so nothing is bought
    // by the press that reached it.
    if !pressed(GameAction::Interact) && !pressed(GameAction::Confirm) {
        return;
    }
    let Some(bonus) = focus.focused(&data) else {
        return;
    };
    if WareState::of(&data, &save, bonus) != (WareState::OnSale { affordable: true }) {
        sounds.push(SoundCue::UiCancel);
        return;
    }
    let id = bonus.id.clone();
    let slot = save.slot_mut();
    slot.shards = slot.shards.saturating_sub(data.gameplay.shop.price);
    slot.bought.insert(id);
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
    shelves: Query<Entity, With<ShopShelf>>,
    mut opened: MessageReader<ShelfOpened>,
) {
    if opened.read().count() == 0 {
        return;
    }
    open_the_shelf(commands, resources, focus, shelves);
}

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
    price_shards: Query<
        'w,
        's,
        (
            &'static ShopPriceShard,
            &'static mut Node,
            &'static mut ImageNode,
        ),
    >,
    descriptions: Query<'w, 's, &'static mut Description, With<ShopDescription>>,
}

/// Redraws the shelves: what is on show, what each ware costs, and what the
/// one under the focus does.
pub(super) fn update_the_shop(
    (screen, data, save): (Res<State<GameScreen>>, Res<GameData>, Res<PlayerSave>),
    (controls, focus): (Res<ControlBindings>, Res<ShopFocus>),
    parts: ShopParts,
) {
    let ShopParts {
        mut roots,
        mut words,
        mut tabs,
        mut ware_boxes,
        mut price_shards,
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
    let state = |index: usize| {
        focus
            .wares
            .get(index)
            .and_then(|id| data.bonuses.bonus(id))
            .map(|bonus| (bonus, WareState::of(&data, &save, bonus)))
    };
    for (said, mut text, mut color) in &mut words {
        let (written, shade) = match *said {
            ShopWords::Shards => (shards(save.slot().shards), Color::WHITE),
            ShopWords::Key => (controls.primary_label(GameAction::Back), Color::WHITE),
            ShopWords::Tab(index) => (
                shop.tabs.get(index).cloned().unwrap_or_default(),
                if index == focus.tab {
                    Color::WHITE
                } else {
                    MUTED
                },
            ),
            ShopWords::Name(index) => match state(index) {
                Some((bonus, ware)) => (
                    bonus.name.clone(),
                    match ware {
                        WareState::Bought => gold,
                        WareState::Locked => MUTED,
                        WareState::OnSale { .. } if index == focus.index => Color::WHITE,
                        WareState::OnSale { .. } => MUTED,
                    },
                ),
                None => (String::new(), MUTED),
            },
            ShopWords::Price(index) => match state(index).map(|(_, ware)| ware) {
                Some(WareState::Bought) => (String::from("BOUGHT"), gold),
                Some(WareState::Locked) => (shop.locked.clone(), MUTED),
                Some(WareState::OnSale { affordable }) => (
                    shop.price.to_string(),
                    if affordable { Color::WHITE } else { MUTED },
                ),
                None => (String::new(), MUTED),
            },
        };
        text.0 = written;
        color.0 = shade;
    }
    // The shard shows beside a price only, and dims with it when what is
    // in hand does not cover it.
    for (shard, mut node, mut image) in &mut price_shards {
        let (display, alpha) = match state(shard.0).map(|(_, ware)| ware) {
            Some(WareState::OnSale { affordable }) => {
                (Display::Flex, if affordable { 1.0 } else { 0.45 })
            }
            _ => (Display::None, 1.0),
        };
        if node.display != display {
            node.display = display;
        }
        image.color = Color::WHITE.with_alpha(alpha);
    }
    for (tab, mut border) in &mut tabs {
        *border = BorderColor::all(if tab.0 == focus.tab {
            gold
        } else {
            Color::NONE
        });
    }
    for (ware, mut border, mut background, mut outline) in &mut ware_boxes {
        let lit = ware.0 == focus.index;
        let color = match state(ware.0).map(|(_, ware)| ware) {
            Some(WareState::Bought) => gold,
            Some(WareState::OnSale { affordable: true }) => ACTIVE_BORDER,
            _ => MUTED,
        };
        *border = BorderColor::all(if lit {
            color
        } else {
            color.with_alpha(color.alpha() * DIMMED_EDGE_ALPHA)
        });
        *outline = focus_ring(if lit { color } else { Color::NONE });
        background.0 = if lit {
            CARD_HIGHLIGHT_BACKGROUND
        } else {
            CARD_BACKGROUND
        };
    }
    let (text, except) = focus.focused(&data).map_or_else(Default::default, |bonus| {
        let rarity = bonus.rarities.keys().next().copied();
        (
            rarity
                .map(|rarity| bonus.describe(rarity))
                .unwrap_or_default(),
            Some(bonus.id.clone()),
        )
    });
    for mut description in &mut descriptions {
        description.set_if_neq(Description {
            text: text.clone(),
            except: except.clone(),
            font_px: DESCRIPTION_FONT_PX,
        });
    }
}
