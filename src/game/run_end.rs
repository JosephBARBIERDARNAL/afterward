//! The screen a run ends on, summed up and paid out
//! (`progression.summary` of `config/gameplay.yaml`).
//!
//! The run's numbers stand in the menu's table (`stats/view.rs`) and the
//! experience it earned runs into a bar under them. Nothing lands at once:
//! the rooms count up, then the enemies, and only then does the bar set off,
//! so the payoff has a beat of its own. A level reached along the way fills
//! the bar over its own edge, shakes it, flares its frame, throws specks off
//! it and lifts what the level paid off it; a run that reaches several is
//! heard a semitone higher each time.
//!
//! The hero stands to the left of it all, bare-faced and larger than they
//! are in a room, and flares at every level. The main action button runs the
//! whole thing out at once, and presses Continue once it has run out.

use super::*;
use crate::{
    data::RunSummaryConfig,
    game::{
        progression::RunReward,
        ui_style::{CARD_BACKGROUND, DESCRIPTION_COLOR, MUTED},
    },
};
use bevy::text::FontSize;

/// The bar's height, and how tall the trough's frame is drawn.
const BAR_HEIGHT_PX: f32 = 28.0;
const BAR_BORDER_PX: f32 = 2.0;
/// How wide the level stands to the left of the bar, so bars of different
/// levels start in the same place.
const LEVEL_WIDTH_PX: f32 = 105.0;
/// The clip the hero stands in, bare-faced: the mask was left where the run
/// fell.
const HERO_SHEET: &str = "player_bare_idle";
/// A speck thrown off the bar as a level lands.
const SPECKS_PER_LEVEL: usize = 14;
const SPECK_PX: f32 = 3.0;
const SPECK_LIFE_S: f32 = 0.7;
const SPECK_RISE_PX: f32 = 46.0;
/// How far a semitone is, which each level in a chain is heard higher by.
const SEMITONE: f32 = 1.059_463_1;
/// How many levels of one run-out are heard apart: past this, every level is
/// heard an octave over the first.
pub(super) const LEVEL_CHAIN: u32 = 12;

/// Everything the run-end screen stands up outside the menu's card: the
/// hero, and the line saying which key goes on.
#[derive(Component)]
pub(super) struct RunEndOverlay;

/// What the hero's body and their light are laid in, which swells at a
/// level.
#[derive(Component)]
pub(super) struct RunEndStand;

#[derive(Component)]
pub(super) struct RunEndHero;

/// The white that washes over the hero as a level lands.
#[derive(Component)]
pub(super) struct HeroFlare;

#[derive(Component)]
pub(super) struct RunEndPrompt;

/// A number of the table that counts up from nothing to what it reached.
#[derive(Component, Clone, Copy)]
pub(crate) struct Counting {
    pub(crate) to: u64,
    /// Where in the run-out it counts: the rooms first, then the enemies.
    pub(crate) place: u8,
}

/// The experience panel under the table, and each of its pieces.
#[derive(Component)]
pub(super) struct ExperienceLevel;
#[derive(Component)]
pub(super) struct ExperienceBar;
#[derive(Component)]
pub(super) struct ExperienceTrough;
#[derive(Component)]
pub(super) struct ExperienceFill;
#[derive(Component)]
pub(super) struct ExperienceReading;
#[derive(Component)]
pub(super) struct ExperienceTotal;

/// What a level reached lifts off the bar, and the specks it throws.
#[derive(Component)]
pub(super) struct LevelLabel {
    elapsed_s: f32,
    life_s: f32,
}

#[derive(Component)]
pub(super) struct Speck {
    elapsed_s: f32,
    /// Where it sets off from inside the bar, and how it drifts as it rises.
    from: Vec2,
    drift: f32,
}

/// How far the screen has run out, and what it has already said.
#[derive(Resource, Default)]
pub(super) struct RunEndTally {
    elapsed_s: f32,
    /// The last level the bar has announced; the ones before it have had
    /// their sound, their shake and their label.
    announced: u16,
    /// What is left of the shake and of the frame's flare.
    shake_s: f32,
    flare_s: f32,
    /// How many levels this run-out has already been heard announcing, which
    /// pitches the next one up.
    heard: u32,
    /// The whole thing has been run out, by waiting or by a press.
    pub(super) finished: bool,
}

