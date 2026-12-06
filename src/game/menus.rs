//! Main, pause, settings, controls, and end-of-run menus, drawn in the bonus
//! screen's card style.
//!
//! Every row is a button: the mouse points at it and clicks it, the arrows
//! walk to it, and the confirm key presses it. What each one does is a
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

pub(super) use actions::{
    MenuAction, MenuFocus, PendingLeave, SlotChoice, SlotPurpose, VolumeChannel,
};
pub(super) use input::{MenuPressed, navigate_menus};

#[derive(Component)]
pub(super) struct MenuRoot;

/// The main menu's buttons are words with no card: the one the focus stands
/// on is lit and marked by a short crimson line beside it, the others dim.
/// The line, and the words, of the button at this index.
#[derive(Component, Clone, Copy)]
pub(super) struct CornerMark(usize);
#[derive(Component, Clone, Copy)]
pub(super) struct CornerLabel(usize);

/// The crimson of the hero's threads, marking the main menu's focus.
const CORNER_MARK_COLOR: Color = Color::srgb(0.85, 0.22, 0.32);
const CORNER_MARK_PX: f32 = 28.0;
/// How strongly the main menu's words show while the focus is elsewhere.
const CORNER_DIM_ALPHA: f32 = 0.5;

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
    /// Long lists (the controls) are laid out in two columns of compact rows.
    two_columns: bool,
    /// Numbers laid out above the buttons: the stats, and a run summed up on
    /// the screen it ends on.
    table: Option<StatsTable>,
    /// The experience bar under them, which only the screen a run ends on
    /// lays out; `run_end.rs` runs it.
    experience: bool,
    /// The main menu stands in the bottom right corner, leaving the scene
    /// behind it to the hero; every other menu stands in the middle.
    corner: bool,
    save_cards: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct MenuRow {
    /// The heading of the section this row opens, drawn above it.
    section: Option<&'static str>,
    /// The key a controls row is bound to, on its badge.
    key: Option<String>,
    label: String,
    /// A smaller line under the label: when a save was last played.
    detail: Option<String>,
    /// Smaller lines at the row's far end: how long a save was played, and
    /// how far it went.
    aside: Option<String>,
    /// Volume rows draw a bar, whose level is dressed on separately.
    slider: Option<VolumeChannel>,
    /// The enemy markers' row reads ON or OFF, dressed on separately too.
    switch: bool,
    action: MenuAction,
}

