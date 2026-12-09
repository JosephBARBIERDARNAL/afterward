use super::*;
use crate::game::{
    bonus_text::Description,
    build_window::BuildFocus,
    ui_motion::FocusBlend,
    ui_style::{
        ACCENT, BODY_PX, BORDER, CAPTION_PX, DIMMED_EDGE_ALPHA, HEADING_PX, PANEL, PanelFrames,
        TEXT, TEXT_MUTED, focus_ring, overlay_root, panel_node,
    },
};
use bevy::{picking::hover::Hovered, text::FontSize};

#[derive(Component)]
pub(super) struct BonusScreenRoot;

/// A selectable box on the bonus screen, also used as the keyboard selection.
#[derive(Component, Clone, Copy, Debug, Eq, PartialEq)]
#[require(Outline)]
pub(super) enum BonusChoice {
    Offer(usize),
    Reroll,
}

impl BonusChoice {
    pub(super) const OFFERS: usize = 3;
    const LAST: usize = Self::OFFERS - 1;

    pub(super) fn previous(self) -> Self {
        match self {
            Self::Offer(index) => Self::Offer(index.saturating_sub(1)),
            Self::Reroll => Self::Offer(Self::LAST),
        }
    }

    pub(super) fn next(self, can_reroll: bool) -> Self {
        match self {
            Self::Offer(index) if index < Self::LAST => Self::Offer(index + 1),
            Self::Offer(_) | Self::Reroll if can_reroll => Self::Reroll,
            choice => choice,
        }
    }
}

/// The words on the reroll button.
#[derive(Component)]
pub(super) struct RerollLabel;

#[derive(Component)]
pub(super) struct BonusSpan {
    index: usize,
    kind: BonusSpanKind,
}

#[derive(Clone, Copy)]
enum BonusSpanKind {
    Rarity,
    Name,
}

/// The spacing around an offer, by its place.
#[derive(Component)]
pub(super) struct OfferHalo(usize);

/// How far an offer's halo stands out from its box, in pixels.
const HALO_PX: f32 = 5.0;

/// The frame of an offer's box, by its place: lit when the focus is on it.
#[derive(Component)]
pub(super) struct OfferFrame(usize);

/// The stripe down an offer's left edge, in the colour of its rarity.
#[derive(Component)]
pub(super) struct OfferStripe(usize);

/// The line marking the reroll when the focus stands on it, as in a list.
#[derive(Component)]
pub(super) struct RerollMark;

/// How wide the rarity stripe and the reroll's line stand.
const STRIPE_PX: f32 = 3.0;
const REROLL_MARK_PX: f32 = 16.0;

#[derive(Component)]
pub(super) struct OfferDescription(usize);

/// Where the bonuses the run already owns are listed, under the offers, so
/// the choice is made knowing the build it joins.
#[derive(Component)]
pub(super) struct OwnedBonuses;

/// An owned bonus listed under the offers, by its place in the build: clicked,
/// it opens the build window on that bonus, described in full.
#[derive(Component)]
#[require(Outline, Hovered)]
pub(super) struct OwnedChip(pub(super) usize);

const DESCRIPTION_FONT_PX: f32 = BODY_PX;

