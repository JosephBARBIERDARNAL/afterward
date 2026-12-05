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
use crate::game::stats::StatsTable;
use crate::game::{
    title::{Title, TitleStage},
    ui_style::{
        ACTIVE_BORDER, CARD_BACKGROUND, CARD_HIGHLIGHT_BACKGROUND, DESCRIPTION_COLOR,
        KEY_BACKGROUND, MUTED, TITLE_FONT_PX, focus_ring, key_badge, overlay_root, title,
    },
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

/// The filled part of a volume bar, and the reading beside it.
#[derive(Component, Clone, Copy)]
pub(super) struct VolumeFill(VolumeChannel);

#[derive(Component, Clone, Copy)]
pub(super) struct VolumeReading(VolumeChannel);

/// The ON or OFF beside the enemy markers' switch.
#[derive(Component, Clone, Copy)]
pub(super) struct EnemyMarkersReading;

/// How much larger the main menu's buttons, and its title, stand than any
/// other menu's.
const CORNER_SCALE: f32 = 1.4;
const CORNER_TITLE_SCALE: f32 = 2.5;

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
    /// Numbers laid out above the buttons: the stats, and a run summed up on
    /// the screen it ends on.
    table: Option<StatsTable>,
    /// The main menu stands in the bottom right corner, leaving the scene
    /// behind it to the hero; every other menu stands in the middle.
    corner: bool,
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
    action: MenuAction,
}

impl MenuRow {
    /// A row with a letter or key on its badge, which presses it from anywhere
    /// on the screen; none when nothing at hand does (a letter, while the pad
    /// is in use).
    fn action(key: Option<String>, label: impl Into<String>, action: MenuAction) -> Self {
        Self {
            section: None,
            key,
            label: label.into(),
            slider: None,
            switch: false,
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
    pending_leave: Res<'w, PendingLeave>,
    stats: Res<'w, PlayerStats>,
    title: Res<'w, Title>,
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
            corner: false,
        };
        // The run that just ended, summed up, when it was counted.
        let ended = || self.stats.ended.as_ref().map(StatsTable::of_run);
        let view = match screen {
            // No buttons until a press has woken the opening screen.
            GameScreen::MainMenu if self.title.stage != TitleStage::Awake => return None,
            GameScreen::MainMenu => MenuView {
                corner: true,
                ..plain("AFTERWARD", None)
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
                corner: false,
            },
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
                    corner: false,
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
        let row = |badge: Option<String>, label: &str| MenuRow::action(badge, label, action);
        // A pad has no letters: while it is in use, a row pressed by a letter
        // shows no badge, the rows the confirm key presses name the pad's
        // confirm button, and the way back names its back button.
        let pad = self.controls.pad_in_use;
        let letter = |letter: &str| (!pad).then(|| letter.to_owned());
        let confirm = |keyboard: String| {
            Some(if pad {
                key(GameAction::Confirm)
            } else {
                keyboard
            })
        };
        let back = Some(key(if pad {
            GameAction::Back
        } else {
            GameAction::Pause
        }));
        match action {
            MenuAction::BeginRun => row(confirm(key(GameAction::Interact)), "Begin"),
            MenuAction::ReturnToHub => row(confirm(String::from("ENTER")), "Continue"),
            MenuAction::Continue => row(confirm(String::from("ENTER")), "Continue"),
            MenuAction::Restart => row(letter("R"), "Restart"),
            MenuAction::OpenSettings => row(letter("S"), "Settings"),
            MenuAction::OpenEditor => row(letter("D"), "Debug editor"),
            MenuAction::LeaveRun => row(letter("M"), "Main menu"),
            MenuAction::ConfirmLeave => match self.pending_leave.0 {
                Some(MenuAction::Restart) => row(letter("R"), "Restart"),
                _ => row(letter("M"), "Main menu"),
            },
            MenuAction::Quit => row(letter("Q"), "Quit"),
            MenuAction::Volume(VolumeChannel::Music) => {
                MenuRow::volume("Music", VolumeChannel::Music).opening("AUDIO")
            }
            MenuAction::Volume(VolumeChannel::Sound) => {
                MenuRow::volume("Sound", VolumeChannel::Sound)
            }
            MenuAction::ToggleEnemyMarkers => {
                MenuRow::switch("Enemy markers", action).opening("GAMEPLAY")
            }
            MenuAction::OpenControls => row(letter("C"), "Controls").opening("SYSTEM"),
            // The pad has no button for it.
            MenuAction::ToggleFullscreen => row(
                (!pad).then(|| key(GameAction::ToggleFullscreen)),
                "Fullscreen",
            ),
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
                action,
            },
            MenuAction::RestoreDefaultBindings => row(letter("R"), "Restore defaults"),
            // A won run has nowhere to go back to but the menu.
            MenuAction::Back => match self.screen.get() {
                GameScreen::Complete => row(confirm(String::from("ENTER")), "Return to menu"),
                GameScreen::ConfirmLeave => row(back, "Keep playing"),
                _ => row(back, "Back"),
            },
        }
    }
}

