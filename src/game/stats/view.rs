//! The run summed up on the screen it ends on, and what one about to start
//! takes, as a table. `menus.rs` lays a [`StatsTable`] out above a menu's
//! buttons.

use super::{
    record::{Damage, Duration, Named, RunSummary},
    *,
};
use crate::game::{
    run_end::Counting,
    ui_style::{CAPTION_PX, PanelFrames, TEXT, TEXT_MUTED, panel_node},
};
use bevy::text::FontSize;

/// The size of the table's words: larger than running text, the run being
/// the one thing on the screen it ends on.
const TABLE_PX: f32 = 20.0;

/// A block of the table: a heading over named numbers.
#[derive(Clone, Debug, PartialEq)]
struct Panel {
    heading: String,
    lines: Vec<Line>,
}

#[derive(Clone, Debug, PartialEq)]
struct Line {
    cells: Vec<String>,
    /// Where this number counts up from nothing on the screen a run ends on
    /// (`run_end.rs`): the rooms first, then the enemies. Every other number
    /// simply stands.
    counts: Option<u8>,
}

impl Panel {
    /// Named numbers, one to a line, each saying where it counts up.
    fn list(heading: &str, lines: Vec<(&str, String, Option<u8>)>) -> Self {
        Self {
            heading: heading.to_owned(),
            lines: lines
                .into_iter()
                .map(|(label, value, counts)| Line {
                    cells: vec![label.to_owned(), value],
                    counts,
                })
                .collect(),
        }
    }
}

/// What is laid out of a run above a menu's buttons.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StatsTable(Vec<Panel>);

impl StatsTable {
    /// The run that just ended.
    pub(crate) fn of_run(run: &RunSummary) -> Self {
        let fight = &run.fight;
        let mut lines = vec![
            ("Rooms cleared", run.rooms_cleared.to_string(), Some(0)),
            ("Enemies killed", fight.kill_count().to_string(), Some(1)),
            ("Time", Duration(run.time_s).to_string(), None),
            (
                "Damage dealt",
                Damage(fight.dealt_total()).to_string(),
                None,
            ),
            (
                "Damage taken",
                Damage(fight.taken_total()).to_string(),
                None,
            ),
            ("Critical hits", fight.criticals.to_string(), None),
            ("Longest hit streak", fight.best_streak.to_string(), None),
        ];
        if let Some(cause) = &run.killed_by {
            lines.push(("Killed by", Named(cause).to_string(), None));
        }
        Self(vec![Panel::list("", lines)])
    }

    /// What the run waiting in the Hub takes with it.
    pub(crate) fn of_loadout(data: &GameData, session: &RunSession) -> Self {
        let techniques = session
            .owned(data)
            .filter(|(bonus, _)| bonus.family == BonusFamily::Technique)
            .map(|(bonus, _)| bonus.name.clone())
            .collect::<Vec<_>>();
        let techniques = if techniques.is_empty() {
            String::from("None")
        } else {
            techniques.join(", ")
        };
        let weapon = data.weapon(session.weapon.as_ref()).name.clone();
        Self(vec![Panel::list(
            "",
            vec![
                ("Weapon", weapon, None),
                ("Techniques", techniques, None),
                ("Rerolls", session.rerolls.to_string(), None),
                ("Afterlives", session.afterlives.to_string(), None),
            ],
        )])
    }

    /// Lays the table out as one row of the menu, the whole width of it.
    pub(crate) fn spawn(&self, parent: &mut ChildSpawnerCommands, frames: &PanelFrames) {
        let text = |content: String, color: Color| {
            (
                Text::new(content),
                TextFont {
                    font_size: FontSize::Px(TABLE_PX),
                    ..default()
                },
                TextColor(color),
                Pickable::IGNORE,
            )
        };
        parent
            .spawn((
                Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::SpaceBetween,
                    row_gap: px(10),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|table| {
                for panel in &self.0 {
                    table
                        .spawn((
                            panel_node(Node {
                                width: percent(if self.0.len() == 1 { 100 } else { 49 }),
                                flex_direction: FlexDirection::Column,
                                row_gap: px(10),
                                ..default()
                            }),
                            Pickable::IGNORE,
                        ))
                        .with_children(|block| {
                            block.spawn(frames.frame(false));
                            if !panel.heading.is_empty() {
                                block.spawn((
                                    text(panel.heading.to_uppercase(), TEXT_MUTED),
                                    TextFont {
                                        font_size: FontSize::Px(CAPTION_PX),
                                        ..default()
                                    },
                                    Node {
                                        margin: UiRect::bottom(px(4)),
                                        ..default()
                                    },
                                ));
                            }
                            for line in &panel.lines {
                                block
                                    .spawn((
                                        Node {
                                            flex_direction: FlexDirection::Row,
                                            column_gap: px(12),
                                            ..default()
                                        },
                                        Pickable::IGNORE,
                                    ))
                                    .with_children(|cells| {
                                        for (column, cell) in line.cells.iter().enumerate() {
                                            let color = if column == 0 { TEXT_MUTED } else { TEXT };
                                            // A number that counts up opens
                                            // at nothing; `run_end.rs` runs
                                            // it to what it reached.
                                            let counting = match line.counts {
                                                Some(place) if column == 1 => cell
                                                    .parse()
                                                    .ok()
                                                    .map(|to| Counting { to, place }),
                                                _ => None,
                                            };
                                            let cell = match counting {
                                                Some(_) => String::from("0"),
                                                None => cell.clone(),
                                            };
                                            // The first column takes what the others
                                            // leave, and the numbers line up on the right.
                                            let mut spawned = cells.spawn((
                                                text(cell, color),
                                                TextLayout::justify(if column == 0 {
                                                    Justify::Left
                                                } else {
                                                    Justify::Right
                                                }),
                                                Node {
                                                    flex_grow: if column == 0 { 1.0 } else { 0.0 },
                                                    flex_basis: px(if column == 0 {
                                                        0
                                                    } else {
                                                        240
                                                    }),
                                                    min_width: px(0),
                                                    ..default()
                                                },
                                            ));
                                            if let Some(counting) = counting {
                                                spawned.insert(counting);
                                            }
                                            // Names in the regular face,
                                            // figures in the default bold.
                                            if column == 0 {
                                                spawned.insert(FontRole::Regular);
                                            }
                                        }
                                    });
                            }
                        });
                }
            });
    }
}