impl MenuRow {
    fn spawn_delete(&self, parent: &mut ChildSpawnerCommands, index: usize) {
        parent
            .spawn((
                Node {
                    align_self: AlignSelf::Center,
                    align_items: AlignItems::Center,
                    column_gap: px(8),
                    border: UiRect::bottom(px(1)),
                    padding: UiRect::all(px(8)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                BorderColor::all(Color::NONE),
                MenuButton {
                    action: self.action,
                    index,
                },
            ))
            .with_children(|button| {
                // A small outlined bin, drawn in UI geometry so no font glyph is needed.
                button
                    .spawn((
                        Node {
                            width: px(16),
                            height: px(20),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|icon| {
                        for (left, top, width, height) in [
                            (5, 0, 6, 2),
                            (0, 4, 16, 2),
                            (2, 8, 2, 10),
                            (12, 8, 2, 10),
                            (2, 18, 12, 2),
                        ] {
                            icon.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(left),
                                    top: px(top),
                                    width: px(width),
                                    height: px(height),
                                    ..default()
                                },
                                BackgroundColor(CORNER_MARK_COLOR),
                                Pickable::IGNORE,
                            ));
                        }
                    });
                button.spawn(text(&self.label, 18.0, CORNER_MARK_COLOR));
            });
    }

    /// A button that says what it does.
    fn action(label: impl Into<String>, action: MenuAction) -> Self {
        Self {
            section: None,
            key: None,
            label: label.into(),
            detail: None,
            aside: None,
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
            detail: None,
            aside: None,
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
            detail: None,
            aside: None,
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

#[derive(SystemParam)]
pub(super) struct MenuState<'w> {
    screen: Res<'w, State<GameScreen>>,
    session: Res<'w, RunSession>,
    data: Res<'w, GameData>,
    controls: Res<'w, ControlBindings>,
    pending_leave: Res<'w, PendingLeave>,
    stats: Res<'w, PlayerStats>,
    title: Res<'w, Title>,
    save: Res<'w, PlayerSave>,
    choice: Res<'w, SlotChoice>,
}

impl MenuState<'_> {
    fn view(&self) -> Option<MenuView> {
        let screen = *self.screen.get();
        // The buttons, their order and their look all come from one list, so
        // what is drawn and what the arrows walk can never disagree.
        let rows = || {
            MenuAction::of(screen, &self.save, &self.choice)
                .into_iter()
                .map(|action| self.row(action))
        };
        let plain = |title, subtitle| MenuView {
            title,
            subtitle,
            rows: rows().collect(),
            two_columns: false,
            table: None,
            experience: false,
            corner: false,
            save_cards: screen == GameScreen::Saves
                && self.choice.deleting.is_none()
                && self.choice.overwriting.is_none(),
        };
        // The run that just ended, summed up, when it was counted.
        let ended = || self.stats.ended.as_ref().map(StatsTable::of_run);
        let view = match screen {
            // No buttons until a press has woken the opening screen.
            GameScreen::MainMenu
                if !matches!(self.title.stage, TitleStage::Awake | TitleStage::Leaping) =>
            {
                return None;
            }
            GameScreen::MainMenu => MenuView {
                corner: true,
                ..plain("AFTERWARD", None)
            },
            GameScreen::Paused => plain("PAUSED", None),
            // A run given up pays no experience at all, which is worth
            // saying before it is: it is the one thing that cannot be
            // earned back by playing the same rooms again.
            GameScreen::ConfirmLeave => plain(
                if self.pending_leave.0 == Some(MenuAction::Restart) {
                    "RESTART?"
                } else {
                    "LEAVE THE RUN?"
                },
                Some(String::from(
                    "Your current run, and the experience it earned, will be lost.",
                )),
            ),
            GameScreen::Settings => plain("SETTINGS", None),
            GameScreen::Saves => {
                match (
                    self.choice.deleting,
                    self.choice.overwriting,
                    self.choice.purpose,
                ) {
                    (Some(index), _, _) => plain(
                        match index {
                            0 => "DELETE SAVE 1?",
                            1 => "DELETE SAVE 2?",
                            _ => "DELETE SAVE 3?",
                        },
                        Some(String::from(
                            "Everything kept in it will be lost, and it cannot be undone.",
                        )),
                    ),
                    (None, Some(index), _) => plain(
                        match index {
                            0 => "START SAVE 1 OVER?",
                            1 => "START SAVE 2 OVER?",
                            _ => "START SAVE 3 OVER?",
                        },
                        Some(String::from("Everything kept in it will be lost.")),
                    ),
                    (None, None, SlotPurpose::Continue) => plain("CONTINUE", None),
                    (None, None, SlotPurpose::New) => plain(
                        "NEW GAME",
                        Some(String::from(
                            "Every save is in use: pick one to start over.",
                        )),
                    ),
                }
            }
            GameScreen::Controls => MenuView {
                two_columns: true,
                ..plain(
                    "CONTROLS",
                    self.controls
                        .rebinding
                        .is_some()
                        .then(|| String::from("PRESS A KEY TO BIND")),
                )
            },
            GameScreen::Dead => MenuView {
                table: ended(),
                experience: true,
                ..plain(
                    "",
                    Some(format!("Fell in room {:02}", self.session.room_id)),
                )
            },
            GameScreen::Complete => MenuView {
                table: ended(),
                experience: true,
                ..plain("CHAPTER ONE CLEARED", None)
            },
            _ => return None,
        };
        Some(view)
    }

    /// A save as the saves screen lists it: its number and when it was last
    /// played, and at its far end how long it was played and how far it
    /// went; or that it is empty.
    fn slot_row(&self, index: usize, action: MenuAction) -> MenuRow {
        let mut row = MenuRow::action(format!("Save {}", index + 1), action);
        let Some(slot) = self.save.saved(index) else {
            row.detail = Some(String::from(match self.choice.purpose {
                SlotPurpose::Continue => "Empty: starts a new game",
                SlotPurpose::New => "Empty",
            }));
            return row;
        };
        let played_on = slot
            .last_played_s
            .and_then(|seconds| jiff::Timestamp::from_second(seconds).ok())
            .map(|stamp| {
                stamp
                    .to_zoned_datetime(jiff::tz::TimeZone::system())
                    .strftime("%-d %b %Y, %H:%M")
                    .to_string()
            });
        row.detail = Some(played_on.map_or_else(
            // A game saved before the dates were kept.
            || String::from("Last played: unknown"),
            |on| format!("Last played {on}"),
        ));
        let minutes = std::time::Duration::try_from_secs_f64(slot.play_time_s)
            .unwrap_or_default()
            .as_secs()
            / 60;
        let played = match (minutes / 60, minutes % 60) {
            (0, 0) => String::from("Under a minute"),
            (0, minutes) => format!("{minutes} min"),
            (hours, minutes) => format!("{hours} h {minutes:02} min"),
        };
        let level = self
            .data
            .gameplay
            .progression
            .standing(slot.experience)
            .level;
        row.aside = Some(format!("{played} played\nLevel {level}"));
        row
    }

    /// How one button is drawn: what it says, and for a controls row the key
    /// it is bound to.
    fn row(&self, action: MenuAction) -> MenuRow {
        let row = |label: &str| MenuRow::action(label, action);
        match action {
            MenuAction::ContinueGame => row("Continue"),
            MenuAction::NewGame => row("New"),
            MenuAction::PickSlot(index) => self.slot_row(index, action),
            MenuAction::Overwrite => row("Start over"),
            MenuAction::DeleteSlot(_) => row("Delete"),
            MenuAction::ConfirmDelete => row("Delete"),
            MenuAction::ReturnToHub => row("Continue"),
            MenuAction::Continue => row("Continue"),
            MenuAction::Restart => row("Restart"),
            MenuAction::OpenSettings => row("Settings"),
            MenuAction::OpenEditor => row("Debug editor"),
            MenuAction::LeaveRun => row("Main menu"),
            MenuAction::ConfirmLeave => match self.pending_leave.0 {
                Some(MenuAction::Restart) => row("Restart"),
                _ => row("Main menu"),
            },
            MenuAction::Quit => row("Quit"),
            MenuAction::Volume(VolumeChannel::Music) => {
                MenuRow::volume("Music", VolumeChannel::Music).opening("AUDIO")
            }
            MenuAction::Volume(VolumeChannel::Sound) => {
                MenuRow::volume("Sound", VolumeChannel::Sound)
            }
            MenuAction::ToggleEnemyMarkers => {
                MenuRow::switch("Enemy markers", action).opening("GAMEPLAY")
            }
            MenuAction::OpenControls => row("Controls").opening("SYSTEM"),
            MenuAction::ToggleFullscreen => row("Fullscreen"),
            MenuAction::Rebind(bound) => MenuRow {
                key: Some(if self.controls.rebinding == Some(bound) {
                    String::from("...")
                } else {
                    self.controls.binding_label(bound)
                }),
                label: bound.label().to_owned(),
                detail: None,
                aside: None,
                section: None,
                slider: None,
                switch: false,
                action,
            },
            MenuAction::RestoreDefaultBindings => row("Restore defaults"),
            // A won run has nowhere to go back to but the menu.
            MenuAction::Back => match self.screen.get() {
                GameScreen::Complete => row("Return to menu"),
                GameScreen::ConfirmLeave => row("Keep playing"),
                GameScreen::Saves
                    if self.choice.overwriting.is_some() || self.choice.deleting.is_some() =>
                {
                    row("Keep it")
                }
                _ => row("Back"),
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
    mut marks: Query<(&CornerMark, &mut Node), Without<MenuButton>>,
    mut labels: Query<(&CornerLabel, &mut TextColor)>,
) {
    let on = focus.lit(*screen.get());
    for (mark, mut node) in &mut marks {
        let width = px(if on == Some(mark.0) {
            CORNER_MARK_PX
        } else {
            0.0
        });
        if node.width != width {
            node.width = width;
        }
    }
    for (label, mut color) in &mut labels {
        color.set_if_neq(TextColor(if on == Some(label.0) {
            Color::WHITE
        } else {
            DESCRIPTION_COLOR.with_alpha(CORNER_DIM_ALPHA)
        }));
    }
    for (button, mut background, mut border, mut outline) in &mut buttons {
        let lit = on == Some(button.index);
        // The main menu's buttons are words alone.
        if *screen.get() == GameScreen::MainMenu
            || matches!(button.action, MenuAction::DeleteSlot(_))
        {
            background.set_if_neq(BackgroundColor(Color::NONE));
            border.set_if_neq(BorderColor::all(
                if lit && matches!(button.action, MenuAction::DeleteSlot(_)) {
                    CORNER_MARK_COLOR
                } else {
                    Color::NONE
                },
            ));
            outline.set_if_neq(focus_ring(Color::NONE));
            continue;
        }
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
        let wide = compact || self.table.is_some() || self.experience || self.save_cards;
        // The main menu's buttons stand larger, alone in their corner.
        let scale = if self.corner { CORNER_SCALE } else { 1.0 };
        let (width, max_width) = match (self.corner, wide) {
            (true, _) => (40, 588),
            (false, true) if self.experience || self.save_cards => (90, 1200),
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
                    row_gap: px(if self.corner { 4.0 } else { 12.0 * scale }),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|panel| {
                if !self.title.is_empty() {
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
                }
                if let Some(subtitle) = &self.subtitle {
                    panel.spawn((
                        text(
                            subtitle.clone(),
                            if self.experience { 30.0 } else { 18.0 },
                            DESCRIPTION_COLOR,
                        ),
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
                            row_gap: px(if compact {
                                8.0
                            } else if self.corner {
                                0.0
                            } else {
                                12.0 * scale
                            }),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|rows| {
                        // The table stands above the buttons, and the
                        // experience the run earned under it.
                        if let Some(table) = &self.table {
                            table.spawn(rows);
                        }
                        if self.experience {
                            run_end::spawn_experience_panel(rows);
                        }
                        if self.save_cards {
                            for (index, row) in
                                self.rows.iter().enumerate().filter(|(_, row)| {
                                    matches!(row.action, MenuAction::PickSlot(_))
                                })
                            {
                                rows.spawn((
                                    Node {
                                        width: percent(31.5),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: px(12),
                                        ..default()
                                    },
                                    Pickable::IGNORE,
                                ))
                                .with_children(|column| {
                                    row.spawn(column, index, false, 1.25);
                                    if let MenuAction::PickSlot(slot) = row.action
                                        && let Some((index, delete)) =
                                            self.rows.iter().enumerate().find(|(_, row)| {
                                                row.action == MenuAction::DeleteSlot(slot)
                                            })
                                    {
                                        delete.spawn_delete(column, index);
                                    }
                                });
                            }
                            return;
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
                            if self.corner {
                                row.spawn_in_the_corner(rows, index, scale);
                            } else {
                                row.spawn(rows, index, compact, scale);
                            }
                        }
                    });
            });
    }
}

impl MenuRow {
    /// A main menu button: its words, right-aligned, and the line that
    /// marks it when the focus stands on it.
    fn spawn_in_the_corner(&self, parent: &mut ChildSpawnerCommands, index: usize, scale: f32) {
        parent
            .spawn((
                Node {
                    width: percent(100),
                    min_height: px(44.0 * scale),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::FlexEnd,
                    align_items: AlignItems::Center,
                    column_gap: px(14.0 * scale),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                BorderColor::all(Color::NONE),
                MenuButton {
                    action: self.action,
                    index,
                },
            ))
            .with_children(|row| {
                row.spawn((
                    Node {
                        width: px(0),
                        height: px(2),
                        ..default()
                    },
                    BackgroundColor(CORNER_MARK_COLOR),
                    CornerMark(index),
                    Pickable::IGNORE,
                ));
                row.spawn((
                    text(self.label.to_uppercase(), 24.0 * scale, Color::WHITE),
                    TextShadow {
                        offset: Vec2::splat(2.0),
                        color: Color::srgba(0.0, 0.0, 0.0, 0.6),
                    },
                    FontRole::Display,
                    CornerLabel(index),
                ));
            });
    }

    fn spawn(&self, parent: &mut ChildSpawnerCommands, index: usize, compact: bool, scale: f32) {
        let mut row = parent.spawn((
            Node {
                width: percent(if compact { 49 } else { 100 }),
                // Rows without a key badge (the volume sliders) keep the
                // height of the rows that have one.
                min_height: px(if matches!(self.action, MenuAction::PickSlot(_)) {
                    260.0
                } else if compact {
                    48.0
                } else {
                    72.0 * scale
                }),
                flex_direction: if matches!(self.action, MenuAction::PickSlot(_)) {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                align_items: if matches!(self.action, MenuAction::PickSlot(_)) {
                    AlignItems::Stretch
                } else {
                    AlignItems::Center
                },
                row_gap: px(24),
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
            let detail_font_px = label_font_px * 0.72;
            row.spawn((
                Node {
                    flex_grow: 1.0,
                    min_width: px(0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|words| {
                words.spawn(text(self.label.clone(), label_font_px, Color::WHITE));
                if let Some(detail) = &self.detail {
                    words.spawn((
                        text(detail.clone(), detail_font_px, DESCRIPTION_COLOR),
                        FontRole::Regular,
                    ));
                }
            });
            if let Some(aside) = &self.aside {
                row.spawn((
                    text(aside.clone(), detail_font_px, DESCRIPTION_COLOR),
                    TextLayout::justify(Justify::Left),
                    FontRole::Regular,
                ));
            }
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
