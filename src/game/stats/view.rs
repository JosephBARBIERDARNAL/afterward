//! The stats as tables: the Stats screen's tabs, and the run summed up on the
//! screen it ends on. `menus.rs` lays a [`StatsTable`] out among a menu's
//! buttons, so the arrows and the pointer reach the tabs as any row.

use super::{
    record::{Damage, Duration, Named, RunRecord, Share, Stamp},
    *,
};
use crate::game::ui_style::{CARD_BACKGROUND, DESCRIPTION_COLOR, MUTED};
use bevy::text::FontSize;

/// What a record, and the tab on show, is written in.
pub(crate) const GOLD: Color = Color::srgb(0.98, 0.8, 0.35);

/// How many rows a ranking lists.
const TOP: usize = 8;

/// The tabs of the Stats screen, in the order they are drawn.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum StatsTab {
    #[default]
    Overview,
    Combat,
    Rooms,
    Runs,
    Bonuses,
}

impl StatsTab {
    pub(crate) const ALL: [Self; 5] = [
        Self::Overview,
        Self::Combat,
        Self::Rooms,
        Self::Runs,
        Self::Bonuses,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Combat => "Combat",
            Self::Rooms => "Rooms",
            Self::Runs => "Runs",
            Self::Bonuses => "Bonuses",
        }
    }

    /// The tab `steps` along, wrapping round the ends.
    pub(crate) fn step(self, steps: isize) -> Self {
        let at = Self::ALL.iter().position(|tab| *tab == self).unwrap_or(0) as isize;
        Self::ALL
            .get((at + steps).rem_euclid(Self::ALL.len() as isize) as usize)
            .copied()
            .unwrap_or(self)
    }
}

/// The tab the Stats screen shows, and which chapter its Rooms tab is on.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub(crate) struct StatsPage {
    pub(crate) tab: StatsTab,
    /// Counted among the chapters that have a room played; pressing Rooms
    /// again turns to the next.
    pub(crate) chapter: usize,
}

/// A block of the table: a heading over rows of cells, and the names of its
/// columns when it has some (a list of numbers has none).
#[derive(Clone, Debug, PartialEq)]
struct Panel {
    heading: String,
    columns: Vec<&'static str>,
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
            columns: Vec::new(),
            lines: lines
                .into_iter()
                .map(|(label, value)| Line::of([label.to_owned(), value]))
                .collect(),
            wide: false,
        }
    }

    fn grid(heading: String, columns: Vec<&'static str>, lines: Vec<Line>) -> Self {
        Self {
            heading,
            columns,
            lines,
            wide: true,
        }
    }
}

/// What the Stats screen or the end of a run shows of the stats.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StatsTable(Vec<Panel>);