pub(super) fn spawn_bonus_screen(mut commands: Commands, frames: Res<PanelFrames>) {
    commands
        .spawn((overlay_root(), BonusScreenRoot))
        .with_children(|parent| {
            parent
                // Narrow enough that the boxes explaining the focused offer
                // (`glossary.rs`) stand clear of it at the bottom right.
                .spawn(Node {
                    width: percent(48),
                    max_width: px(760),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    row_gap: px(12),
                    ..default()
                })
                .with_children(|parent| {
                    let mut offers = parent.spawn((Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Stretch,
                        row_gap: px(12),
                        column_gap: px(18),
                        ..default()
                    },));
                    offers.with_children(|parent| {
                        for index in 0..BonusChoice::OFFERS {
                            // Keep the spacing around each offer consistent.
                            let mut halo = parent.spawn((
                                Node {
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Stretch,
                                    padding: UiRect::all(px(HALO_PX)),
                                    ..default()
                                },
                                BackgroundColor(Color::NONE),
                                BorderColor::all(Color::NONE),
                                Pickable::IGNORE,
                                OfferHalo(index),
                            ));
                            halo.with_children(|parent| {
                                parent
                                    .spawn((
                                        panel_node(Node {
                                            flex_grow: 1.0,
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            column_gap: px(20),
                                            ..default()
                                        }),
                                        BackgroundColor(Color::NONE),
                                        BorderColor::all(Color::NONE),
                                        BonusChoice::Offer(index),
                                    ))
                                    .with_children(|parent| {
                                        parent.spawn((frames.frame(false), OfferFrame(index)));
                                        parent.spawn((
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: px(6),
                                                top: px(6),
                                                bottom: px(6),
                                                width: px(STRIPE_PX),
                                                ..default()
                                            },
                                            BackgroundColor(TEXT_MUTED),
                                            OfferStripe(index),
                                            Pickable::IGNORE,
                                        ));
                                        parent
                                            .spawn((
                                                Node {
                                                    flex_grow: 1.0,
                                                    min_width: px(0),
                                                    flex_direction: FlexDirection::Column,
                                                    row_gap: px(4),
                                                    ..default()
                                                },
                                                Pickable::IGNORE,
                                            ))
                                            .with_children(|parent| {
                                                // The name stands out in the display
                                                // face, and the words under it are
                                                // read in the regular one (another
                                                // bonus they name in bold).
                                                // The rarity as a tag in the
                                                // default bold, over the name.
                                                parent.spawn(offer_text(18.0)).with_children(
                                                    |parent| {
                                                        parent.spawn(offer_span(
                                                            BonusSpan {
                                                                index,
                                                                kind: BonusSpanKind::Rarity,
                                                            },
                                                            CAPTION_PX,
                                                        ));
                                                        parent.spawn((
                                                            offer_span(
                                                                BonusSpan {
                                                                    index,
                                                                    kind: BonusSpanKind::Name,
                                                                },
                                                                HEADING_PX + 4.0,
                                                            ),
                                                            FontRole::Display,
                                                        ));
                                                    },
                                                );
                                                parent.spawn((
                                                    Pickable::IGNORE,
                                                    Description {
                                                        font_px: DESCRIPTION_FONT_PX,
                                                        ..default()
                                                    },
                                                    OfferDescription(index),
                                                ));
                                            });
                                    });
                            });
                        }
                    });
                    parent
                        .spawn((
                            Node {
                                align_self: AlignSelf::Center,
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: px(12),
                                margin: UiRect::top(px(8)),
                                padding: UiRect::axes(px(8), px(8)),
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                            BorderColor::all(Color::NONE),
                            BonusChoice::Reroll,
                            FocusBlend::default(),
                        ))
                        .with_children(|parent| {
                            parent.spawn((
                                Node {
                                    width: px(0),
                                    height: px(2),
                                    ..default()
                                },
                                BackgroundColor(ACCENT),
                                RerollMark,
                                Pickable::IGNORE,
                            ));
                            parent.spawn((
                                Text::default(),
                                TextFont {
                                    font_size: FontSize::Px(HEADING_PX),
                                    ..default()
                                },
                                TextLayout::justify(Justify::Left),
                                TextColor(TEXT),
                                FontRole::Display,
                                RerollLabel,
                                Pickable::IGNORE,
                            ));
                        });
                    // The build is only shown here: its key (or a click on
                    // one of them) opens the build window over the offers,
                    // where each is described in full.
                    parent.spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            align_items: AlignItems::Center,
                            column_gap: px(6),
                            row_gap: px(6),
                            margin: UiRect::top(px(10)),
                            ..default()
                        },
                        OwnedBonuses,
                    ));
                });
        });
}