impl RunEndTally {
    /// Whether the bar has set off and is still running in: what the
    /// walkthrough tells its shots apart by.
    pub(super) fn filling(&self, summary: &RunSummaryConfig) -> bool {
        !self.finished && self.elapsed_s >= Self::fill_from_s(summary)
    }

    /// When the bar sets off: after both numbers have counted up.
    fn fill_from_s(summary: &RunSummaryConfig) -> f32 {
        summary.count_gap_s * 3.0 + summary.count_s * 2.0
    }

    /// How long the bar takes to run in `levels` levels' worth of experience.
    fn fill_s(summary: &RunSummaryConfig, levels: f32) -> f32 {
        (levels / summary.fill_per_s.max(f32::EPSILON)).max(summary.fill_min_s)
    }
}

/// A number on its way up, written whole and never below nothing.
fn whole(value: f32) -> u64 {
    u64::try_from(value.round() as i64).unwrap_or(0)
}

/// How far a run's experience carries the bar, counted in levels: what is
/// left of the level it starts in, the whole levels it crosses, and how far
/// into the last one it ends.
fn levels_travelled(reward: &RunReward) -> f32 {
    if reward.gained == 0 {
        return 0.0;
    }
    if reward.to.level == reward.from.level {
        return (reward.to.fraction() - reward.from.fraction()).max(0.0);
    }
    let between = f32::from(reward.to.level - reward.from.level - 1);
    (1.0 - reward.from.fraction()) + between + reward.to.fraction()
}

/// Where the bar stands `travelled` levels into the run: the level it has
/// reached, and how full it stands in it.
fn bar_at(reward: &RunReward, travelled: f32) -> (u16, f32) {
    let mut level = reward.from.level;
    let mut filled = reward.from.fraction();
    let mut left = travelled;
    while level < reward.to.level {
        let to_the_next = 1.0 - filled;
        if left < to_the_next {
            break;
        }
        left -= to_the_next;
        level += 1;
        filled = 0.0;
    }
    (level, (filled + left).min(1.0))
}

/// Stands the hero and the line that goes on beside the menu's card, and
/// sets the run-out off from the top.
pub(super) fn open_the_run_end(
    mut commands: Commands,
    data: Res<GameData>,
    sheets: Res<SpriteSheets>,
    controls: Res<ControlBindings>,
    mut tally: ResMut<RunEndTally>,
) {
    *tally = RunEndTally {
        announced: 0,
        ..default()
    };
    let summary = &data.gameplay.progression.summary;
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                ..default()
            },
            GlobalZIndex(2),
            Pickable::IGNORE,
            RunEndOverlay,
        ))
        .with_children(|overlay| {
            // The hero stands bare-faced at the left edge, the mask left
            // where the run fell, larger than they ever stand in a room.
            if let Some(sheet) = sheets.0.get(HERO_SHEET) {
                let size = sheet.frame_size * summary.hero_scale;
                overlay
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: percent(0),
                            bottom: percent(14),
                            width: px(size.x),
                            height: px(size.y),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        UiTransform::default(),
                        RunEndStand,
                        Pickable::IGNORE,
                    ))
                    .with_children(|stand| {
                        // The wash a level lands with, behind the body.
                        stand.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                width: percent(62),
                                height: percent(62),
                                border_radius: BorderRadius::MAX,
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                            HeroFlare,
                            Pickable::IGNORE,
                        ));
                        stand.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                width: percent(100),
                                height: percent(100),
                                ..default()
                            },
                            ImageNode {
                                image: sheet.image.clone(),
                                texture_atlas: Some(TextureAtlas {
                                    layout: sheet.layout.clone(),
                                    index: 0,
                                }),
                                ..default()
                            },
                            RunEndHero,
                            Pickable::IGNORE,
                        ));
                    });
            }
            // The line that says how to go on, under everything else.
            overlay.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    right: px(0),
                    bottom: px(22),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Text::new(format!(
                    "Press {} to continue",
                    controls.primary_label(GameAction::Confirm)
                )),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(DESCRIPTION_COLOR.with_alpha(0.65)),
                TextLayout::justify(Justify::Center),
                FontRole::Italic,
                RunEndPrompt,
                Pickable::IGNORE,
            ));
        });
}

pub(super) fn close_the_run_end(
    mut commands: Commands,
    overlays: Query<Entity, With<RunEndOverlay>>,
) {
    for overlay in &overlays {
        commands.entity(overlay).despawn();
    }
}

