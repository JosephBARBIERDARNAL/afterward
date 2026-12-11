//! The screen a run ends on, summed up (`run_end` of
//! `config/gameplay.yaml`).
//!
//! The run's numbers stand in the menu's table (`stats/view.rs`). Nothing
//! lands at once: the rooms count up, then the enemies. The hero stands to
//! the left of it all, bare-faced and larger than they are in a room. The
//! main action button runs the count out at once, and presses Continue once
//! it has run out.

use super::*;
use crate::{data::RunEndConfig, game::ui_style::TEXT_BODY};
use bevy::text::FontSize;

/// The bare-faced hero standing beside the card.
const HERO_SHEET: &str = "player_bare_idle";

/// Everything the run-end screen stands up outside the menu's card: the
/// hero, and the line saying which key goes on.
#[derive(Component)]
pub(super) struct RunEndOverlay;

#[derive(Component)]
pub(super) struct RunEndHero;

#[derive(Component)]
pub(super) struct RunEndPrompt;

/// A number of the table that counts up from nothing to what it reached.
#[derive(Component, Clone, Copy)]
pub(crate) struct Counting {
    pub(crate) to: u64,
    /// Where in the run-out it counts: the rooms first, then the enemies.
    pub(crate) place: u8,
}

/// How far the screen has run out.
#[derive(Resource, Default)]
pub(super) struct RunEndTally {
    elapsed_s: f32,
    /// The whole thing has been run out, by waiting or by a press.
    pub(super) finished: bool,
}

impl RunEndTally {
    /// When both numbers stand.
    fn ends_at_s(config: &RunEndConfig) -> f32 {
        config.count_gap_s * 2.0 + config.count_s * 2.0
    }
}

/// A number on its way up, written whole and never below nothing.
fn whole(value: f32) -> u64 {
    u64::try_from(value.round() as i64).unwrap_or(0)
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
    *tally = RunEndTally::default();
    let config = &data.gameplay.run_end;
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
                let size = sheet.frame_size * config.hero_scale;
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
                        Pickable::IGNORE,
                    ))
                    .with_children(|stand| {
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
                TextColor(TEXT_BODY.with_alpha(0.65)),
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

/// Runs the screen out: the rooms count up, then the enemies.
pub(super) fn show_the_run_end(
    time: Res<Time<Real>>,
    data: Res<GameData>,
    mut tally: ResMut<RunEndTally>,
    mut counters: Query<(&Counting, &mut Text)>,
) {
    let config = &data.gameplay.run_end;
    let ends_at_s = RunEndTally::ends_at_s(config);
    tally.elapsed_s += time.delta_secs();
    if tally.finished {
        tally.elapsed_s = tally.elapsed_s.max(ends_at_s);
    } else if tally.elapsed_s >= ends_at_s {
        tally.finished = true;
    }
    let now = tally.elapsed_s;
    for (counting, mut text) in &mut counters {
        let from_s = config.count_gap_s * f32::from(counting.place + 1)
            + config.count_s * f32::from(counting.place);
        let done = ((now - from_s) / config.count_s.max(f32::EPSILON)).clamp(0.0, 1.0);
        // Slow onto the mark, so the last few tick by rather than blur past.
        let eased = 1.0 - (1.0 - done).powi(3);
        let shown = whole(counting.to as f32 * eased).to_string();
        if text.0 != shown {
            text.0 = shown;
        }
    }
}

/// Plays the hero's idle beside the card.
pub(super) fn show_the_hero(
    time: Res<Time<Real>>,
    sheets: Res<SpriteSheets>,
    mut heroes: Query<&mut ImageNode, With<RunEndHero>>,
) {
    let Some(sheet) = sheets.0.get(HERO_SHEET) else {
        return;
    };
    let played = usize::try_from((time.elapsed_secs() * sheet.fps) as i64).unwrap_or(0);
    let frame = played % sheet.frames.max(1);
    for mut image in &mut heroes {
        if let Some(atlas) = &mut image.texture_atlas
            && atlas.index != frame
        {
            atlas.index = frame;
        }
    }
}

/// The main action button runs the count out at once rather than pressing
/// Continue, until it has run out. The press is taken here so the menu
/// never sees it.
pub(super) fn skip_the_run_end(
    data: Res<GameData>,
    controls: Res<ControlBindings>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut tally: ResMut<RunEndTally>,
) {
    if tally.finished {
        return;
    }
    if !controls.just_pressed(GameAction::Confirm, &keys)
        && !controls.just_pressed(GameAction::Interact, &keys)
    {
        return;
    }
    tally.finished = true;
    tally.elapsed_s = RunEndTally::ends_at_s(&data.gameplay.run_end);
    keys.clear();
}