/// A text of an offer's box, left-aligned, its words in its spans.
fn offer_text(font_px: f32) -> impl Bundle {
    (
        Text::default(),
        TextFont {
            font_size: FontSize::Px(font_px),
            ..default()
        },
        TextLayout::justify(Justify::Left),
        Pickable::IGNORE,
    )
}

fn offer_span(span: BonusSpan, font_px: f32) -> impl Bundle {
    (
        TextSpan::default(),
        TextFont {
            font_size: FontSize::Px(font_px),
            ..default()
        },
        TextColor(TEXT),
        span,
    )
}

/// Lists the bonuses the run owns as the bonus screen opens, each in the
/// colour of the rarity it was taken at, in the order they were taken.
pub(super) fn list_owned_bonuses(
    mut commands: Commands,
    data: Res<GameData>,
    session: Res<RunSession>,
    lists: Query<Entity, With<OwnedBonuses>>,
) {
    let Ok(list) = lists.single() else {
        return;
    };
    commands.entity(list).despawn_children();
    commands.entity(list).with_children(|list| {
        for (index, (bonus, rarity)) in session.owned(&data).enumerate() {
            list.spawn((
                Node {
                    padding: UiRect::axes(px(8), px(4)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(2)),
                    ..default()
                },
                BackgroundColor(PANEL),
                BorderColor::all(BORDER),
                OwnedChip(index),
            ))
            .with_child((
                Text::new(bonus.name.clone()),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::from(data.bonuses.rarities[rarity].color)),
                FontRole::Display,
                Pickable::IGNORE,
            ));
        }
    });
}

/// A click on an owned bonus opens the build window on it, over the offers;
/// pointing at one rings it, so it reads as something to click.
pub(super) fn open_owned_bonus(
    session: Res<RunSession>,
    mut focus: ResMut<BuildFocus>,
    mut next_screen: ResMut<NextState<GameScreen>>,
    mut sounds: ResMut<SoundQueue>,
    mut rings: Query<(&Hovered, &mut Outline), With<OwnedChip>>,
    mut pointer_clicks: MessageReader<PointerClick>,
    chips: Query<&OwnedChip>,
) {
    for (hovered, mut outline) in &mut rings {
        *outline = focus_ring(if hovered.get() { ACCENT } else { Color::NONE });
    }
    let Some(chip) = pointer_clicks
        .read()
        .filter(|click| click.button == PointerButton::Primary)
        .filter_map(|click| chips.get(click.entity).ok())
        .last()
    else {
        return;
    };
    if session.bonus_chosen_hold_remaining_s > 0.0 {
        return;
    }
    focus.index = chip.0;
    focus.over_the_offers = true;
    next_screen.set(GameScreen::Build);
    sounds.push(SoundCue::UiConfirm);
}

#[derive(SystemParam)]
pub(super) struct BonusScreenResources<'w> {
    screen: Res<'w, State<GameScreen>>,
    session: Res<'w, RunSession>,
    data: Res<'w, GameData>,
}

/// What the screen redraws of each box.
type OfferBox = (
    &'static BonusChoice,
    &'static mut Node,
    &'static mut BorderColor,
    &'static mut BackgroundColor,
    &'static mut Outline,
    &'static mut UiTransform,
);

/// The descriptions, apart from the offer boxes.
type DescriptionsOnly = (Without<BonusChoice>, Without<OfferHalo>);

