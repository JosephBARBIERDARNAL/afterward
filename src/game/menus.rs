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
    ui_motion::{Appear, Disappear, FocusBlend, LIST_SLIDE_PX, PAGE_SLIDE_PX, PressFlash, mix},
    ui_style::{
        ACCENT, BODY_PX, HEADING_PX, KEY_BACKGROUND, PanelFrames, TEXT, TEXT_BODY, TEXT_DIM,
        TEXT_MUTED, TITLE_PX, focus_ring, key_badge, label, overlay_root, panel_node, text_shadow,
        title,
    },
};
use bevy::text::FontSize;

mod actions;
mod input;

pub(super) use actions::{
    MenuAction, MenuFocus, PausedIn, PendingLeave, SlotChoice, SlotPurpose, VolumeChannel,
};
pub(super) use input::{MenuPressed, navigate_menus};

#[derive(Component)]
pub(super) struct MenuRoot;

/// A list's buttons are words with no card: the one the focus stands on is
/// lit and marked by a short crimson line beside it, the others dim.
/// The line, and the words, of the button at this index.
#[derive(Component, Clone, Copy)]
pub(super) struct RowMark(usize);
#[derive(Component, Clone, Copy)]
pub(super) struct RowLabel(usize);

/// The frame of the save card at this index, lit when the focus is on it.
#[derive(Component, Clone, Copy)]
pub(super) struct CardFrame(usize);

/// A menu's own sizes, larger than the type scale's: a menu is read from a
/// sofa as often as from a desk. Its items, the two-column controls list's,
/// what a row sets, and its section headers.
const MENU_ITEM_PX: f32 = 34.0;
const MENU_COMPACT_PX: f32 = 22.0;
const MENU_VALUE_PX: f32 = 24.0;
const MENU_SECTION_PX: f32 = 18.0;

/// The line marking the focus: on the main menu, and in every other list.
const CORNER_MARK_PX: f32 = 28.0;
const ROW_MARK_PX: f32 = 16.0;
/// The line's length on a button just pressed.
const PRESSED_MARK_PX: f32 = 20.0;
/// How far a list's words step aside as the focus comes onto them.
const ROW_SHIFT_PX: f32 = 4.0;
/// How strongly the main menu's words show while the focus is elsewhere.
const CORNER_DIM_ALPHA: f32 = 0.5;

/// A menu button: what it does, and where it stands in its menu.
#[derive(Component, Clone, Copy)]
#[require(Outline, FocusBlend)]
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

/// The ON or OFF beside a switch.
#[derive(Component, Clone, Copy)]
pub(super) struct SwitchReading(Switch);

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
    switch: Option<Switch>,
    action: MenuAction,
}