/// Lays the experience bar out under the table, with nothing in it yet:
/// `show_the_run_end` dresses it every frame, so the menu is never rebuilt
/// under an animation.
pub(super) fn spawn_experience_panel(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(12),
                // Room over the bar for the label a level lifts off it, so
                // it never rises into the table.
                margin: UiRect::top(px(32)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(24.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                FontRole::Display,
                Node {
                    width: px(LEVEL_WIDTH_PX),
                    padding: UiRect::left(px(24)),
                    flex_shrink: 0.0,
                    ..default()
                },
                ExperienceLevel,
                Pickable::IGNORE,
            ));
            // The bar, which shakes as a whole when a level lands.
            panel
                .spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        min_width: px(0),
                        height: px(BAR_HEIGHT_PX),
                        ..default()
                    },
                    UiTransform::default(),
                    ExperienceBar,
                    Pickable::IGNORE,
                ))
                .with_children(|bar| {
                    bar.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0),
                            right: px(0),
                            top: px(0),
                            bottom: px(0),
                            border: UiRect::all(px(BAR_BORDER_PX)),
                            border_radius: BorderRadius::all(px(5)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(CARD_BACKGROUND),
                        BorderColor::all(MUTED),
                        ExperienceTrough,
                        Pickable::IGNORE,
                    ))
                    .with_children(|trough| {
                        trough.spawn((
                            Node {
                                width: percent(0),
                                height: percent(100),
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                            ExperienceFill,
                            Pickable::IGNORE,
                        ));
                        trough
                            .spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    width: percent(100),
                                    height: percent(100),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ))
                            .with_child((
                                Text::new(""),
                                TextFont {
                                    font_size: FontSize::Px(18.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                TextShadow {
                                    offset: Vec2::ONE,
                                    color: Color::srgba(0.0, 0.0, 0.0, 0.8),
                                },
                                ExperienceReading,
                                Pickable::IGNORE,
                            ));
                    });
                });
            // What the run earned, standing off the bar's right end, turned.
            panel.spawn((
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(26.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                FontRole::BoldItalic,
                TextLayout::no_wrap().with_justify(Justify::Right),
                Node {
                    min_width: px(160),
                    flex_shrink: 0.0,
                    ..default()
                },
                UiTransform::default(),
                ExperienceTotal,
                Pickable::IGNORE,
            ));
        });
}

/// What the run-end screen reads and writes each frame.
#[derive(SystemParam)]
pub(super) struct RunEndScreen<'w, 's> {
    commands: Commands<'w, 's>,
    time: Res<'w, Time<Real>>,
    data: Res<'w, GameData>,
    reward: Res<'w, RunReward>,
    tally: ResMut<'w, RunEndTally>,
    sounds: ResMut<'w, SoundQueue>,
    /// The sound of the bar filling, cut off the moment it stands still.
    filling_sound: Query<'w, 's, Entity, With<audio::ExperienceSound>>,
}

