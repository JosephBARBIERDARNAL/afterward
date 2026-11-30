//! The stats as tables: the Stats screen, kept to a few numbers and where the
//! damage came from, and the run summed up on the screen it ends on.
//! `menus.rs` lays a [`StatsTable`] out above a menu's buttons.

use super::{
    record::{Damage, Duration, Named, RunRecord, Share},
    *,
};
use crate::game::ui_style::{CARD_BACKGROUND, DESCRIPTION_COLOR, MUTED};
use bevy::text::FontSize;

/// What a record, and the tab on show, is written in.
pub(crate) const GOLD: Color = Color::srgb(0.98, 0.8, 0.35);

/// How many sources a share of the damage lists.
const TOP: usize = 8;

/// A block of the table: a heading over named numbers.
#[derive(Clone, Debug, PartialEq)]
struct Panel {
    heading: String,
    lines: Vec<Line>,
    /// The whole width, rather than half of it beside another.
    wide: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Line {
    cells: Vec<String>,
    gold: bool,
}

impl Line {
    fn of(cells: impl IntoIterator<Item = String>) -> Self {
        Self {
            cells: cells.into_iter().collect(),
            gold: false,
        }
    }
}

impl Panel {
    /// Named numbers, one to a line.
    fn list(heading: &str, lines: Vec<(&str, String)>) -> Self {
        Self {
            heading: heading.to_owned(),
            lines: lines
                .into_iter()
                .map(|(label, value)| Line::of([label.to_owned(), value]))
                .collect(),
            wide: false,
        }
    }
}

/// What the Stats screen or the end of a run shows of the stats.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StatsTable(Vec<Panel>);

impl StatsTable {
    /// The Stats screen: the runs in a few numbers, and what share of the
    /// damage each source dealt and took.
    pub(crate) fn of_lifetime(stats: &PlayerStats) -> Self {
        let saved = &stats.saved;
        let lifetime = &saved.lifetime;
        if lifetime.runs == 0 {
            return Self(vec![Panel {
                wide: true,
                ..Panel::list(
                    "NO RUNS YET",
                    vec![("Play a run and its numbers are kept here.", String::new())],
                )
            }]);
        }
        let fight = &lifetime.fight;
        // Each source's share of the whole, the largest first.
        let shares = |heading: &str, by: &BTreeMap<String, f32>| {
            let total = by.values().sum::<f32>();
            let mut sources = by.iter().collect::<Vec<_>>();
            sources.sort_by(|a, b| b.1.total_cmp(a.1));
            Panel {
                heading: heading.to_owned(),
                lines: sources
                    .into_iter()
                    .take(TOP)
                    .map(|(source, amount)| {
                        Line::of([Named(source).to_string(), Share(*amount, total).to_string()])
                    })
                    .collect(),
                wide: false,
            }
        };
        Self(vec![
            Panel {
                wide: true,
                ..Panel::list(
                    "RUNS",
                    vec![
                        ("Runs", lifetime.runs.to_string()),
                        ("Wins", lifetime.wins.to_string()),
                        ("Most rooms cleared", saved.bests.rooms.to_string()),
                        ("Enemies killed", fight.kill_count().to_string()),
                        ("Time played", Duration(lifetime.time_s).to_string()),
                    ],
                )
            },
            shares("DAMAGE DEALT", &fight.dealt),
            shares("DAMAGE TAKEN", &fight.taken),
        ])
    }

    /// The run that just ended, and the records it set.
    pub(crate) fn of_run(run: &RunRecord, bests: &[Best]) -> Self {
        let fight = &run.fight;
        let mut lines = vec![
            ("Rooms cleared", run.rooms_cleared().to_string()),
            ("Time", Duration(run.time_s).to_string()),
            ("Enemies killed", fight.kill_count().to_string()),
            ("Damage dealt", Damage(fight.dealt_total()).to_string()),
            ("Damage taken", Damage(fight.taken_total()).to_string()),
            ("Critical hits", fight.criticals.to_string()),
            ("Longest hit streak", fight.best_streak.to_string()),
        ];
        if let Some(cause) = &run.killed_by {
            lines.push(("Killed by", Named(cause).to_string()));
        }
        let mut panels = vec![Panel::list("THIS RUN", lines)];
        if !bests.is_empty() {
            let mut records = Panel::list(
                "NEW RECORDS",
                bests
                    .iter()
                    .map(|best| {
                        (
                            best.label(),
                            match best {
                                Best::Rooms => run.rooms_cleared().to_string(),
                                Best::Kills => fight.kill_count().to_string(),
                                Best::Streak => fight.best_streak.to_string(),
                                Best::FastestWin => Duration(run.time_s).to_string(),
                            },
                        )
                    })
                    .collect(),
            );
            for line in &mut records.lines {
                line.gold = true;
            }
            panels.push(records);
        }
        Self(panels)
    }

    /// Lays the table out as one row of the menu, the whole width of it.
    pub(crate) fn spawn(&self, parent: &mut ChildSpawnerCommands) {
        let text = |content: String, color: Color| {
            (
                Text::new(content),
                TextFont {
                    font_size: FontSize::Px(15.0),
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
                            Node {
                                width: percent(if panel.wide || self.0.len() == 1 {
                                    100
                                } else {
                                    49
                                }),
                                flex_direction: FlexDirection::Column,
                                row_gap: px(3),
                                padding: UiRect::axes(px(14), px(10)),
                                border: UiRect::all(px(2)),
                                border_radius: BorderRadius::all(px(8)),
                                ..default()
                            },
                            BackgroundColor(CARD_BACKGROUND),
                            BorderColor::all(MUTED),
                            Pickable::IGNORE,
                        ))
                        .with_children(|block| {
                            block.spawn((
                                text(panel.heading.clone(), DESCRIPTION_COLOR),
                                FontRole::Display,
                                Node {
                                    margin: UiRect::bottom(px(4)),
                                    ..default()
                                },
                            ));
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
                                            let color = match () {
                                                _ if line.gold => GOLD,
                                                _ if column == 0 => DESCRIPTION_COLOR,
                                                _ => Color::WHITE,
                                            };
                                            // The first column takes what the others
                                            // leave, and the numbers line up on the right.
                                            cells.spawn((
                                                text(cell.clone(), color),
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
                                                        92
                                                    }),
                                                    min_width: px(0),
                                                    ..default()
                                                },
                                            ));
                                        }
                                    });
                            }
                        });
                }
            });
    }
}