pub(super) fn update_menu(
    mut commands: Commands,
    state: MenuState,
    mut roots: Query<(Entity, &mut Visibility, &mut Node), With<MenuRoot>>,
    mut shown: Local<Option<MenuView>>,
) {
    let view = state.view();
    if *shown == view {
        return;
    }
    let corner = view.as_ref().is_some_and(|view| view.corner);
    for (root, mut visibility, mut node) in &mut roots {
        *visibility = if view.is_some() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        // In the corner: flush right, a fifth of the screen up from its foot.
        let (align, padding) = if corner {
            (
                AlignItems::FlexEnd,
                UiRect {
                    right: Val::Vw(2.5),
                    bottom: Val::Vh(20.0),
                    ..default()
                },
            )
        } else {
            (AlignItems::Center, UiRect::ZERO)
        };
        node.justify_content = if corner {
            JustifyContent::FlexEnd
        } else {
            JustifyContent::Center
        };
        node.align_items = align;
        node.padding = padding;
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
        &mut BackgroundColor,
        &mut BorderColor,
        &mut Outline,
    )>,
) {
    let on = focus.lit(*screen.get());
    for (button, mut background, mut border, mut outline) in &mut buttons {
        let lit = on == Some(button.index);
        background.set_if_neq(BackgroundColor(if lit {
            CARD_HIGHLIGHT_BACKGROUND
        } else {
            CARD_BACKGROUND
        }));
        let color = if lit { ACTIVE_BORDER } else { MUTED };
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
        // The main menu's buttons stand larger, alone in their corner.
        let scale = if self.corner { CORNER_SCALE } else { 1.0 };
        let (width, max_width) = match (self.corner, wide) {
            (true, _) => (40, 588),
            (false, true) => (90, 960),
            (false, false) => (78, 560),
        };
        parent
            .spawn((
                Node {
                    width: percent(width),
                    min_width: px(if self.corner { 420 } else { 0 }),
                    max_width: px(max_width),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    row_gap: px(12.0 * scale),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|panel| {
                let mut heading = panel.spawn(title(self.title));
                if self.corner {
                    heading.insert((
                        TextLayout::justify(Justify::Right),
                        TextFont {
                            font_size: FontSize::Px(TITLE_FONT_PX * CORNER_TITLE_SCALE),
                            ..default()
                        },
                    ));
                }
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
                            row_gap: px(if compact { 8.0 } else { 12.0 * scale }),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|rows| {
                        // The table stands above the buttons.
                        if let Some(table) = &self.table {
                            table.spawn(rows);
                        }
                        for (index, row) in self.rows.iter().enumerate() {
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
                            row.spawn(rows, index, compact, scale);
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
    fn spawn(&self, parent: &mut ChildSpawnerCommands, index: usize, compact: bool, scale: f32) {
        let mut row = parent.spawn((
            Node {
                width: percent(if compact { 49 } else { 100 }),
                // Rows without a key badge (the volume sliders) keep the
                // height of the rows that have one.
                min_height: px(if compact { 48.0 } else { 72.0 * scale }),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(16.0 * scale),
                padding: UiRect::axes(
                    px(16.0 * scale),
                    px(if compact { 6.0 } else { 12.0 * scale }),
                ),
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
        row.with_children(|row| {
            let (badge_px, key_font_px, label_font_px) = if compact {
                (32.0, 15.0, 16.0)
            } else {
                (44.0 * scale, 20.0 * scale, 22.0 * scale)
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