/// The experience total beside the bar, which is written and turned.
type TotalReading = (&'static mut Text, &'static mut UiTransform);
/// Each piece of writing is picked out on its own, so no two of these
/// queries ever reach the same text.
type LevelOnly = (
    With<ExperienceLevel>,
    Without<ExperienceReading>,
    Without<ExperienceTotal>,
    Without<Counting>,
);
type ReadingOnly = (
    With<ExperienceReading>,
    Without<ExperienceLevel>,
    Without<ExperienceTotal>,
    Without<Counting>,
);
type TotalOnly = (
    With<ExperienceTotal>,
    Without<ExperienceLevel>,
    Without<ExperienceReading>,
    Without<ExperienceBar>,
    Without<Counting>,
);
type CountingOnly = (
    Without<ExperienceLevel>,
    Without<ExperienceReading>,
    Without<ExperienceTotal>,
);
/// The bar, which is shaken where it stands and hung with what a level paid.
type ShakenBar = (Entity, &'static mut UiTransform);
type BarOnly = (With<ExperienceBar>, Without<ExperienceTotal>);

/// Everything the bar's own pieces are dressed through.
#[derive(SystemParam)]
pub(super) struct ExperienceWidgets<'w, 's> {
    levels: Query<'w, 's, &'static mut Text, LevelOnly>,
    bars: Query<'w, 's, ShakenBar, BarOnly>,
    troughs: Query<'w, 's, &'static mut BorderColor, With<ExperienceTrough>>,
    fills: Query<'w, 's, (&'static mut Node, &'static mut BackgroundColor), With<ExperienceFill>>,
    readings: Query<'w, 's, &'static mut Text, ReadingOnly>,
    totals: Query<'w, 's, TotalReading, TotalOnly>,
    counters: Query<'w, 's, (&'static Counting, &'static mut Text), CountingOnly>,
}

/// Runs the screen out: the two numbers, then the bar, the levels it
/// reaches, and the hero beside it.
pub(super) fn show_the_run_end(screen: RunEndScreen, mut widgets: ExperienceWidgets) {
    let RunEndScreen {
        mut commands,
        time,
        data,
        reward,
        mut tally,
        mut sounds,
        filling_sound,
    } = screen;
    let summary = &data.gameplay.progression.summary;
    let travel = levels_travelled(&reward);
    let fill_from_s = RunEndTally::fill_from_s(summary);
    let fill_s = RunEndTally::fill_s(summary, travel);
    let ends_at_s = fill_from_s + fill_s;
    tally.elapsed_s += time.delta_secs();
    if tally.finished {
        tally.elapsed_s = tally.elapsed_s.max(ends_at_s);
    } else if tally.elapsed_s >= ends_at_s {
        tally.finished = true;
    }
    // The recording runs far longer than the fill, so it is cut off rather
    // than left droning over a bar that stands still.
    if tally.finished {
        for sound in &filling_sound {
            commands.entity(sound).despawn();
        }
    }
    let now = tally.elapsed_s;

    // The rooms count up, then the enemies, each over `count_s`.
    for (counting, mut text) in &mut widgets.counters {
        let from_s = summary.count_gap_s * f32::from(counting.place + 1)
            + summary.count_s * f32::from(counting.place);
        let done = ((now - from_s) / summary.count_s.max(f32::EPSILON)).clamp(0.0, 1.0);
        // Slow onto the mark, so the last few tick by rather than blur past.
        let eased = 1.0 - (1.0 - done).powi(3);
        let shown = whole(counting.to as f32 * eased).to_string();
        if text.0 != shown {
            text.0 = shown;
        }
    }

    // The bar sets off once both numbers stand.
    let running = (now - fill_from_s) / fill_s.max(f32::EPSILON);
    if now >= fill_from_s && now - time.delta_secs() < fill_from_s && reward.gained > 0 {
        sounds.push(SoundCue::ExperienceGained);
    }
    let run_in = running.clamp(0.0, 1.0);
    let (level, filled) = bar_at(&reward, travel * run_in);

    // A level landed: heard, shaken, flared, and said.
    let mut landed = Vec::new();
    while tally.announced < level.saturating_sub(reward.from.level) {
        tally.announced += 1;
        landed.push(reward.from.level + tally.announced);
    }
    let mut speck_from = None;
    for reached in landed {
        sounds.push(SoundCue::LevelUp(tally.heard));
        tally.heard += 1;
        tally.shake_s = summary.shake_s;
        tally.flare_s = summary.flare_s;
        speck_from = Some(reached);
    }
    tally.shake_s = (tally.shake_s - time.delta_secs()).max(0.0);
    tally.flare_s = (tally.flare_s - time.delta_secs()).max(0.0);

    // Just after a level, the bar runs over its own edge and settles back.
    let since_level_s = summary.shake_s - tally.shake_s;
    let overfilled = if tally.shake_s > 0.0 && since_level_s < summary.overfill_s {
        let settling = (since_level_s / summary.overfill_s.max(f32::EPSILON)).clamp(0.0, 1.0);
        (1.0 + summary.overfill) * (1.0 - settling) + filled * settling
    } else {
        filled
    };

    let bar_color = Color::from(summary.bar_color);
    let glow = Color::from(summary.bar_glow);
    for (mut node, mut color) in &mut widgets.fills {
        node.width = percent((overfilled.clamp(0.0, 1.06) * 100.0).min(100.0));
        color.set_if_neq(BackgroundColor(bar_color));
    }
    for mut border in &mut widgets.troughs {
        let flare = tally.flare_s / summary.flare_s.max(f32::EPSILON);
        border.set_if_neq(BorderColor::all(Color::from(
            MUTED.to_linear().mix(&glow.to_linear(), flare),
        )));
    }
    for mut text in &mut widgets.levels {
        let reading = format!("LVL {level}");
        if text.0 != reading {
            text.0 = reading;
        }
    }
    for mut text in &mut widgets.readings {
        let costs = data.gameplay.progression.level_cost(level);
        let reading = if costs == 0 {
            String::from("MAX")
        } else {
            format!("{} / {costs}", whole(filled * costs as f32))
        };
        if text.0 != reading {
            text.0 = reading;
        }
    }
    for (mut text, mut turn) in &mut widgets.totals {
        let shown = whole(reward.gained as f32 * run_in);
        let reading = format!("+{shown} XP");
        if text.0 != reading {
            text.0 = reading;
        }
        turn.rotation = Rot2::degrees(summary.total_turn_deg);
    }

    // The bar shakes where it stands, and throws its specks.
    let shaking = tally.shake_s / summary.shake_s.max(f32::EPSILON);
    for (bar, mut turn) in &mut widgets.bars {
        let swing = (tally.shake_s * 54.0).sin() * summary.shake_px * shaking;
        turn.translation = Val2::px(swing, 0.0);
        let Some(reached) = speck_from else {
            continue;
        };
        commands.entity(bar).with_children(|above| {
            for reward_label in data.gameplay.progression.rewards_of(reached) {
                above.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(50),
                        bottom: px(BAR_HEIGHT_PX),
                        ..default()
                    },
                    Text::new(reward_label),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(Color::from(summary.level_color)),
                    FontRole::BoldItalic,
                    LevelLabel {
                        elapsed_s: 0.0,
                        life_s: summary.label_s,
                    },
                    UiTransform::default(),
                    Pickable::IGNORE,
                ));
            }
            for speck in 0..SPECKS_PER_LEVEL {
                let along = (speck as f32 + 0.5) / SPECKS_PER_LEVEL as f32;
                above.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(along * 100.0),
                        bottom: px(0),
                        width: px(SPECK_PX),
                        height: px(SPECK_PX),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(glow),
                    Speck {
                        elapsed_s: 0.0,
                        from: Vec2::new(along, 0.0),
                        // Fanned out from the middle, the outer ones further.
                        drift: (along - 0.5) * 2.0,
                    },
                    UiTransform::default(),
                    Pickable::IGNORE,
                ));
            }
        });
    }
}

