use super::*;
use crate::game::{
    bonus_text::Description,
    build_window::BuildFocus,
    ui_style::{
        ACTIVE_BORDER, CARD_BACKGROUND, CARD_HIGHLIGHT_BACKGROUND, DIMMED_EDGE_ALPHA, MUTED,
        focus_ring, key_badge, overlay_root,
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
    /// The key that picks each offer, in the order the boxes stand: there are
    /// as many offers as there are keys.
    pub(super) const KEYS: [GameAction; 3] = [
        GameAction::ChooseFirstBonus,
        GameAction::ChooseSecondBonus,
        GameAction::ChooseThirdBonus,
    ];
    const LAST: usize = Self::KEYS.len() - 1;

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

#[derive(Component, Clone, Copy)]
pub(super) enum BonusLabel {
    Key(GameAction),
    Reroll,
}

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

/// The column the offers stand in: a row of them when they are techniques.
#[derive(Component)]
pub(super) struct OfferColumn;

/// The words of an offer's box, beside its key or, for a technique, under
/// it.
#[derive(Component)]
pub(super) struct OfferWords;

/// The halo an offer stands in, by its place: it breathes round a
/// legendary.
#[derive(Component)]
pub(super) struct OfferHalo(usize);

/// How far an offer's halo stands out from its box, in pixels.
const HALO_PX: f32 = 5.0;

/// One of the sparks running round a legendary offer's halo, by its place
/// among them.
#[derive(Component)]
pub(super) struct LegendarySpark(usize);

/// How many sparks run round a legendary offer, and how big each is, in
/// pixels.
const LEGENDARY_SPARKS: usize = 5;
const SPARK_PX: f32 = 8.0;

/// The rarity and name over an offer's description.
#[derive(Component)]
pub(super) struct OfferHeading;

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

const DESCRIPTION_FONT_PX: f32 = 17.0;

pub(super) fn spawn_bonus_screen(mut commands: Commands) {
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
                    let mut offers = parent.spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Stretch,
                            row_gap: px(12),
                            column_gap: px(18),
                            ..default()
                        },
                        OfferColumn,
                    ));
                    offers.with_children(|parent| {
                        for (index, action) in BonusChoice::KEYS.into_iter().enumerate() {
                            // Each offer stands inside a halo, clear but for
                            // a legendary, whose halo breathes round it.
                            let mut halo = parent.spawn((
                                Node {
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Stretch,
                                    padding: UiRect::all(px(HALO_PX)),
                                    border: UiRect::all(px(2)),
                                    border_radius: BorderRadius::all(px(12)),
                                    ..default()
                                },
                                BackgroundColor(Color::NONE),
                                BorderColor::all(Color::NONE),
                                Pickable::IGNORE,
                                OfferHalo(index),
                            ));
                            halo.with_children(|parent| {
                                for spark in 0..LEGENDARY_SPARKS {
                                    parent.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            width: px(SPARK_PX),
                                            height: px(SPARK_PX),
                                            ..default()
                                        },
                                        UiTransform::default(),
                                        BackgroundColor(Color::NONE),
                                        Visibility::Hidden,
                                        Pickable::IGNORE,
                                        LegendarySpark(spark),
                                    ));
                                }
                                parent
                                    .spawn((
                                        Node {
                                            flex_grow: 1.0,
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            column_gap: px(20),
                                            padding: UiRect::axes(px(18), px(12)),
                                            border: UiRect::all(px(2)),
                                            border_radius: BorderRadius::all(px(8)),
                                            ..default()
                                        },
                                        BackgroundColor(CARD_BACKGROUND),
                                        BorderColor::all(MUTED),
                                        BonusChoice::Offer(index),
                                    ))
                                    .with_children(|parent| {
                                        parent.spawn(key_badge(56.0)).with_child((
                                            Text::default(),
                                            TextFont {
                                                font_size: FontSize::Px(30.0),
                                                ..default()
                                            },
                                            TextColor(Color::WHITE),
                                            BonusLabel::Key(action),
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
                                                OfferWords,
                                            ))
                                            .with_children(|parent| {
                                                // The name stands out in the display
                                                // face, and the words under it are
                                                // read in the regular one (another
                                                // bonus they name in bold).
                                                parent
                                                    .spawn((offer_text(18.0), OfferHeading))
                                                    .with_children(|parent| {
                                                        for (kind, font_size, role) in [
                                                            (
                                                                BonusSpanKind::Rarity,
                                                                15.0,
                                                                FontRole::Regular,
                                                            ),
                                                            (
                                                                BonusSpanKind::Name,
                                                                28.0,
                                                                FontRole::Display,
                                                            ),
                                                        ] {
                                                            parent.spawn(offer_span(
                                                                BonusSpan { index, kind },
                                                                font_size,
                                                                role,
                                                            ));
                                                        }
                                                    });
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
                                column_gap: px(14),
                                margin: UiRect::top(px(12)),
                                padding: UiRect::axes(px(16), px(10)),
                                border: UiRect::all(px(2)),
                                border_radius: BorderRadius::all(px(8)),
                                ..default()
                            },
                            BackgroundColor(CARD_BACKGROUND),
                            BorderColor::all(ACTIVE_BORDER),
                            BonusChoice::Reroll,
                        ))
                        .with_children(|parent| {
                            parent.spawn(key_badge(40.0)).with_child((
                                Text::default(),
                                TextFont {
                                    font_size: FontSize::Px(22.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                BonusLabel::Key(GameAction::RerollBonus),
                                Pickable::IGNORE,
                            ));
                            parent.spawn((
                                Text::default(),
                                TextFont {
                                    font_size: FontSize::Px(20.0),
                                    ..default()
                                },
                                TextLayout::justify(Justify::Left),
                                TextColor(Color::WHITE),
                                BonusLabel::Reroll,
                                Pickable::IGNORE,
                            ));
                        });
                    // The build is only shown here, its key beside it: the
                    // key (or a click on one of them) opens the build window
                    // over the offers, where each is described in full.
                    parent
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: px(10),
                            margin: UiRect::top(px(10)),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn(key_badge(28.0)).with_child((
                                Text::default(),
                                TextFont {
                                    font_size: FontSize::Px(13.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                BonusLabel::Key(GameAction::ShowBuild),
                                Pickable::IGNORE,
                            ));
                            row.spawn((
                                Node {
                                    flex_grow: 1.0,
                                    flex_direction: FlexDirection::Row,
                                    flex_wrap: FlexWrap::Wrap,
                                    align_items: AlignItems::Center,
                                    column_gap: px(6),
                                    row_gap: px(6),
                                    ..default()
                                },
                                OwnedBonuses,
                            ));
                        });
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

fn offer_span(span: BonusSpan, font_px: f32, role: FontRole) -> impl Bundle {
    (
        TextSpan::default(),
        TextFont {
            font_size: FontSize::Px(font_px),
            ..default()
        },
        TextColor(Color::WHITE),
        span,
        role,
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
                    border_radius: BorderRadius::all(px(5)),
                    ..default()
                },
                BackgroundColor(CARD_BACKGROUND),
                BorderColor::all(MUTED),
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
        *outline = focus_ring(if hovered.get() {
            Color::WHITE
        } else {
            Color::NONE
        });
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
    controls: Res<'w, ControlBindings>,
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

/// The column of offers, apart from the boxes and halos in it.
type ColumnOnly = (With<OfferColumn>, Without<BonusChoice>, Without<OfferHalo>);

/// The words of a box, apart from the box and the column it stands in.
type WordsOnly = (
    With<OfferWords>,
    Without<BonusChoice>,
    Without<OfferColumn>,
    Without<OfferHalo>,
);

/// The descriptions, apart from everything else the screen lays out.
type DescriptionsOnly = (
    Without<BonusChoice>,
    Without<OfferColumn>,
    Without<OfferWords>,
    Without<OfferHalo>,
    Without<LegendarySpark>,
);

/// What the screen redraws of each halo.
type Halo = (
    &'static OfferHalo,
    &'static mut Node,
    &'static mut BorderColor,
    &'static mut BackgroundColor,
    &'static ComputedNode,
);

/// What the screen redraws of each spark round a legendary's halo.
type Spark = (
    &'static LegendarySpark,
    &'static ChildOf,
    &'static mut Node,
    &'static mut UiTransform,
    &'static mut BackgroundColor,
    &'static mut Visibility,
);

/// The sparks, apart from everything else the screen lays out.
type SparksOnly = (
    Without<BonusChoice>,
    Without<OfferColumn>,
    Without<OfferWords>,
    Without<OfferHalo>,
);

/// The halos, apart from everything else the screen lays out.
type HalosOnly = (
    Without<BonusChoice>,
    Without<OfferColumn>,
    Without<OfferWords>,
    Without<LegendarySpark>,
);

/// The parts of the screen laid out differently for a choice of techniques:
/// the column of offers, each offer's halo, and each box's words and
/// heading.
#[derive(SystemParam)]
pub(super) struct BonusScreenLayout<'w, 's> {
    columns: Query<'w, 's, &'static mut Node, ColumnOnly>,
    halos: Query<'w, 's, Halo, HalosOnly>,
    sparks: Query<'w, 's, Spark, SparksOnly>,
    words: Query<'w, 's, &'static mut Node, WordsOnly>,
    headings: Query<'w, 's, &'static mut TextLayout, With<OfferHeading>>,
    time: Res<'w, Time<Real>>,
}

pub(super) fn update_bonus_screen(
    resources: BonusScreenResources,
    mut layout: BonusScreenLayout,
    mut roots: Query<&mut Visibility, (With<BonusScreenRoot>, Without<LegendarySpark>)>,
    mut boxes: Query<OfferBox>,
    mut labels: Query<(&BonusLabel, &mut Text, &mut TextColor)>,
    mut spans: Query<(&BonusSpan, &mut TextSpan, &mut TextColor), Without<BonusLabel>>,
    mut descriptions: Query<(&OfferDescription, &mut Description, &mut Node), DescriptionsOnly>,
) {
    let BonusScreenResources {
        screen,
        session,
        data,
        controls,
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
    // A boss's gift is laid out apart: a row of cards in the techniques'
    // colour, nothing to reroll.
    let techniques = session.choosing_techniques(&data);
    let technique_color = Color::from(data.bonuses.paths.technique.color);
    let offer = |index: usize| {
        session
            .offered_bonuses
            .get(index)
            .filter(|_| !rerolling)
            .and_then(|offer| Some((data.bonuses.bonus(&offer.id)?, offer.rarity)))
    };
    // A bonus is painted by the rarity it was drawn at, and by nothing else;
    // a technique by its path.
    let rarity_color = |index: usize| {
        offer(index).map_or(MUTED, |(_, rarity)| {
            if techniques {
                technique_color
            } else {
                Color::from(data.bonuses.rarities[rarity].color)
            }
        })
    };
    let legendary = |index: usize| {
        !techniques && offer(index).is_some_and(|(_, rarity)| rarity == BonusRarity::Legendary)
    };

    for mut column in &mut layout.columns {
        column.flex_direction = if techniques {
            FlexDirection::Row
        } else {
            FlexDirection::Column
        };
    }
    for mut words in &mut layout.words {
        words.align_items = if techniques {
            AlignItems::Center
        } else {
            AlignItems::Stretch
        };
    }
    for mut heading in &mut layout.headings {
        heading.justify = if techniques {
            Justify::Center
        } else {
            Justify::Left
        };
    }

    // A choice made flares while the screen holds: how far through the hold.
    let hold_s = data.gameplay.room_flow.bonus_chosen_hold_s;
    let picked = (session.bonus_chosen_hold_remaining_s > 0.0 && hold_s > 0.0)
        .then(|| 1.0 - session.bonus_chosen_hold_remaining_s / hold_s);
    let flare = &data.gameplay.effects.bonus_pick;
    let now = layout.time.elapsed_secs();
    // How far through its breath a legendary's ring is, 0 to 1 and back, and
    // the quicker shimmer running over its edge and its rarity.
    let breath = 0.5 - 0.5 * (now * std::f32::consts::TAU / flare.glow_period_s.max(0.1)).cos();
    let shimmer = 0.5 + 0.5 * (now * std::f32::consts::TAU * 2.6).sin();
    let technique_background = Color::from(flare.technique_background);
    for (choice, mut node, mut border, mut background, mut outline, mut transform) in &mut boxes {
        let enabled = matches!(choice, BonusChoice::Offer(_)) || can_reroll;
        let lit = enabled && session.selected_choice == *choice;
        // Nothing left to offer in that place, or nothing to reroll in a
        // choice of techniques: the box stands down.
        node.display = match choice {
            BonusChoice::Offer(index) if !rerolling && *index >= session.offered_bonuses.len() => {
                Display::None
            }
            BonusChoice::Reroll if techniques => Display::None,
            _ => Display::Flex,
        };
        if let BonusChoice::Offer(_) = choice {
            node.flex_direction = if techniques {
                FlexDirection::Column
            } else {
                FlexDirection::Row
            };
            node.min_height = if techniques {
                px(flare.technique_card_px)
            } else {
                Val::Auto
            };
            node.row_gap = px(16);
            node.padding = if techniques {
                UiRect::axes(px(20), px(24))
            } else {
                UiRect::axes(px(18), px(12))
            };
            node.border = UiRect::all(px(if techniques { 3 } else { 2 }));
            node.border_radius = BorderRadius::all(px(if techniques { 2 } else { 8 }));
        }
        // A box keeps its rarity's colour either way, and only comes up to
        // full strength, ringed, under the focus.
        let color = match choice {
            BonusChoice::Offer(index) => rarity_color(*index),
            BonusChoice::Reroll if can_reroll => ACTIVE_BORDER,
            BonusChoice::Reroll => MUTED,
        };
        *border = BorderColor::all(if lit {
            color
        } else {
            color.with_alpha(color.alpha() * DIMMED_EDGE_ALPHA)
        });
        *outline = focus_ring(if lit { color } else { Color::NONE });
        background.0 = match (techniques && matches!(choice, BonusChoice::Offer(_)), lit) {
            (true, true) => technique_background.mix(&technique_color, 0.12),
            (true, false) => technique_background,
            (false, true) => CARD_HIGHLIGHT_BACKGROUND,
            (false, false) => CARD_BACKGROUND,
        };
        transform.scale = Vec2::ONE;
        // A legendary is a big deal: its edge shimmers white, it swells a
        // touch and warms, while its halo breathes round it.
        if matches!(choice, BonusChoice::Offer(index) if legendary(*index)) {
            *border = BorderColor::all(color.mix(&Color::WHITE, 0.45 * shimmer));
            background.0 = background.0.mix(&color, 0.06 + 0.08 * breath);
            transform.scale = Vec2::splat(1.0 + 0.012 * breath);
        }
        let Some(progress) = picked else {
            continue;
        };
        if matches!(choice, BonusChoice::Offer(index) if session.chosen_offers.contains(index)) {
            // The box taken swells and settles, washed in its rarity's
            // colour, while a ring of it spreads out from its edge and fades.
            let swell = (progress * std::f32::consts::PI).sin();
            transform.scale = Vec2::splat(1.0 + (flare.pulse_scale - 1.0) * swell);
            *border = BorderColor::all(color);
            background.0 = CARD_HIGHLIGHT_BACKGROUND.mix(&color, 0.3 * (1.0 - progress));
            *outline = Outline {
                width: px(1.0 + 3.0 * (1.0 - progress)),
                offset: px(flare.ring_px * progress),
                color: color.with_alpha(1.0 - progress),
            };
        } else {
            // The others step back.
            *border = BorderColor::all(
                color.with_alpha(color.alpha() * DIMMED_EDGE_ALPHA * (1.0 - progress)),
            );
            *outline = focus_ring(Color::NONE);
            background.0 = CARD_BACKGROUND;
        }
    }
    for (halo, mut node, mut border, mut background, _) in &mut layout.halos {
        // A boss's techniques share the row out between them, halo and all;
        // a halo with nothing to offer stands down with its box.
        node.flex_basis = if techniques { px(0) } else { Val::Auto };
        node.flex_grow = if techniques { 1.0 } else { 0.0 };
        node.display = if !rerolling && halo.0 >= session.offered_bonuses.len() {
            Display::None
        } else {
            Display::Flex
        };
        let color = rarity_color(halo.0);
        let lit = session.selected_choice == BonusChoice::Offer(halo.0);
        let (edge, fill) = match picked {
            None if legendary(halo.0) => (
                color.with_alpha(0.25 + 0.65 * breath),
                color.with_alpha(0.06 + 0.16 * breath),
            ),
            // A technique, the boss's gift, stands haloed in gold either
            // way, brighter under the focus.
            None if techniques => (
                color.with_alpha(if lit { 0.8 } else { 0.3 }),
                color.with_alpha(if lit { 0.1 } else { 0.04 }),
            ),
            _ => (Color::NONE, Color::NONE),
        };
        border.set_all(edge);
        background.0 = fill;
    }
    // The sparks run round a legendary's halo, evenly spaced, turning and
    // twinkling as they go.
    let lap = (now / flare.spark_lap_s.max(0.1)).fract();
    for (spark, child_of, mut node, mut transform, mut background, mut visibility) in
        &mut layout.sparks
    {
        let Ok((halo, _, _, _, computed)) = layout.halos.get(child_of.parent()) else {
            continue;
        };
        let shown = legendary(halo.0) && picked.is_none();
        visibility.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if !shown {
            continue;
        }
        let size = computed.size * computed.inverse_scale_factor;
        let perimeter = 2.0 * (size.x + size.y);
        let along = (lap + spark.0 as f32 / LEGENDARY_SPARKS as f32).fract() * perimeter;
        // Clockwise from the top left corner, along the halo's edge.
        let at = if along < size.x {
            Vec2::new(along, 0.0)
        } else if along < size.x + size.y {
            Vec2::new(size.x, along - size.x)
        } else if along < 2.0 * size.x + size.y {
            Vec2::new(2.0 * size.x + size.y - along, size.y)
        } else {
            Vec2::new(0.0, perimeter - along)
        };
        node.left = px(at.x - SPARK_PX / 2.0);
        node.top = px(at.y - SPARK_PX / 2.0);
        transform.rotation = Rot2::radians(now * 5.0 + spark.0 as f32);
        let twinkle = 0.6 + 0.4 * (now * 9.0 + spark.0 as f32 * 1.7).sin();
        background.0 = rarity_color(halo.0)
            .mix(&Color::WHITE, 0.5 * twinkle)
            .with_alpha(twinkle);
    }
    for (label, mut text, mut color) in &mut labels {
        let (content, label_color) = match label {
            BonusLabel::Key(GameAction::RerollBonus) => (
                controls.primary_label(GameAction::RerollBonus),
                if can_reroll { Color::WHITE } else { MUTED },
            ),
            BonusLabel::Key(action) => (controls.primary_label(*action), Color::WHITE),
            BonusLabel::Reroll if rerolling => {
                let dots =
                    usize::try_from((session.bonus_reroll_animation_remaining_s * 12.0) as i64)
                        .unwrap_or(0)
                        % 4;
                (format!("REROLLING{}", ".".repeat(dots)), Color::WHITE)
            }
            BonusLabel::Reroll if can_reroll => (
                format!("REROLL   @ {} remaining", session.rerolls),
                Color::WHITE,
            ),
            BonusLabel::Reroll => (
                format!("REROLL UNAVAILABLE   @ {} remaining", session.rerolls),
                MUTED,
            ),
        };
        text.0 = content;
        color.0 = label_color;
    }
    for (span, mut text, mut color) in &mut spans {
        let (content, span_color) = match (offer(span.index), span.kind) {
            (None, BonusSpanKind::Name) if rerolling => ("...".to_owned(), MUTED),
            (None, _) => (String::new(), Color::WHITE),
            // A technique is no bonus drawn at a rarity: only its name.
            (Some(_), BonusSpanKind::Rarity) if techniques => (String::new(), Color::WHITE),
            // A legendary's rarity shimmers with its edge.
            (Some((_, rarity)), BonusSpanKind::Rarity) => (
                format!("{}\n", rarity.to_string().to_uppercase()),
                if legendary(span.index) {
                    rarity_color(span.index).mix(&Color::WHITE, 0.6 * shimmer)
                } else {
                    rarity_color(span.index)
                },
            ),
            (Some((bonus, _)), BonusSpanKind::Name) if techniques => {
                (bonus.name.to_uppercase(), technique_color)
            }
            (Some((bonus, _)), BonusSpanKind::Name) => (bonus.name.clone(), Color::WHITE),
        };
        text.0 = content;
        color.0 = span_color;
    }
    for (place, mut description, mut node) in &mut descriptions {
        node.justify_content = if techniques {
            JustifyContent::Center
        } else {
            JustifyContent::Start
        };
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