pub(super) fn update_bonus_screen(
    resources: BonusScreenResources,
    mut halos: Query<(&OfferHalo, &mut Node), Without<BonusChoice>>,
    mut roots: Query<&mut Visibility, With<BonusScreenRoot>>,
    mut boxes: Query<OfferBox>,
    mut labels: Query<(&mut Text, &mut TextColor), With<RerollLabel>>,
    mut spans: Query<(&BonusSpan, &mut TextSpan, &mut TextColor), Without<RerollLabel>>,
    mut descriptions: Query<(&OfferDescription, &mut Description, &mut Node), DescriptionsOnly>,
) {
    let BonusScreenResources {
        screen,
        session,
        data,
    } = resources;
    let visible = *screen.get() == GameScreen::Bonus;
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

    let rerolling = session.bonus_reroll_animation_remaining_s > 0.0;
    let can_reroll = !rerolling && flow::reroll_available(&session, &data);
    let offer = |index: usize| {
        session
            .offered_bonuses
            .get(index)
            .filter(|_| !rerolling)
            .and_then(|offer| Some((data.bonuses.bonus(&offer.id)?, offer.rarity)))
    };
    // A bonus is painted by the rarity it was drawn at, and by nothing else.
    let rarity_color = |index: usize| {
        offer(index).map_or(TEXT_MUTED, |(_, rarity)| {
            Color::from(data.bonuses.rarities[rarity].color)
        })
    };

    // A choice made flares while the screen holds: how far through the hold.
    let hold_s = data.gameplay.room_flow.bonus_chosen_hold_s;
    let picked = (session.bonus_chosen_hold_remaining_s > 0.0 && hold_s > 0.0)
        .then(|| 1.0 - session.bonus_chosen_hold_remaining_s / hold_s);
    let flare = &data.gameplay.effects.bonus_pick;
    for (choice, mut node, mut border, mut background, mut outline, mut transform) in &mut boxes {
        // Nothing left to offer in that place: the box stands down.
        node.display = match choice {
            BonusChoice::Offer(index) if !rerolling && *index >= session.offered_bonuses.len() => {
                Display::None
            }
            _ => Display::Flex,
        };
        // The frames, the stripes and the reroll's line show the focus
        // (`light_the_offers`); a box draws nothing of its own but the flare
        // of a choice made.
        let color = match choice {
            BonusChoice::Offer(index) => rarity_color(*index),
            BonusChoice::Reroll => ACCENT,
        };
        border.set_if_neq(BorderColor::all(Color::NONE));
        background.set_if_neq(BackgroundColor(Color::NONE));
        outline.set_if_neq(focus_ring(Color::NONE));
        transform.scale = Vec2::ONE;
        let Some(progress) = picked else {
            continue;
        };
        if matches!(choice, BonusChoice::Offer(index) if session.chosen_offers.contains(index)) {
            // The box taken swells and settles, washed in its rarity's
            // colour, while a ring of it spreads out from its edge and fades.
            let swell = (progress * std::f32::consts::PI).sin();
            transform.scale = Vec2::splat(1.0 + (flare.pulse_scale - 1.0) * swell);
            background.0 = color.with_alpha(0.3 * (1.0 - progress));
            *outline = Outline {
                width: px(1.0 + 3.0 * (1.0 - progress)),
                offset: px(flare.ring_px * progress),
                color: color.with_alpha(1.0 - progress),
            };
        }
    }
    for (halo, mut node) in &mut halos {
        node.display = if !rerolling && halo.0 >= session.offered_bonuses.len() {
            Display::None
        } else {
            Display::Flex
        };
    }
    for (mut text, mut color) in &mut labels {
        let (content, label_color) = if rerolling {
            let dots = usize::try_from((session.bonus_reroll_animation_remaining_s * 12.0) as i64)
                .unwrap_or(0)
                % 4;
            (format!("REROLLING{}", ".".repeat(dots)), TEXT)
        } else if can_reroll {
            (format!("REROLL   {} LEFT", session.rerolls), TEXT)
        } else {
            (format!("NO REROLL   {} LEFT", session.rerolls), TEXT_MUTED)
        };
        text.0 = content;
        color.0 = label_color;
    }
    for (span, mut text, mut color) in &mut spans {
        let (content, span_color) = match (offer(span.index), span.kind) {
            (None, BonusSpanKind::Name) if rerolling => ("...".to_owned(), TEXT_MUTED),
            (None, _) => (String::new(), TEXT),
            (Some((_, rarity)), BonusSpanKind::Rarity) => (
                format!("{}\n", rarity.to_string().to_uppercase()),
                rarity_color(span.index),
            ),
            (Some((bonus, _)), BonusSpanKind::Name) => (bonus.name.to_uppercase(), TEXT),
        };
        text.0 = content;
        color.0 = span_color;
    }
    for (place, mut description, _) in &mut descriptions {
        let (text, except) = offer(place.0).map_or_else(Default::default, |(bonus, rarity)| {
            (bonus.describe(rarity), Some(bonus.id.clone()))
        });
        description.set_if_neq(Description {
            text,
            except,
            font_px: DESCRIPTION_FONT_PX,
        });
    }
}

