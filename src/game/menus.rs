//! Main, pause, settings, controls, and end-of-run menus, drawn in the bonus
//! screen's card style.
//!
//! Every row is a button: the mouse points at it and clicks it, the arrows
//! walk to it, and the confirm key presses it, while the letter on its badge
//! still works from anywhere on the screen. What each one does is a
//! [`MenuAction`], and [`MenuFocus`] holds the one the player is on.
//!
//! Each frame the current screen is described as a [`MenuView`]. The menu's
//! entities are rebuilt only when that view changes, which is why neither the
//! focus nor a volume level is part of it: those are dressed onto the standing
//! buttons instead, so pointing at a row never rebuilds the row under the
//! pointer.

use super::*;
use crate::game::stats::{GOLD, StatsTab, StatsTable};
use crate::game::ui_style::{
    ACTIVE_BORDER, CARD_BACKGROUND, CARD_HIGHLIGHT_BACKGROUND, DESCRIPTION_COLOR,
    DIMMED_EDGE_ALPHA, KEY_BACKGROUND, MUTED, focus_ring, key_badge, overlay_root, title,
};
use bevy::text::FontSize;

mod actions;
mod input;

pub(super) use actions::{MenuAction, MenuFocus, PendingLeave, VolumeChannel};
pub(super) use input::{MenuPressed, navigate_menus};

#[derive(Component)]
pub(super) struct MenuRoot;

/// A menu button: what it does, and where it stands in its menu.
#[derive(Component, Clone, Copy)]
#[require(Outline)]
pub(super) struct MenuButton {
    pub(super) action: MenuAction,
    pub(super) index: usize,
}

/// The bar of a volume row. It is not picked itself — the row around it is —
/// but a click inside its span sets the volume to where it landed.
#[derive(Component, Clone, Copy)]
pub(super) struct VolumeBar(pub(super) VolumeChannel);

/// A colour of the button's own to edge it in, dimmed until the focus stands
/// on it. Buttons without one take the menu's border.
#[derive(Component, Clone, Copy)]
pub(super) struct MenuEdge(Color);

/// The filled part of a volume bar, and the reading beside it.
#[derive(Component, Clone, Copy)]
pub(super) struct VolumeFill(VolumeChannel);

#[derive(Component, Clone, Copy)]
pub(super) struct VolumeReading(VolumeChannel);

/// The ON or OFF beside the enemy markers' switch.
#[derive(Component, Clone, Copy)]
pub(super) struct EnemyMarkersReading;

pub(super) fn spawn_menu(mut commands: Commands) {
    commands.spawn((overlay_root(), MenuRoot));
}

/// Everything a menu shows; two equal views draw the same entities.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct MenuView {
    title: &'static str,
    subtitle: Option<String>,
    rows: Vec<MenuRow>,
    hints: Vec<MenuHint>,
    /// Long lists (the controls) are laid out in two columns of compact rows.
    two_columns: bool,
    /// Numbers laid out under the tabs, or above the buttons when there are
    /// none: the stats, and a run summed up on the screen it ends on.
    table: Option<StatsTable>,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct MenuRow {
    /// The heading of the section this row opens, drawn above it.
    section: Option<&'static str>,
    key: Option<String>,
    label: String,
    /// Volume rows draw a bar, whose level is dressed on separately.
    slider: Option<VolumeChannel>,
    /// The enemy markers' row reads ON or OFF, dressed on separately too.
    switch: bool,
    /// A colour of the row's own to edge the box in, for the rows that stand
    /// for something coloured; the rest take the menu's border.
    edge: Option<Color>,
    /// One of a row of tabs, a fifth of the width.
    tab: bool,
    action: MenuAction,
}

impl MenuRow {
    /// A row with a letter or key on its badge, which presses it from anywhere
    /// on the screen.
    fn action(key: impl Into<String>, label: impl Into<String>, action: MenuAction) -> Self {
        Self {
            section: None,
            key: Some(key.into()),
            label: label.into(),
            slider: None,
            switch: false,
            edge: None,
            tab: false,
            action,
        }
    }

    /// A box edged in a colour of its own, with nothing on a badge: one of the
    /// difficulties, reached with the arrows or the mouse.
    fn choice(label: &str, edge: Color, action: MenuAction) -> Self {
        Self {
            section: None,
            key: None,
            label: label.to_owned(),
            slider: None,
            switch: false,
            edge: Some(edge),
            tab: false,
            action,
        }
    }