/// Plays the hero's idle beside the card, and washes them in light at every
/// level.
pub(super) fn show_the_hero(
    time: Res<Time<Real>>,
    sheets: Res<SpriteSheets>,
    data: Res<GameData>,
    tally: Res<RunEndTally>,
    mut heroes: Query<&mut ImageNode, With<RunEndHero>>,
    mut flares: Query<&mut BackgroundColor, With<HeroFlare>>,
    mut stands: Query<&mut UiTransform, With<RunEndStand>>,
) {
    let Some(sheet) = sheets.0.get(HERO_SHEET) else {
        return;
    };
    let summary = &data.gameplay.progression.summary;
    let played = usize::try_from((time.elapsed_secs() * sheet.fps) as i64).unwrap_or(0);
    let frame = played % sheet.frames.max(1);
    for mut image in &mut heroes {
        if let Some(atlas) = &mut image.texture_atlas
            && atlas.index != frame
        {
            atlas.index = frame;
        }
    }
    // A level washes light over the body and swells it, settling back.
    let flare = tally.flare_s / summary.flare_s.max(f32::EPSILON);
    for mut color in &mut flares {
        color.set_if_neq(BackgroundColor(Color::srgba(
            0.85,
            0.92,
            1.0,
            0.5 * flare * flare,
        )));
    }
    for mut turn in &mut stands {
        turn.scale = Vec2::splat(1.0 + 0.07 * flare);
    }
}