impl StatsTable {
    /// The tab `page` is on.
    pub(crate) fn of_page(page: StatsPage, stats: &PlayerStats, data: &GameData) -> Self {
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
        let panels = match page.tab {
            StatsTab::Overview => vec![
                Panel::list(
                    "RUNS",
                    vec![
                        ("Runs", lifetime.runs.to_string()),
                        ("Wins", lifetime.wins.to_string()),
                        ("Deaths", lifetime.deaths.to_string()),
                        ("Most rooms cleared", saved.bests.rooms.to_string()),
                        (
                            "Fastest win",
                            saved
                                .bests
                                .fastest_win_s
                                .map_or(String::from("-"), |time_s| Duration(time_s).to_string()),
                        ),
                        ("Time played", Duration(lifetime.time_s).to_string()),
                    ],
                ),
                Panel::list(
                    "FIGHTING",
                    vec![
                        ("Enemies killed", fight.kill_count().to_string()),
                        ("Damage dealt", Damage(fight.dealt_total()).to_string()),
                        ("Damage taken", Damage(fight.taken_total()).to_string()),
                        ("Rooms cleared", lifetime.rooms_cleared.to_string()),
                        (
                            "Rooms cleared untouched",
                            format!(
                                "{} ({})",
                                lifetime.untouched_rooms,
                                Share(
                                    lifetime.untouched_rooms as f32,
                                    lifetime.rooms_cleared as f32
                                )
                            ),
                        ),
                        ("Longest hit streak", saved.bests.streak.to_string()),
                    ],
                ),
            ],
            StatsTab::Combat => {
                let dealt = fight.dealt_total();
                let mut sources = fight.dealt.iter().collect::<Vec<_>>();
                sources.sort_by(|a, b| b.1.total_cmp(a.1));
                let mut kills = fight.kills.iter().collect::<Vec<_>>();
                kills.sort_by(|a, b| b.1.cmp(a.1));
                let mut hurt = fight.taken.iter().collect::<Vec<_>>();
                hurt.sort_by(|a, b| b.1.total_cmp(a.1));
                let ranked = |heading: &str, columns, lines: Vec<Line>| Panel {
                    wide: false,
                    ..Panel::grid(heading.to_owned(), columns, lines)
                };
                vec![
                    ranked(
                        "DAMAGE DEALT",
                        vec!["By", "Damage", "Share"],
                        sources
                            .into_iter()
                            .take(TOP)
                            .map(|(source, amount)| {
                                Line::of([
                                    Named(source).to_string(),
                                    Damage(*amount).to_string(),
                                    Share(*amount, dealt).to_string(),
                                ])
                            })
                            .collect(),
                    ),
                    Panel::list(
                        "HANDLING",
                        vec![
                            ("Blows landed", fight.hits.to_string()),
                            (
                                "Combo accuracy",
                                Share(
                                    fight.swings.saturating_sub(fight.misses) as f32,
                                    fight.swings as f32,
                                )
                                .to_string(),
                            ),
                            (
                                "Critical hits",
                                format!(
                                    "{} ({})",
                                    fight.criticals,
                                    Share(fight.criticals as f32, fight.hits as f32)
                                ),
                            ),
                            ("Dashes", fight.dashes.to_string()),
                            ("Parries", fight.parries.to_string()),
                        ],
                    ),
                    ranked(
                        "KILLED",
                        vec!["Enemy", "Killed"],
                        kills
                            .into_iter()
                            .take(TOP)
                            .map(|(kind, count)| {
                                Line::of([Named(kind).to_string(), count.to_string()])
                            })
                            .collect(),
                    ),
                    ranked(
                        "WHAT HURT YOU",
                        vec!["By", "Damage", "Deaths"],
                        hurt.into_iter()
                            .take(TOP)
                            .map(|(cause, amount)| {
                                Line::of([
                                    Named(cause).to_string(),
                                    Damage(*amount).to_string(),
                                    lifetime
                                        .killed_by
                                        .get(cause)
                                        .copied()
                                        .unwrap_or(0)
                                        .to_string(),
                                ])
                            })
                            .collect(),
                    ),
                ]
            }
            StatsTab::Rooms => {
                let chapter_of = |room: &u16| data.rooms.get(room).map(|room| room.chapter_id);
                let mut chapters = saved
                    .rooms
                    .keys()
                    .filter_map(chapter_of)
                    .collect::<Vec<_>>();
                chapters.dedup();
                let Some(&chapter) = chapters.get(page.chapter % chapters.len().max(1)) else {
                    return Self(Vec::new());
                };
                let lines = data
                    .rooms
                    .keys()
                    .filter(|room| **room != 0 && chapter_of(room) == Some(chapter))
                    .filter(|room| **room != crate::data::RoomConfig::TEST_ROOM_ID)
                    .map(|room| match saved.rooms.get(room) {
                        Some(totals) => {
                            let tries = (totals.cleared + totals.deaths).max(1) as f32;
                            Line::of([
                                format!("{room:02}"),
                                totals.cleared.to_string(),
                                totals.deaths.to_string(),
                                format!("{:.1}", totals.kills as f32 / tries),
                                Damage(totals.dealt / tries).to_string(),
                                Damage(totals.taken / tries).to_string(),
                                Share(totals.untouched as f32, totals.cleared as f32).to_string(),
                            ])
                        }
                        None => Line::of(
                            [format!("{room:02}")]
                                .into_iter()
                                .chain(std::iter::repeat_n(String::from("-"), 6)),
                        ),
                    })
                    .collect();
                vec![Panel::grid(
                    if chapters.len() > 1 {
                        format!(
                            "CHAPTER {chapter}  ({} of {}, press Rooms again for the next)",
                            page.chapter % chapters.len() + 1,
                            chapters.len()
                        )
                    } else {
                        format!("CHAPTER {chapter}")
                    },
                    vec![
                        "Room",
                        "Cleared",
                        "Deaths",
                        "Kills/try",
                        "Dealt/try",
                        "Taken/try",
                        "Untouched",
                    ],
                    lines,
                )]
            }
            StatsTab::Runs => vec![Panel::grid(
                String::from("LAST RUNS"),
                vec!["Run", "Date", "Difficulty", "Rooms", "Time", "Kills"],
                saved
                    .runs
                    .iter()
                    .rev()
                    .take(10)
                    .map(|run| {
                        Line::of([
                            // How it ended, and what ended it.
                            match (&run.killed_by, run.died_in) {
                                (Some(cause), Some(room)) => {
                                    format!("Died in {room:02}: {}", Named(cause))
                                }
                                _ => run.outcome.label().to_owned(),
                            },
                            Stamp(run.started).to_string(),
                            run.difficulty.label().to_owned(),
                            if run.whole() {
                                run.rooms_cleared().to_string()
                            } else {
                                format!("{} from {:02}", run.rooms_cleared(), run.from_room)
                            },
                            Duration(run.time_s).to_string(),
                            run.fight.kill_count().to_string(),
                        ])
                    })
                    .collect(),
            )],
            StatsTab::Bonuses => {
                let mut bonuses = saved.bonuses.iter().collect::<Vec<_>>();
                bonuses
                    .sort_by_key(|(_, totals)| std::cmp::Reverse((totals.picked, totals.offered)));
                vec![Panel::grid(
                    String::from("BONUSES"),
                    vec!["Bonus", "Offered", "Chosen", "Chosen %", "Runs", "Won"],
                    bonuses
                        .into_iter()
                        .take(12)
                        .map(|(id, totals)| {
                            Line::of([
                                data.bonuses.bonus(id).map_or_else(
                                    || Named(id).to_string(),
                                    |bonus| bonus.name.clone(),
                                ),
                                totals.offered.to_string(),
                                totals.picked.to_string(),
                                Share(totals.picked as f32, totals.offered as f32).to_string(),
                                totals.runs.to_string(),
                                totals.wins.to_string(),
                            ])
                        })
                        .collect(),
                )]
            }
        };
        Self(panels)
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
                            let header = (!panel.columns.is_empty()).then(|| Line {
                                cells: panel
                                    .columns
                                    .iter()
                                    .map(|name| (*name).to_owned())
                                    .collect(),
                                gold: false,
                            });
                            for (index, line) in header.iter().chain(&panel.lines).enumerate() {
                                let heading = header.is_some() && index == 0;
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
                                                _ if heading => MUTED,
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
