//! The boxes at the bottom right of the screen that explain the bonus under
//! the focus, on the bonus screen and in the build window: one box for each
//! word of `glossary:` (`config/bonuses.yaml`) its description leans on, and
//! one for each other bonus it names. `BonusesConfig::explain` decides what
//! they say, and a term's or a bonus's `demo` plays above its words
//! (`glossary_demo.rs`); a bonus under the focus that has one plays it in a
//! box of its own, first.

use super::*;
use crate::{data::Explanation, game::bonus_text::Description};
use bevy::text::FontSize;

/// How many boxes can stand at once; a description leaning on more words
/// than this explains the first ones it uses.
const BOXES: usize = 4;
const BOX_BACKGROUND: Color = Color::srgba(0.03, 0.035, 0.07, 0.92);

/// The column the boxes stand in, bottom right.
#[derive(Component)]
pub(super) struct Glossary;

pub(super) fn spawn_glossary(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: px(24),
            bottom: px(24),
            width: px(300),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::End,
            row_gap: px(8),
            ..default()
        },
        // Over the screen it explains, and never in the way of its pointer.
        GlobalZIndex(2),
        Pickable::IGNORE,
        Glossary,
    ));
}

/// Stands the boxes for the bonus under the focus, building them again only
/// when that bonus changes: a text laid out while hidden would be measured
/// empty, so the boxes are made fresh rather than shown and hidden.
pub(super) fn update_glossary(
    mut commands: Commands,
    screen: Res<State<GameScreen>>,
    session: Res<RunSession>,
    (build, shop): (Res<build_window::BuildFocus>, Res<shop::ShopFocus>),
    (data, sheets, time): (Res<GameData>, Res<SpriteSheets>, Res<Time<Real>>),
    mut shown: Local<Option<BonusPick>>,
    columns: Query<Entity, With<Glossary>>,
) {
    // The offer the focus stands on, while one is on show.
    let explained = match (*screen.get(), session.selected_choice) {
        (GameScreen::Bonus, bonus_screen::BonusChoice::Offer(index))
            if session.bonus_reroll_animation_remaining_s <= 0.0 =>
        {
            session
                .offered_bonuses
                .get(index)
                .and_then(|offer| Some((data.bonuses.bonus(&offer.id)?, offer.rarity)))
        }
        // The owned bonus the build window's focus stands on.
        (GameScreen::Build, _) => build.focused(&data),
        // The ware the merchant's focus stands on, at its only rarity.
        (GameScreen::Shop, _) => shop
            .focused_id()
            .and_then(|id| data.bonuses.bonus(&id))
            .and_then(|bonus| Some((bonus, *bonus.rarities.keys().next()?))),
        _ => None,
    };
    let explained_pick = explained.map(|(bonus, rarity)| BonusPick::new(&bonus.id, rarity));
    if explained_pick == *shown {
        return;
    }
    *shown = explained_pick;
    let Ok(column) = columns.single() else {
        return;
    };
    commands.entity(column).despawn_children();
    let Some((bonus, rarity)) = explained else {
        return;
    };
    let text = bonus.describe(rarity);
    // A bonus with a demo of its own plays it first, under its name alone:
    // what it does is written on the screen it is explained for.
    let own_demo = bonus.demo.as_ref().map(|demo| {
        (
            &bonus.name,
            String::new(),
            None,
            Color::from(data.bonuses.rarities[rarity].color),
            Some(demo),
        )
    });
    commands.entity(column).with_children(|column| {
        let explained =
            data.bonuses.explain(&text, &bonus.id).into_iter().map(
                |explanation| match explanation {
                    // A word in white, a bonus in the colour of its version told
                    // of: the one the run owns, else the most common one it
                    // comes at.
                    Explanation::Term(term) => (
                        &term.term,
                        term.definition.clone(),
                        None,
                        Color::WHITE,
                        term.demo.as_ref(),
                    ),
                    Explanation::Bonus(named) => {
                        let rarity = session
                            .owned(&data)
                            .find(|(owned, _)| owned.id == named.id)
                            .map(|(_, rarity)| rarity)
                            .or_else(|| named.rarities.keys().next().copied())
                            .unwrap_or(BonusRarity::Common);
                        (
                            &named.name,
                            named.describe(rarity),
                            Some(named.id.clone()),
                            Color::from(data.bonuses.rarities[rarity].color),
                            named.demo.as_ref(),
                        )
                    }
                },
            );
        for (name, definition, except, color, demo) in
            own_demo.into_iter().chain(explained).take(BOXES)
        {
            column
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::axes(px(12), px(8)),
                        border: UiRect::left(px(3)),
                        border_radius: BorderRadius::all(px(4)),
                        ..default()
                    },
                    BackgroundColor(BOX_BACKGROUND),
                    BorderColor::all(color),
                    Pickable::IGNORE,
                ))
                .with_children(|card| {
                    if let Some(demo) = demo {
                        glossary_demo::spawn_demo(card, demo, &sheets, time.elapsed_secs());
                    }
                    card.spawn((
                        Text::new(name.clone()),
                        TextFont {
                            font_size: FontSize::Px(17.0),
                            ..default()
                        },
                        TextColor(color),
                        FontRole::Display,
                        Pickable::IGNORE,
                    ));
                    // A bonus's description names other bonuses in bold; a
                    // term's definition is plain words, whatever it shares
                    // with a bonus's name. Both show the keys of the moves
                    // they name.
                    if !definition.is_empty() {
                        card.spawn((
                            Description {
                                text: definition,
                                except,
                                font_px: 14.0,
                            },
                            Pickable::IGNORE,
                        ));
                    }
                });
        }
    });
}