impl MenuRow {
    fn spawn_delete(&self, parent: &mut ChildSpawnerCommands, index: usize) {
        parent
            .spawn((
                Node {
                    // At the card's right edge, clear of the hero sitting
                    // on the roof below the first.
                    align_self: AlignSelf::FlexEnd,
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
                                BackgroundColor(ACCENT),
                                Pickable::IGNORE,
                            ));
                        }
                    });
                button.spawn(text(&self.label, 18.0, ACCENT));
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
            switch: None,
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
            switch: None,
            action: MenuAction::Volume(channel),
        }
    }

    /// A row that is on or off, flipped by pressing it or by the left and
    /// right keys.
    fn switch(label: &str, switch: Switch) -> Self {
        Self {
            section: None,
            key: None,
            label: label.to_owned(),
            detail: None,
            aside: None,
            slider: None,
            switch: Some(switch),
            action: MenuAction::Toggle(switch),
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
    start_room: Res<'w, StartRoom>,
}

impl MenuState<'_> {
    fn view(&self) -> Option<MenuView> {
        let screen = *self.screen.get();
        // The buttons, their order and their look all come from one list, so
        // what is drawn and what the arrows walk can never disagree.
        let rows = || {
            MenuAction::of(
                screen,
                &self.save,
                &self.choice,
                PausedIn::of(&self.session, *self.start_room),
            )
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
            GameScreen::Paused => plain("", None),
            // A run given up pays no experience at all, which is worth
            // saying before it is: it is the one thing that cannot be
            // earned back by playing the same rooms again.
            GameScreen::ConfirmLeave => plain(
                if self.pending_leave.0 == Some(MenuAction::Restart) {
                    "RESTART?"
                } else {
                    "GIVE UP?"
                },
                Some(String::from(
                    if self.pending_leave.0 == Some(MenuAction::Restart) {
                        "Your current run, and the experience it earned, will be lost."
                    } else {
                        "Back to the Hub: this run, and the experience it earned, will be lost."
                    },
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
            MenuAction::GiveUp => row("Give up"),
            MenuAction::MainMenu => row("Main menu"),
            MenuAction::ConfirmLeave => match self.pending_leave.0 {
                Some(MenuAction::Restart) => row("Restart"),
                _ => row("Give up"),
            },
            MenuAction::Quit => row("Quit"),
            MenuAction::Volume(VolumeChannel::Music) => {
                MenuRow::volume("Music", VolumeChannel::Music).opening("AUDIO")
            }
            MenuAction::Volume(VolumeChannel::Sound) => {
                MenuRow::volume("Sound", VolumeChannel::Sound)
            }
            MenuAction::Toggle(Switch::EnemyMarkers) => {
                MenuRow::switch("Enemy markers", Switch::EnemyMarkers).opening("GAMEPLAY")
            }
            MenuAction::Toggle(Switch::RunTimer) => MenuRow::switch("Run timer", Switch::RunTimer),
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
                switch: None,
                action,
            },
            MenuAction::RestoreDefaultBindings => row("Restore defaults"),
            MenuAction::Back => match self.screen.get() {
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

/// How deep in the menus a screen stands: a page deeper than the last
/// slides in from the right, one shallower from the left.
fn menu_depth(screen: GameScreen) -> Option<u8> {
    match screen {
        GameScreen::MainMenu | GameScreen::Paused | GameScreen::Dead | GameScreen::Complete => {
            Some(0)
        }
        GameScreen::Saves | GameScreen::Settings | GameScreen::ConfirmLeave => Some(1),
        GameScreen::Controls => Some(2),
        _ => None,
    }
}

/// A page on its way out as the next comes in, laid out where it stood.
#[derive(Component)]
pub(super) struct LeavingPage;

pub(super) fn update_menu(
    mut commands: Commands,
    state: MenuState,
    frames: Res<PanelFrames>,
    mut roots: Query<(Entity, &mut Visibility, &mut Node, Option<&Children>), With<MenuRoot>>,
    (leaving, descendants): (Query<(), With<LeavingPage>>, Query<&Children>),
    mut shown: Local<Option<MenuView>>,
    mut shown_on: Local<Option<GameScreen>>,
) {
    let view = state.view();
    if *shown == view {
        return;
    }
    let screen = *state.screen.get();
    let slide = match (shown_on.and_then(menu_depth), menu_depth(screen)) {
        (Some(was), Some(now)) if now > was => PAGE_SLIDE_PX,
        (Some(was), Some(now)) if now < was => -PAGE_SLIDE_PX,
        _ => 0.0,
    };
    // A page that gives way to another goes out the way the new one does
    // not come in; a menu that closes, or opens, does so at once.
    let crossing = shown.is_some() && view.is_some();
    *shown_on = Some(screen);
    let corner = view.as_ref().is_some_and(|view| view.corner);
    for (root, mut visibility, mut node, children) in &mut roots {
        if crossing {
            let page = commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0),
                        right: px(0),
                        top: px(0),
                        bottom: px(0),
                        flex_direction: node.flex_direction,
                        justify_content: node.justify_content,
                        align_items: node.align_items,
                        padding: node.padding,
                        ..default()
                    },
                    Disappear::to(Vec2::new(-slide, 0.0)),
                    LeavingPage,
                    Pickable::IGNORE,
                    ChildOf(root),
                ))
                .id();
            for child in children
                .iter()
                .flat_map(|children| children.iter())
                .filter(|child| !leaving.contains(*child))
            {
                commands.entity(child).insert(ChildOf(page));
                // Nothing of it answers the focus or the mouse any more.
                for piece in std::iter::once(child).chain(descendants.iter_descendants(child)) {
                    commands
                        .entity(piece)
                        .remove::<(
                            MenuButton,
                            RowMark,
                            RowLabel,
                            CardFrame,
                            VolumeBar,
                            VolumeFill,
                            VolumeReading,
                            SwitchReading,
                        )>()
                        .insert(Pickable::IGNORE);
                }
            }
        }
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
        if !crossing {
            root.despawn_children();
        }
        if let Some(view) = &view {
            root.with_children(|parent| view.spawn(parent, &frames, slide));
        }
    }
    *shown = view;
}

/// Lights the button the player is on. The standing buttons are dressed each
/// frame rather than rebuilt, so pointing at one never pulls it out from under
/// the pointer.
/// What `highlight_menu_buttons` dresses on a button.
type DressedButton = (
    &'static MenuButton,
    &'static mut FocusBlend,
    &'static mut BackgroundColor,
    &'static mut BorderColor,
    &'static mut Outline,
    Has<PressFlash>,
);

pub(super) fn highlight_menu_buttons(
    screen: Res<State<GameScreen>>,
    focus: Res<MenuFocus>,
    time: Res<Time<Real>>,
    mut buttons: Query<DressedButton>,
    mut marks: Query<(&RowMark, &mut Node), Without<MenuButton>>,
    mut labels: Query<(&RowLabel, &mut TextColor, &mut UiTransform)>,
) {
    let on = focus.lit(*screen.get());
    let corner = *screen.get() == GameScreen::MainMenu;
    let mut blends = bevy::platform::collections::HashMap::<usize, f32>::default();
    let mut flashing = None;
    for (button, mut blend, mut background, mut border, mut outline, pressed) in &mut buttons {
        let lit = on == Some(button.index);
        blend.ease(lit, time.delta_secs());
        blends.insert(button.index, blend.shown());
        if pressed {
            flashing = Some(button.index);
        }
        background.set_if_neq(BackgroundColor(Color::NONE));
        outline.set_if_neq(focus_ring(Color::NONE));
        border.set_if_neq(BorderColor::all(
            if lit && matches!(button.action, MenuAction::DeleteSlot(_)) {
                ACCENT
            } else {
                Color::NONE
            },
        ));
    }
    let blend = |index: usize| blends.get(&index).copied().unwrap_or(0.0);
    for (mark, mut node) in &mut marks {
        let width = px(if flashing == Some(mark.0) && !corner {
            PRESSED_MARK_PX
        } else {
            blend(mark.0) * if corner { CORNER_MARK_PX } else { ROW_MARK_PX }
        });
        if node.width != width {
            node.width = width;
        }
    }
    for (label, mut color, mut transform) in &mut labels {
        let shown = blend(label.0);
        let dim = if corner {
            TEXT_BODY.with_alpha(CORNER_DIM_ALPHA)
        } else {
            TEXT_DIM
        };
        color.set_if_neq(TextColor(if flashing == Some(label.0) {
            ACCENT
        } else {
            mix(dim, TEXT, shown)
        }));
        if !corner {
            let shift = Val2::px(ROW_SHIFT_PX * shown, 0.0);
            if transform.translation != shift {
                transform.translation = shift;
            }
        }
    }
}

/// Flashes the button just pressed, the one the press was made on.
pub(super) fn flash_pressed_buttons(
    mut commands: Commands,
    focus: Res<MenuFocus>,
    mut presses: MessageReader<MenuPressed>,
    buttons: Query<(Entity, &MenuButton)>,
) {
    for press in presses.read() {
        for (entity, _) in buttons
            .iter()
            .filter(|(_, button)| button.action == press.action && button.index == focus.index)
        {
            commands.entity(entity).insert(PressFlash::default());
        }
    }
}

/// Lights the frame of the save card the focus stands on.
pub(super) fn light_card_frames(
    screen: Res<State<GameScreen>>,
    focus: Res<MenuFocus>,
    frames: Res<PanelFrames>,
    mut card_frames: Query<(&CardFrame, &mut ImageNode)>,
) {
    let on = focus.lit(*screen.get());
    for (frame, mut image) in &mut card_frames {
        let framed = frames.image(on == Some(frame.0));
        if image.image != framed.image {
            image.image = framed.image;
        }
    }
}

/// Fills each volume bar to its setting and writes the reading beside it,
/// and writes whether the enemy markers are on.
pub(super) fn update_setting_readings(
    settings: Res<PlayerSettings>,
    mut fills: Query<(&VolumeFill, &mut Node)>,
    mut readings: Query<(&VolumeReading, &mut Text), Without<SwitchReading>>,
    mut switches: Query<(&SwitchReading, &mut Text)>,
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
    for (switch, mut text) in &mut switches {
        let reading = if settings.switch(switch.0) {
            "ON"
        } else {
            "OFF"
        };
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
    /// Lays the menu out. A page a level deeper slides in from the right
    /// (`slide` > 0), one back out from the left; its rows come in one
    /// beat after another.
    fn spawn(&self, parent: &mut ChildSpawnerCommands, frames: &PanelFrames, slide: f32) {
        let compact = self.two_columns;
        let wide = compact || self.table.is_some() || self.experience || self.save_cards;
        // The main menu's buttons stand larger, alone in their corner.
        let scale = if self.corner { CORNER_SCALE } else { 1.0 };
        let (width, max_width) = match (self.corner, wide) {
            (true, _) => (40, 588),
            (false, true) if self.experience || self.save_cards => (90, 1200),
            (false, true) => (90, 1120),
            // A list that sets something leaves room for what it sets.
            (false, false)
                if self
                    .rows
                    .iter()
                    .any(|row| row.slider.is_some() || row.switch.is_some()) =>
            {
                (78, 780)
            }
            (false, false) => (60, 520),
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
            // The main menu comes in on its own (`title::ease_the_menu_in`).
            .insert_if(Appear::from(Vec2::new(slide, 0.0)), || !self.corner)
            .with_children(|panel| {
                if !self.title.is_empty() {
                    let mut heading = panel.spawn(title(self.title));
                    if self.corner {
                        heading.insert((
                            TextLayout::justify(Justify::Right),
                            TextFont {
                                font_size: FontSize::Px(TITLE_PX * CORNER_TITLE_SCALE),
                                ..default()
                            },
                        ));
                    }
                }
                match &self.subtitle {
                    // How a run ended is the screen's heading.
                    Some(subtitle) if self.experience => {
                        panel.spawn(title(subtitle.to_uppercase()));
                    }
                    // A question put before its answers, read in a panel.
                    Some(subtitle) => {
                        panel
                            .spawn((
                                panel_node(Node {
                                    margin: UiRect::bottom(px(8)),
                                    ..default()
                                }),
                                Pickable::IGNORE,
                            ))
                            .with_children(|question| {
                                question.spawn(frames.frame(false));
                                question.spawn((
                                    label(subtitle.clone(), MENU_VALUE_PX, TEXT_BODY),
                                    FontRole::Regular,
                                ));
                            });
                    }
                    None => {}
                }
                panel
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            justify_content: JustifyContent::SpaceBetween,
                            row_gap: px(if compact {
                                2.0
                            } else if self.corner || !self.save_cards {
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
                            table.spawn(rows, frames);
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
                                .insert(Appear::row(Vec2::new(0.0, LIST_SLIDE_PX), index))
                                .with_children(|column| {
                                    row.spawn_card(column, index, frames);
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
                                    label(section, MENU_SECTION_PX, TEXT_MUTED),
                                    text_shadow(),
                                    Node {
                                        width: percent(100),
                                        margin: UiRect::top(px(if index == 0 { 0 } else { 10 })),
                                        ..default()
                                    },
                                    Appear::row(Vec2::new(LIST_SLIDE_PX, 0.0), index),
                                ));
                            }
                            if self.corner {
                                row.spawn_in_the_corner(rows, index, scale);
                            } else {
                                row.spawn(rows, index, compact);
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
                    BackgroundColor(ACCENT),
                    RowMark(index),
                    Pickable::IGNORE,
                ));
                row.spawn((
                    text(self.label.to_uppercase(), 24.0 * scale, Color::WHITE),
                    TextShadow {
                        offset: Vec2::splat(2.0),
                        color: Color::srgba(0.0, 0.0, 0.0, 0.6),
                    },
                    FontRole::Display,
                    RowLabel(index),
                ));
            });
    }

    /// A button of a list: its words alone, in the display face, with the
    /// line that marks it when the focus stands on it, and at its far end
    /// what it sets (a volume, a switch) or the key it is bound to.
    fn spawn(&self, parent: &mut ChildSpawnerCommands, index: usize, compact: bool) {
        let label_px = if compact {
            MENU_COMPACT_PX
        } else {
            MENU_ITEM_PX
        };
        parent
            .spawn((
                Node {
                    width: percent(if compact { 49 } else { 100 }),
                    min_height: px(if compact { 44 } else { 62 }),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(12),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                BorderColor::all(Color::NONE),
                // No `Pickable::IGNORE` here, and one on everything inside:
                // the row is what the mouse points at and clicks.
                MenuButton {
                    action: self.action,
                    index,
                },
                Appear::row(Vec2::new(LIST_SLIDE_PX, 0.0), index),
            ))
            .with_children(|row| {
                row.spawn((
                    Node {
                        width: px(0),
                        height: px(2),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BackgroundColor(ACCENT),
                    RowMark(index),
                    Pickable::IGNORE,
                ));
                row.spawn((
                    label(self.label.to_uppercase(), label_px, TEXT_DIM),
                    text_shadow(),
                    FontRole::Display,
                    Node {
                        flex_grow: 1.0,
                        min_width: px(0),
                        ..default()
                    },
                    UiTransform::default(),
                    RowLabel(index),
                ));
                if let Some(key) = &self.key {
                    let (badge_px, key_px) = if compact { (36.0, 17.0) } else { (44.0, 20.0) };
                    row.spawn(key_badge(badge_px))
                        .with_child(label(key.clone(), key_px, TEXT));
                }
                if let Some(channel) = self.slider {
                    row.spawn((
                        Node {
                            width: px(260),
                            height: px(8),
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
                            ..default()
                        },
                        BackgroundColor(ACCENT),
                        VolumeFill(channel),
                        Pickable::IGNORE,
                    ));
                    row.spawn((
                        label(String::new(), MENU_VALUE_PX, TEXT_BODY),
                        text_shadow(),
                        TextLayout::justify(Justify::Right),
                        Node {
                            min_width: px(72),
                            ..default()
                        },
                        VolumeReading(channel),
                    ));
                }
                if let Some(switch) = self.switch {
                    row.spawn((
                        label(String::new(), MENU_VALUE_PX, TEXT_BODY),
                        text_shadow(),
                        TextLayout::justify(Justify::Right),
                        Node {
                            min_width: px(72),
                            ..default()
                        },
                        SwitchReading(switch),
                    ));
                }
            });
    }

    /// A save, as a framed card: its number, when it was last played, and
    /// at its foot how long it was played and how far it went.
    fn spawn_card(&self, parent: &mut ChildSpawnerCommands, index: usize, frames: &PanelFrames) {
        parent
            .spawn((
                panel_node(Node {
                    width: percent(100),
                    min_height: px(220),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    row_gap: px(16),
                    ..default()
                }),
                BackgroundColor(Color::NONE),
                BorderColor::all(Color::NONE),
                MenuButton {
                    action: self.action,
                    index,
                },
            ))
            .with_children(|card| {
                card.spawn((frames.frame(false), CardFrame(index)));
                card.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(6),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|words| {
                    words.spawn((
                        label(self.label.to_uppercase(), HEADING_PX, TEXT),
                        FontRole::Display,
                    ));
                    if let Some(detail) = &self.detail {
                        words.spawn((label(detail.clone(), BODY_PX, TEXT_BODY), FontRole::Regular));
                    }
                });
                if let Some(aside) = &self.aside {
                    card.spawn((label(aside.clone(), BODY_PX, TEXT_MUTED), FontRole::Regular));
                }
            });
    }
}