/// Lifts a level's reward off the bar and lets its specks rise and fade.
pub(super) fn show_what_a_level_paid(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut labels: Query<(
        Entity,
        &mut LevelLabel,
        &mut UiTransform,
        &mut TextColor,
        &mut Node,
    )>,
    mut specks: Query<
        (Entity, &mut Speck, &mut UiTransform, &mut BackgroundColor),
        Without<LevelLabel>,
    >,
) {
    let dt = time.delta_secs();
    for (entity, mut label, mut turn, mut color, mut node) in &mut labels {
        label.elapsed_s += dt;
        let done = (label.elapsed_s / label.life_s.max(f32::EPSILON)).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - done).powi(3);
        node.bottom = px(BAR_HEIGHT_PX + 2.0 + 16.0 * eased);
        // Centered on the bar, then fading over the second half.
        turn.translation = Val2::percent(-50.0, 0.0);
        color.0.set_alpha(((1.0 - done) * 2.0).min(1.0));
        if done >= 1.0 {
            commands.entity(entity).despawn();
        }
    }
    for (entity, mut speck, mut turn, mut color) in &mut specks {
        speck.elapsed_s += dt;
        let done = (speck.elapsed_s / SPECK_LIFE_S).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - done).powi(2);
        turn.translation = Val2::px(
            speck.drift * 26.0 * eased,
            -(SPECK_RISE_PX * eased) - speck.from.y,
        );
        color.0.set_alpha(1.0 - done);
        if done >= 1.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// The main action button runs the whole screen out at once rather than
/// pressing Continue, until it has run out. The press is taken here so the
/// menu never sees it.
pub(super) fn skip_the_run_end(
    data: Res<GameData>,
    controls: Res<ControlBindings>,
    reward: Res<RunReward>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut tally: ResMut<RunEndTally>,
    mut sounds: ResMut<SoundQueue>,
) {
    if tally.finished {
        return;
    }
    if !controls.just_pressed(GameAction::Confirm, &keys)
        && !controls.just_pressed(GameAction::Interact, &keys)
    {
        return;
    }
    let summary = &data.gameplay.progression.summary;
    tally.finished = true;
    tally.elapsed_s =
        RunEndTally::fill_from_s(summary) + RunEndTally::fill_s(summary, levels_travelled(&reward));
    // Every level still to land is heard as one, not as a run of them.
    if reward.to.level > reward.from.level + tally.announced {
        sounds.push(SoundCue::LevelUp(tally.heard));
        tally.heard += 1;
        tally.shake_s = summary.shake_s;
        tally.flare_s = summary.flare_s;
    }
    keys.clear();
}

/// How far a level's sound is pitched up for the `heard`th level of one
/// run-out: a semitone each.
pub(super) fn level_up_speed(heard: u32) -> f32 {
    SEMITONE.powi(i32::try_from(heard.min(LEVEL_CHAIN)).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::progression::Standing;

    fn standing(level: u16, into_level: u64, level_costs: u64) -> Standing {
        Standing {
            level,
            into_level,
            level_costs,
        }
    }

    #[test]
    fn the_bar_runs_from_where_it_stood_through_every_level_it_reaches() {
        // Half a level in, three levels' worth earned, ending a quarter in.
        let reward = RunReward {
            gained: 900,
            from: standing(4, 200, 400),
            to: standing(7, 100, 400),
        };
        let travelled = levels_travelled(&reward);
        assert!(
            (travelled - 2.75).abs() < 1e-4,
            "half of the first, two whole, a quarter of the last: {travelled}"
        );
        assert_eq!(bar_at(&reward, 0.0), (4, 0.5), "it sets off where it stood");
        assert_eq!(bar_at(&reward, 0.5), (5, 0.0), "the first level lands");
        assert_eq!(bar_at(&reward, 1.5), (6, 0.0));
        assert_eq!(
            bar_at(&reward, travelled),
            (7, 0.25),
            "and ends where it ends"
        );

        // A run that reaches no level at all only creeps along its own bar.
        let short = RunReward {
            gained: 40,
            from: standing(4, 200, 400),
            to: standing(4, 240, 400),
        };
        assert!((levels_travelled(&short) - 0.1).abs() < 1e-4);
        assert_eq!(bar_at(&short, levels_travelled(&short)), (4, 0.6));
    }

    #[test]
    fn a_chain_of_levels_is_heard_a_semitone_higher_each_time() {
        assert!((level_up_speed(0) - 1.0).abs() < 1e-6);
        assert!(level_up_speed(1) > level_up_speed(0));
        assert!(
            (level_up_speed(LEVEL_CHAIN) / level_up_speed(0) - 2.0).abs() < 0.01,
            "an octave at the end of the chain"
        );
        assert_eq!(level_up_speed(LEVEL_CHAIN + 5), level_up_speed(LEVEL_CHAIN));
    }
}