    /// A volume row: a bar instead of a badge, moved with the left and right
    /// keys or by clicking into it.
    fn volume(label: &str, channel: VolumeChannel) -> Self {
        Self {
            section: None,
            key: None,
            label: label.to_owned(),
            slider: Some(channel),
            switch: false,
            edge: None,
            tab: false,
            action: MenuAction::Volume(channel),
        }
    }

    /// A row that is on or off, flipped by pressing it or by the left and
    /// right keys.
    fn switch(label: &str, action: MenuAction) -> Self {
        Self {
            section: None,
            key: None,
            label: label.to_owned(),
            slider: None,
            switch: true,
            edge: None,
            tab: false,
            action,
        }
    }

    /// One tab of a row of them, edged in gold while it is the one on show.
    fn tab(tab: StatsTab, shown: bool, action: MenuAction) -> Self {
        Self {
            section: None,
            key: None,
            label: tab.label().to_owned(),
            slider: None,
            switch: false,
            edge: shown.then_some(GOLD),
            tab: true,
            action,
        }
    }

    /// The row with the heading of the section it opens above it.
    fn opening(self, section: &'static str) -> Self {
        Self {
            section: Some(section),
            ..self
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct MenuHint {
    key: String,
    label: &'static str,
}

#[derive(SystemParam)]
pub(super) struct MenuState<'w> {
    screen: Res<'w, State<GameScreen>>,
    session: Res<'w, RunSession>,
    controls: Res<'w, ControlBindings>,
    data: Res<'w, GameData>,
    pending_leave: Res<'w, PendingLeave>,
    stats: Res<'w, PlayerStats>,
    stats_page: Res<'w, StatsPage>,
}

impl MenuState<'_> {
    fn view(&self) -> Option<MenuView> {
        let screen = *self.screen.get();
        let key = |action| self.controls.primary_label(action);
        let pair = |first, second| format!("{}/{}", key(first), key(second));
        let hint = |key, label| MenuHint { key, label };
        // The buttons, their order and their look all come from one list, so
        // what is drawn and what the arrows walk can never disagree.
        let rows = || {
            MenuAction::of(screen)
                .into_iter()
                .map(|action| self.row(action))
        };
        let plain = |title, subtitle| MenuView {
            title,
            subtitle,
            rows: rows().collect(),
            hints: Vec::new(),
            two_columns: false,
            table: None,
        };
        // The run that just ended, summed up, when it was counted.
        let ended = || {
            self.stats
                .ended
                .as_ref()
                .map(|(run, bests)| StatsTable::of_run(run, bests))
        };
        let view = match screen {
            GameScreen::MainMenu => plain("AFTERWARD", None),
            GameScreen::Difficulty => MenuView {
                title: "DIFFICULTY",
                subtitle: None,
                rows: rows().collect(),
                hints: vec![
                    hint(
                        pair(GameAction::NavigateUp, GameAction::NavigateDown),
                        "Select",
                    ),
                    hint(key(GameAction::Interact), "Begin"),
                ],
                two_columns: false,
                table: None,
            },
            GameScreen::Paused => plain("PAUSED", None),
            GameScreen::ConfirmLeave => plain(
                if self.pending_leave.0 == Some(MenuAction::Restart) {
                    "RESTART?"
                } else {
                    "LEAVE THE RUN?"
                },
                Some(String::from("Your current run will be lost.")),
            ),
            GameScreen::Settings => MenuView {
                title: "SETTINGS",
                subtitle: None,
                rows: rows().collect(),
                hints: vec![
                    hint(
                        pair(GameAction::NavigateUp, GameAction::NavigateDown),
                        "Select",
                    ),
                    hint(pair(GameAction::MoveLeft, GameAction::MoveRight), "Adjust"),
                ],
                two_columns: false,
                table: None,
            },
            GameScreen::Stats => MenuView {
                title: "STATS",
                subtitle: None,
                rows: rows().collect(),
                hints: vec![hint(
                    pair(GameAction::MoveLeft, GameAction::MoveRight),
                    "Tab",
                )],
                two_columns: false,
                table: Some(StatsTable::of_page(
                    *self.stats_page,
                    &self.stats,
                    &self.data,
                )),
            },
            GameScreen::ConfirmErase => plain(
                "ERASE STATS?",
                Some(String::from(
                    "Every run and record kept so far will be forgotten.",
                )),
            ),
            GameScreen::Controls => {
                let (subtitle, hints) = if self.controls.rebinding.is_some() {
                    (
                        Some(String::from("PRESS A KEY TO BIND")),
                        vec![hint(String::from("ESCAPE"), "Cancel")],
                    )
                } else {
                    (
                        None,
                        vec![
                            hint(
                                pair(GameAction::NavigateUp, GameAction::NavigateDown),
                                "Select",
                            ),
                            hint(key(GameAction::Interact), "Remap"),
                        ],
                    )
                };
                MenuView {
                    title: "CONTROLS",
                    subtitle,
                    rows: rows().collect(),
                    hints,
                    two_columns: true,
                    table: None,
                }
            }
            GameScreen::Dead => MenuView {
                table: ended(),
                ..plain(
                    "RUN ENDED",
                    Some(format!("Fell in room {:02}", self.session.room_id)),
                )
            },
            GameScreen::Complete => MenuView {
                table: ended(),
                ..plain("CHAPTER ONE CLEARED", None)
            },
            _ => return None,
        };
        Some(view)
    }

    /// How one button is drawn: the key that presses it from anywhere on the
    /// screen, and what it says.
    fn row(&self, action: MenuAction) -> MenuRow {
        let key = |action| self.controls.primary_label(action);
        let row = |badge: String, label: &str| MenuRow::action(badge, label, action);
        match action {
            MenuAction::BeginRun => row(key(GameAction::Interact), "Begin"),
            MenuAction::ChooseDifficulty(level) => MenuRow::choice(
                level.label(),
                Color::from(level.edge(&self.data.gameplay.difficulty)),
                action,
            ),
            // The prologue draws this one itself, under the words it writes.
            MenuAction::EnterTheCity => row(String::from("ENTER"), "Enter Afterward"),
            MenuAction::Continue => row(String::from("ENTER"), "Continue"),
            MenuAction::Restart => row(String::from("R"), "Restart"),
            MenuAction::OpenSettings => row(String::from("S"), "Settings"),
            MenuAction::OpenStats => row(String::from("T"), "Stats"),
            MenuAction::ShowStats(tab) => MenuRow::tab(tab, self.stats_page.tab == tab, action),
            MenuAction::EraseStats | MenuAction::ConfirmErase => {
                row(String::from("X"), "Erase stats")
            }
            MenuAction::OpenEditor => row(String::from("D"), "Debug editor"),
            MenuAction::LeaveRun => row(String::from("M"), "Main menu"),
            MenuAction::ConfirmLeave => match self.pending_leave.0 {
                Some(MenuAction::Restart) => row(String::from("R"), "Restart"),
                _ => row(String::from("M"), "Main menu"),
            },
            MenuAction::Quit => row(String::from("Q"), "Quit"),
            MenuAction::Volume(VolumeChannel::Music) => {
                MenuRow::volume("Music", VolumeChannel::Music).opening("AUDIO")
            }
            MenuAction::Volume(VolumeChannel::Sound) => {
                MenuRow::volume("Sound", VolumeChannel::Sound)
            }
            MenuAction::ToggleEnemyMarkers => {
                MenuRow::switch("Enemy markers", action).opening("GAMEPLAY")
            }
            MenuAction::OpenControls => row(String::from("C"), "Controls").opening("SYSTEM"),
            MenuAction::ToggleFullscreen => row(key(GameAction::ToggleFullscreen), "Fullscreen"),
            MenuAction::Rebind(bound) => MenuRow {
                key: Some(if self.controls.rebinding == Some(bound) {
                    String::from("...")
                } else {
                    self.controls.binding_label(bound)
                }),
                label: bound.label().to_owned(),
                section: None,
                slider: None,
                switch: false,
                edge: None,
                tab: false,
                action,
            },
            MenuAction::RestoreDefaultBindings => row(String::from("R"), "Restore defaults"),
            // The end-of-run screens have nowhere to go back to but the menu.
            MenuAction::Back => match self.screen.get() {
                GameScreen::Dead | GameScreen::Complete => {
                    row(String::from("ENTER"), "Return to menu")
                }
                GameScreen::Difficulty => row(key(GameAction::Pause), "Main menu"),
                GameScreen::ConfirmLeave => row(key(GameAction::Pause), "Keep playing"),
                GameScreen::ConfirmErase => row(key(GameAction::Pause), "Keep them"),
                _ => row(key(GameAction::Pause), "Back"),
            },
        }
    }
}

pub(super) fn update_menu(
    mut commands: Commands,
    state: MenuState,
    mut roots: Query<(Entity, &mut Visibility), With<MenuRoot>>,
    mut shown: Local<Option<MenuView>>,
) {
    let view = state.view();
    if *shown == view {
        return;
    }
    for (root, mut visibility) in &mut roots {
        *visibility = if view.is_some() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        let mut root = commands.entity(root);
        root.despawn_children();
        if let Some(view) = &view {
            root.with_children(|parent| view.spawn(parent));
        }
    }
    *shown = view;
}

/// Lights the button the player is on. The standing buttons are dressed each
/// frame rather than rebuilt, so pointing at one never pulls it out from under
/// the pointer.
pub(super) fn highlight_menu_buttons(
    screen: Res<State<GameScreen>>,
    focus: Res<MenuFocus>,
    mut buttons: Query<(
        &MenuButton,
        Option<&MenuEdge>,
        &mut BackgroundColor,
        &mut BorderColor,
        &mut Outline,
    )>,
) {
    let on = focus.lit(*screen.get());
    for (button, edge, mut background, mut border, mut outline) in &mut buttons {
        let lit = on == Some(button.index);
        background.set_if_neq(BackgroundColor(if lit {
            CARD_HIGHLIGHT_BACKGROUND
        } else {
            CARD_BACKGROUND
        }));
        // A button with a colour of its own keeps it either way, and only
        // comes up to full strength under the focus.
        let color = match edge {
            Some(MenuEdge(edge)) if lit => *edge,
            Some(MenuEdge(edge)) => edge.with_alpha(DIMMED_EDGE_ALPHA),
            None if lit => ACTIVE_BORDER,
            None => MUTED,
        };
        border.set_if_neq(BorderColor::all(color));
        outline.set_if_neq(focus_ring(if lit { color } else { Color::NONE }));
    }
}

/// Fills each volume bar to its setting and writes the reading beside it,
/// and writes whether the enemy markers are on.
pub(super) fn update_setting_readings(
    settings: Res<PlayerSettings>,
    mut fills: Query<(&VolumeFill, &mut Node)>,
    mut readings: Query<(&VolumeReading, &mut Text), Without<EnemyMarkersReading>>,
    mut switches: Query<&mut Text, With<EnemyMarkersReading>>,
) {
    for (fill, mut node) in &mut fills {
        node.width = percent(f32::from(settings.volume_of(fill.0)));
    }
    for (reading, mut text) in &mut readings {
        let reading = format!("{}%", settings.volume_of(reading.0));
        if text.0 != reading {
            text.0 = reading;
        }
    }
    let reading = if settings.enemy_markers { "ON" } else { "OFF" };
    for mut text in &mut switches {
        if text.0 != reading {
            text.0 = reading.to_owned();
        }
    }
}

fn text(content: impl Into<String>, font_px: f32, color: Color) -> impl Bundle {
    (
        Text::new(content),
        TextFont {
            font_size: FontSize::Px(font_px),
            ..default()
        },
        TextColor(color),
        Pickable::IGNORE,
    )
}

impl MenuView {
    fn spawn(&self, parent: &mut ChildSpawnerCommands) {
        let compact = self.two_columns;
        let wide = compact || self.table.is_some();
        parent
            .spawn((
                Node {
                    width: percent(if wide { 90 } else { 78 }),
                    max_width: px(if wide { 960 } else { 560 }),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    row_gap: px(12),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|panel| {
                panel.spawn(title(self.title));
                if let Some(subtitle) = &self.subtitle {
                    panel.spawn((
                        text(subtitle.clone(), 18.0, DESCRIPTION_COLOR),
                        TextLayout::justify(Justify::Center),
                        // An aside under the title, not a row to act on.
                        FontRole::Italic,
                        Node {
                            margin: UiRect::bottom(px(8)),
                            ..default()
                        },
                    ));
                }
                panel
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            justify_content: JustifyContent::SpaceBetween,
                            row_gap: px(if compact { 8 } else { 12 }),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|rows| {
                        // The table stands under the tabs, above the rest.
                        let mut table = self.table.as_ref();
                        for (index, row) in self.rows.iter().enumerate() {
                            if !row.tab
                                && let Some(table) = table.take()
                            {
                                table.spawn(rows);
                            }
                            if let Some(section) = row.section {
                                rows.spawn((
                                    text(section, 15.0, DESCRIPTION_COLOR),
                                    FontRole::Display,
                                    Node {
                                        width: percent(100),
                                        margin: UiRect::top(px(if index == 0 { 0 } else { 6 })),
                                        ..default()
                                    },
                                ));
                            }
                            row.spawn(rows, index, compact);
                        }
                    });
                if !self.hints.is_empty() {
                    panel
                        .spawn((
                            Node {
                                flex_direction: FlexDirection::Row,
                                flex_wrap: FlexWrap::Wrap,
                                justify_content: JustifyContent::Center,
                                column_gap: px(24),
                                row_gap: px(8),
                                margin: UiRect::top(px(8)),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|hints| {
                            for hint in &self.hints {
                                hints
                                    .spawn((
                                        Node {
                                            align_items: AlignItems::Center,
                                            column_gap: px(8),
                                            ..default()
                                        },
                                        Pickable::IGNORE,
                                    ))
                                    .with_children(|hint_node| {
                                        hint_node.spawn(key_badge(28.0)).with_child(text(
                                            hint.key.clone(),
                                            14.0,
                                            Color::WHITE,
                                        ));
                                        hint_node.spawn(text(hint.label, 16.0, DESCRIPTION_COLOR));
                                    });
                            }
                        });
                }
            });
    }
}

impl MenuRow {
    fn spawn(&self, parent: &mut ChildSpawnerCommands, index: usize, compact: bool) {
        let mut row = parent.spawn((
            Node {
                width: percent(match (self.tab, compact) {
                    (true, _) => 19,
                    (false, true) => 49,
                    (false, false) => 100,
                }),
                // Rows without a key badge (the volume sliders) keep the
                // height of the rows that have one.
                min_height: px(if compact || self.tab { 48 } else { 72 }),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(16),
                padding: UiRect::axes(px(16), px(if compact { 6 } else { 12 })),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(CARD_BACKGROUND),
            BorderColor::all(MUTED),
            // No `Pickable::IGNORE` here, and one on everything inside:
            // the row is what the mouse points at and clicks.
            MenuButton {
                action: self.action,
                index,
            },
        ));
        if let Some(edge) = self.edge {
            row.insert(MenuEdge(edge));
        }
        row.with_children(|row| {
            let (badge_px, key_font_px, label_font_px) = if compact {
                (32.0, 15.0, 16.0)
            } else {
                (44.0, 20.0, 22.0)
            };
            if let Some(key) = &self.key {
                row.spawn(key_badge(badge_px)).with_child(text(
                    key.clone(),
                    key_font_px,
                    Color::WHITE,
                ));
            }
            row.spawn((
                text(self.label.clone(), label_font_px, Color::WHITE),
                Node {
                    flex_grow: 1.0,
                    min_width: px(0),
                    ..default()
                },
            ));
            if let Some(channel) = self.slider {
                row.spawn((
                    Node {
                        width: px(180),
                        height: px(12),
                        border_radius: BorderRadius::all(px(3)),
                        ..default()
                    },
                    BackgroundColor(KEY_BACKGROUND),
                    VolumeBar(channel),
                    Pickable::IGNORE,
                ))
                .with_child((
                    Node {
                        width: percent(0),
                        height: percent(100),
                        border_radius: BorderRadius::all(px(3)),
                        ..default()
                    },
                    BackgroundColor(ACTIVE_BORDER),
                    VolumeFill(channel),
                    Pickable::IGNORE,
                ));
                row.spawn((
                    text(String::new(), label_font_px, DESCRIPTION_COLOR),
                    TextLayout::justify(Justify::Right),
                    Node {
                        min_width: px(64),
                        ..default()
                    },
                    VolumeReading(channel),
                ));
            }
            if self.switch {
                row.spawn((
                    text(String::new(), label_font_px, DESCRIPTION_COLOR),
                    TextLayout::justify(Justify::Right),
                    Node {
                        min_width: px(64),
                        ..default()
                    },
                    EnemyMarkersReading,
                ));
            }
        });
    }
}