/// Lights the offer the focus stands on: its frame in the accent, its
/// rarity stripe at full strength; and marks the reroll with a list's line.
pub(super) fn light_the_offers(
    resources: BonusScreenResources,
    (frames, time): (Res<PanelFrames>, Res<Time<Real>>),
    mut offer_frames: Query<(&OfferFrame, &mut ImageNode)>,
    mut stripes: Query<(&OfferStripe, &mut BackgroundColor)>,
    mut reroll: Query<&mut FocusBlend, With<BonusChoice>>,
    mut marks: Query<&mut Node, With<RerollMark>>,
) {
    let BonusScreenResources {
        screen,
        session,
        data,
    } = resources;
    if *screen.get() != GameScreen::Bonus {
        return;
    }
    let rerolling = session.bonus_reroll_animation_remaining_s > 0.0;
    let can_reroll = !rerolling && flow::reroll_available(&session, &data);
    // Once a choice is made, only the box taken stays lit.
    let picking = session.bonus_chosen_hold_remaining_s > 0.0;
    let lit = |index: usize| {
        if picking {
            session.chosen_offers.contains(&index)
        } else {
            session.selected_choice == BonusChoice::Offer(index)
        }
    };
    for (frame, mut image) in &mut offer_frames {
        let framed = frames.image(lit(frame.0));
        if image.image != framed.image {
            image.image = framed.image;
        }
    }
    for (stripe, mut color) in &mut stripes {
        let rarity = session
            .offered_bonuses
            .get(stripe.0)
            .filter(|_| !rerolling)
            .map_or(TEXT_MUTED, |offer| {
                Color::from(data.bonuses.rarities[offer.rarity].color)
            });
        let shown = if lit(stripe.0) {
            rarity
        } else {
            rarity.with_alpha(rarity.alpha() * DIMMED_EDGE_ALPHA)
        };
        color.set_if_neq(BackgroundColor(shown));
    }
    let on_reroll = can_reroll && !picking && session.selected_choice == BonusChoice::Reroll;
    for mut blend in &mut reroll {
        blend.ease(on_reroll, time.delta_secs());
        for mut node in &mut marks {
            node.width = px(REROLL_MARK_PX * blend.shown());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrow_navigation_walks_offers_then_reroll_only_when_available() {
        assert_eq!(BonusChoice::Offer(0).next(true), BonusChoice::Offer(1));
        assert_eq!(BonusChoice::Offer(1).next(true), BonusChoice::Offer(2));
        assert_eq!(BonusChoice::Offer(2).next(true), BonusChoice::Reroll);
        assert_eq!(BonusChoice::Offer(2).next(false), BonusChoice::Offer(2));
        assert_eq!(BonusChoice::Reroll.next(true), BonusChoice::Reroll);
        assert_eq!(BonusChoice::Reroll.previous(), BonusChoice::Offer(2));
        assert_eq!(BonusChoice::Offer(2).previous(), BonusChoice::Offer(1));
        assert_eq!(BonusChoice::Offer(0).previous(), BonusChoice::Offer(0));
    }
}
