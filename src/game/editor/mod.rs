//! Debug room editor (debug builds only). Opened with D from the main menu or
//! the pause menu, it edits the rooms in `GameData` in place, so a playtest
//! runs the edits right away, and saves them back to `rooms/room_NNN.yaml`.
//! A room is shown as its chapter plays it; its backdrop and colorway are the
//! chapter's, saved back to `chapters/chapter_NN.yaml`.

use super::*;
use crate::data::{
    ChapterConfig, DeviceArt, DeviceTag, Fill, Look, Placement, PlatformConfig, PropCatalog,
    PropId, RectH, RoomConfig, RoomEntrance, SpawnPosition, SpawnedEnemy,
};

mod actions;
mod clipboard;
mod draw;
mod hitboxes;
mod inspector;
mod keyboard;
mod layers;
mod overlays;
mod palette;
mod panels;
mod pointer;
mod ui;

use actions::EditorAction;
use clipboard::Clipboard;
use hitboxes::Hitboxes;
use inspector::{Field, Page};
use overlays::Overlays;

/// Grid step, in H, that dragged and nudged positions snap to.
const SNAP_H: f32 = 0.25;
/// Snap step while Alt (Option) is held, for fine placement.
const FINE_SNAP_H: f32 = 0.05;
const MIN_ZOOM: f32 = 0.4;
/// The modifier shortcuts are shown with; Ctrl and Cmd both work everywhere.
const COMMAND_KEY: &str = if cfg!(target_os = "macos") {
    "Cmd"
} else {
    "Ctrl"
};
const MAX_ZOOM: f32 = 4.0;
/// What the playtest settings offer a run to open with: no bonus, a few at
/// random, or every one of them.
const STARTING_BONUSES: [usize; 5] = [0, 5, 10, 15, usize::MAX];

pub(super) struct EditorPlugin;

impl Plugin for EditorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RoomEditor>()
            .add_message::<EditorAction>()
            .add_systems(
                OnEnter(GameScreen::Editor),
                (world::cleanup_room, audio::stop_run_audio, enter_editor).chain(),
            )
            .add_systems(
                OnExit(GameScreen::Editor),
                (world::cleanup_room, exit_editor),
            )
            .add_systems(
                Update,
                (
                    (
                        keyboard::type_text,
                        keyboard::handle_editor_keys,
                        ui::click_buttons,
                        palette::handle_palette,
                        actions::run_actions,
                        pointer::handle_pointer,
                        draw::refresh_room_view.before(hub::wake_the_hub),
                        light_the_edited_room,
                        // Places the redrawn background layers on the camera
                        // before the frame renders, so an edit doesn't flash
                        // them at y = 0.
                        camera::update_background_parallax,
                        draw::draw_overlay,
                        draw::show_wave_labels,
                        overlays::draw_overlays,
                    )
                        .chain(),
                    (
                        ui::style_buttons,
                        panels::refresh_panels,
                        panels::show_cards,
                        layers::update_layers_card,
                        layers::show_layer_opacity,
                        layers::show_layer_drift,
                        palette::show_palette,
                        palette::refresh_palette,
                        palette::recolor_swatch_art,
                    )
                        .chain(),
                )
                    .chain()
                    .run_if(in_state(GameScreen::Editor)),
            );
    }
}

/// Something in a room the editor can select.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EditorItem {
    PlayerSpawn,
    /// Where the room's bonus item lies once every enemy is down.
    Bonus,
    /// The door in, in the room's left wall (`RoomConfig::entrance`).
    Entrance,
    /// The door out, in the room's right wall (`RoomConfig::exit`).
    Exit,
    Enemy(usize),
    Platform(usize),
    Decoration(usize),
    Prop(usize),
    /// A device of the room, with its kind: a device keeps the kind it was
    /// added as, which decides its inspector rows.
    Device(usize, DeviceTag),
    /// A spot an echo of the hero may stand on (the Hub's `echo_spots`).
    Echo(usize),
}

/// What sizes the props and devices a room places: the room file gives only
/// where they stand.
#[derive(Clone, Copy)]
struct Catalogs<'a> {
    props: &'a PropCatalog,
    devices: &'a DeviceArt,
}

impl<'a> From<&'a GameData> for Catalogs<'a> {
    fn from(data: &'a GameData) -> Self {
        Self {
            props: &data.props,
            devices: &data.devices,
        }
    }
}

impl EditorItem {
    /// The item's outline in H: a block's rectangle, a body standing on a
    /// spawn, or a prop's sprite or a device (the size `catalogs` gives it)
    /// standing on its spot.
    fn bounds(self, room: &RoomConfig, catalogs: Catalogs) -> Option<RectH> {
        let body = |x_h: f32, y_h: f32| RectH {
            x: x_h - PLAYER_COLLISION_WIDTH_H / 2.0,
            y: y_h,
            width: PLAYER_COLLISION_WIDTH_H,
            height: 1.0,
        };
        match self {
            Self::PlayerSpawn => room.player_spawn.map(|spawn| body(spawn.x_h, spawn.y_h)),
            Self::Bonus => Some(body(room.bonus.x_h, room.bonus.y_h)),
            Self::Entrance => room.entrance_h(),
            Self::Exit => room.exit_h(),
            Self::Enemy(index) => room
                .enemy_spawns
                .get(index)
                .map(|spawn| body(spawn.position_h.x_h, spawn.position_h.y_h)),
            Self::Echo(index) => room
                .echo_spots
                .get(index)
                .map(|spot| body(spot.x_h, spot.y_h)),
            Self::Platform(index) => room.platforms.get(index).map(|block| block.rect_h),
            Self::Decoration(index) => room
                .decorations
                .get(index)
                .map(|decoration| decoration.rect_h),
            Self::Prop(index) => room.props.get(index).and_then(|placed| {
                let size = catalogs.props.size_h(&placed.prop)?;
                Some(RectH {
                    x: placed.position_h.x_h - size.x / 2.0,
                    y: placed.position_h.y_h,
                    width: size.x,
                    height: size.y,
                })
            }),
            Self::Device(index, _) => room.devices.get(index).map(|device| {
                let bounds = device.bounds_h(catalogs.devices);
                RectH {
                    x: bounds.min.x,
                    y: bounds.min.y,
                    width: bounds.width(),
                    height: bounds.height(),
                }
            }),
        }
    }

    /// How the item is mirrored, turned and faded: the platforms,
    /// decorations, props and devices have one.
    fn placement(self, room: &RoomConfig) -> Option<&Placement> {
        match self {
            Self::Platform(index) => room.platforms.get(index).map(|block| &block.placement),
            Self::Decoration(index) => room
                .decorations
                .get(index)
                .map(|decoration| &decoration.placement),
            Self::Prop(index) => room.props.get(index).map(|placed| &placed.placement),
            Self::Device(index, _) => room.devices.get(index).map(|device| &device.placement),
            Self::PlayerSpawn
            | Self::Bonus
            | Self::Entrance
            | Self::Exit
            | Self::Enemy(_)
            | Self::Echo(_) => None,
        }
    }

    fn placement_mut(self, room: &mut RoomConfig) -> Option<&mut Placement> {
        match self {
            Self::Platform(index) => room
                .platforms
                .get_mut(index)
                .map(|block| &mut block.placement),
            Self::Decoration(index) => room
                .decorations
                .get_mut(index)
                .map(|decoration| &mut decoration.placement),
            Self::Prop(index) => room
                .props
                .get_mut(index)
                .map(|placed| &mut placed.placement),
            Self::Device(index, _) => room
                .devices
                .get_mut(index)
                .map(|device| &mut device.placement),
            Self::PlayerSpawn
            | Self::Bonus
            | Self::Entrance
            | Self::Exit
            | Self::Enemy(_)
            | Self::Echo(_) => None,
        }
    }

    /// The item's outline in H, corner by corner and counter-clockwise: its
    /// `bounds`, turned about their middle as the room turns it.
    fn corners(self, room: &RoomConfig, catalogs: Catalogs) -> Option<[Vec2; 4]> {
        match self {
            Self::Platform(index) => room.platforms.get(index).map(PlatformConfig::corners_h),
            _ if self.is_turned(room) => {
                let rect = self.bounds(room, catalogs)?;
                let placement = self.placement(room)?;
                Some(placement.corners(Rect::new(rect.x, rect.y, rect.right(), rect.top())))
            }
            _ => self.bounds(room, catalogs).map(|rect| {
                [
                    Vec2::new(rect.x, rect.y),
                    Vec2::new(rect.right(), rect.y),
                    Vec2::new(rect.right(), rect.top()),
                    Vec2::new(rect.x, rect.top()),
                ]
            }),
        }
    }

    /// Whether this is an item its room turned. Its edges no longer lie
    /// where `bounds` says, so they are not dragged: it is resized from the
    /// inspector.
    fn is_turned(self, room: &RoomConfig) -> bool {
        self.placement(room)
            .is_some_and(|placement| placement.rotation_deg != 0.0)
    }

    /// The point a drag moves: a block's lower-left corner, or a spawn's or a
    /// prop's feet.
    fn origin(self, room: &RoomConfig) -> Option<Vec2> {
        match self {
            Self::PlayerSpawn => room
                .player_spawn
                .map(|spawn| Vec2::new(spawn.x_h, spawn.y_h)),
            Self::Bonus => Some(Vec2::new(room.bonus.x_h, room.bonus.y_h)),
            Self::Entrance => room.entrance_h().map(|door| Vec2::new(door.x, door.y)),
            Self::Exit => room.exit_h().map(|door| Vec2::new(door.x, door.y)),
            Self::Enemy(index) => room
                .enemy_spawns
                .get(index)
                .map(|spawn| Vec2::new(spawn.position_h.x_h, spawn.position_h.y_h)),
            Self::Echo(index) => room
                .echo_spots
                .get(index)
                .map(|spot| Vec2::new(spot.x_h, spot.y_h)),
            Self::Prop(index) => room
                .props
                .get(index)
                .map(|placed| Vec2::new(placed.position_h.x_h, placed.position_h.y_h)),
            Self::Device(index, _) => room
                .devices
                .get(index)
                .map(|device| Vec2::new(device.position_h.x_h, device.position_h.y_h)),
            Self::Platform(_) | Self::Decoration(_) => {
                self.rect(room).map(|rect| Vec2::new(rect.x, rect.y))
            }
        }
    }

    fn set_origin(self, room: &mut RoomConfig, origin: Vec2) {
        match self {
            Self::PlayerSpawn => {
                room.player_spawn = Some(SpawnPosition {
                    x_h: origin.x,
                    y_h: origin.y,
                });
            }
            Self::Bonus => (room.bonus.x_h, room.bonus.y_h) = origin.into(),
            // The doors keep to their walls: only their floors move.
            Self::Entrance => room.entrance = Some(RoomEntrance { y_h: origin.y }),
            Self::Exit => {
                if let Some(exit) = room.exit.as_mut() {
                    exit.y_h = origin.y;
                }
            }
            Self::Enemy(index) => {
                if let Some(spawn) = room.enemy_spawns.get_mut(index) {
                    (spawn.position_h.x_h, spawn.position_h.y_h) = origin.into();
                }
            }
            Self::Echo(index) => {
                if let Some(spot) = room.echo_spots.get_mut(index) {
                    (spot.x_h, spot.y_h) = origin.into();
                }
            }
            Self::Prop(index) => {
                if let Some(placed) = room.props.get_mut(index) {
                    (placed.position_h.x_h, placed.position_h.y_h) = origin.into();
                }
            }
            Self::Device(index, _) => {
                if let Some(device) = room.devices.get_mut(index) {
                    (device.position_h.x_h, device.position_h.y_h) = origin.into();
                }
            }
            Self::Platform(_) | Self::Decoration(_) => {
                if let Some(rect) = self.rect_mut(room) {
                    (rect.x, rect.y) = origin.into();
                }
            }
        }
    }

    fn rect_mut(self, room: &mut RoomConfig) -> Option<&mut RectH> {
        match self {
            Self::Platform(index) => room.platforms.get_mut(index).map(|block| &mut block.rect_h),
            Self::Decoration(index) => room
                .decorations
                .get_mut(index)
                .map(|decoration| &mut decoration.rect_h),
            Self::PlayerSpawn
            | Self::Bonus
            | Self::Entrance
            | Self::Exit
            | Self::Enemy(_)
            | Self::Echo(_)
            | Self::Prop(_)
            | Self::Device(..) => None,
        }
    }

    /// A block's rectangle, as the room file gives it.
    fn rect(self, room: &RoomConfig) -> Option<RectH> {
        match self {
            Self::Platform(index) => room.platforms.get(index).map(|block| block.rect_h),
            Self::Decoration(index) => room
                .decorations
                .get(index)
                .map(|decoration| decoration.rect_h),
            Self::PlayerSpawn
            | Self::Bonus
            | Self::Entrance
            | Self::Exit
            | Self::Enemy(_)
            | Self::Echo(_)
            | Self::Prop(_)
            | Self::Device(..) => None,
        }
    }

    /// What a platform or decoration is painted with.
    fn fill(self, room: &RoomConfig) -> Option<&Fill> {
        match self {
            Self::Platform(index) => room.platforms.get(index).map(|block| &block.fill),
            Self::Decoration(index) => room
                .decorations
                .get(index)
                .map(|decoration| &decoration.fill),
            Self::PlayerSpawn
            | Self::Bonus
            | Self::Entrance
            | Self::Exit
            | Self::Enemy(_)
            | Self::Echo(_)
            | Self::Prop(_)
            | Self::Device(..) => None,
        }
    }

    fn set_fill(self, room: &mut RoomConfig, fill: &Fill) {
        let slot = match self {
            Self::Platform(index) => room.platforms.get_mut(index).map(|block| &mut block.fill),
            Self::Decoration(index) => room
                .decorations
                .get_mut(index)
                .map(|decoration| &mut decoration.fill),
            Self::PlayerSpawn
            | Self::Bonus
            | Self::Entrance
            | Self::Exit
            | Self::Enemy(_)
            | Self::Echo(_)
            | Self::Prop(_)
            | Self::Device(..) => None,
        };
        if let Some(slot) = slot {
            slot.clone_from(fill);
        }
    }

    /// Removes `items` from the room; the player spawn and bonus stay.
    fn remove_all(room: &mut RoomConfig, items: &[Self]) {
        let mut items = items.to_vec();
        // Later indices first, so removing one keeps the others valid.
        items.sort_by_key(|item| {
            std::cmp::Reverse(match item {
                Self::Platform(index)
                | Self::Enemy(index)
                | Self::Decoration(index)
                | Self::Prop(index)
                | Self::Echo(index)
                | Self::Device(index, _) => *index,
                Self::PlayerSpawn | Self::Bonus | Self::Entrance | Self::Exit => 0,
            })
        });
        for item in items {
            match item {
                // The hero still starts where it let them in.
                Self::Entrance => {
                    room.player_spawn = Some(room.spawn());
                    room.entrance = None;
                }
                Self::Exit => room.exit = None,
                Self::Platform(index) if index < room.platforms.len() => {
                    room.platforms.remove(index);
                }
                Self::Enemy(index) if index < room.enemy_spawns.len() => {
                    room.enemy_spawns.remove(index);
                }
                Self::Decoration(index) if index < room.decorations.len() => {
                    room.decorations.remove(index);
                }
                Self::Prop(index) if index < room.props.len() => {
                    room.props.remove(index);
                }
                Self::Device(index, _) if index < room.devices.len() => {
                    room.devices.remove(index);
                }
                Self::Echo(index) if index < room.echo_spots.len() => {
                    room.echo_spots.remove(index);
                }
                _ => {}
            }
        }
    }

    /// Every item of the room, blocks first.
    fn all(room: &RoomConfig) -> impl Iterator<Item = Self> {
        (0..room.platforms.len())
            .map(Self::Platform)
            .chain((0..room.decorations.len()).map(Self::Decoration))
            .chain((0..room.props.len()).map(Self::Prop))
            .chain(Self::devices(room))
            .chain((0..room.enemy_spawns.len()).map(Self::Enemy))
            .chain((0..room.echo_spots.len()).map(Self::Echo))
            .chain(room.player_spawn.map(|_| Self::PlayerSpawn))
            .chain([Self::Bonus])
            .chain(room.entrance_h().map(|_| Self::Entrance))
            .chain(room.exit.map(|_| Self::Exit))
    }

    /// Every device of the room, with its kind.
    fn devices(room: &RoomConfig) -> impl Iterator<Item = Self> + '_ {
        room.devices
            .iter()
            .enumerate()
            .map(|(index, device)| Self::Device(index, device.kind.tag()))
    }

    /// Spawns are a body's size, props their sprite's and devices what their
    /// values make them; only blocks and decorations resize.
    fn is_body(self) -> bool {
        matches!(
            self,
            Self::PlayerSpawn
                | Self::Bonus
                | Self::Entrance
                | Self::Exit
                | Self::Enemy(_)
                | Self::Echo(_)
                | Self::Prop(_)
                | Self::Device(..)
        )
    }

    fn describe(self, room: &RoomConfig) -> String {
        match self {
            Self::PlayerSpawn => String::from("player spawn"),
            Self::Bonus => String::from("bonus"),
            Self::Entrance => String::from("entrance"),
            Self::Exit => room
                .exit
                .map_or_else(String::new, |exit| format!("exit ({})", exit.transport)),
            Self::Echo(index) => format!("echo spot #{}", index + 1),
            Self::Enemy(index) => room
                .enemy_spawns
                .get(index)
                .map_or_else(String::new, |spawn| match &spawn.enemy {
                    SpawnedEnemy::Slot(slot) => format!("enemy #{} slot {slot}", index + 1),
                    SpawnedEnemy::TypeId(type_id) => format!("enemy #{} {type_id}", index + 1),
                }),
            Self::Platform(index) => format!("platform #{}", index + 1),
            Self::Decoration(index) => room
                .decorations
                .get(index)
                .map_or_else(String::new, |decoration| {
                    format!("decoration #{} ({})", index + 1, decoration.layer)
                }),
            Self::Prop(index) => room.props.get(index).map_or_else(String::new, |placed| {
                format!("prop #{} {} ({})", index + 1, placed.prop, placed.layer)
            }),
            Self::Device(index, tag) => format!("device #{} {tag}", index + 1),
        }
    }

    /// The item under `point`: spawns first, then a prop (which
    /// usually stand in front of something bigger than themselves), then the
    /// smallest block or decoration.
    fn at(room: &RoomConfig, catalogs: Catalogs, point: Vec2) -> Option<Self> {
        // Inside the outline: on the inner side of each of its four edges.
        let contains = |item: &Self| {
            item.corners(room, catalogs).is_some_and(|[a, b, c, d]| {
                [(a, b), (b, c), (c, d), (d, a)]
                    .into_iter()
                    .all(|(from, to)| (to - from).perp_dot(point - from) >= 0.0)
            })
        };
        let spawns = [Self::PlayerSpawn, Self::Bonus]
            .into_iter()
            .chain((0..room.enemy_spawns.len()).rev().map(Self::Enemy))
            .chain((0..room.echo_spots.len()).rev().map(Self::Echo))
            .chain((0..room.props.len()).rev().map(Self::Prop))
            .chain(Self::devices(room))
            .chain([Self::Entrance, Self::Exit]);
        let blocks = (0..room.platforms.len())
            .map(Self::Platform)
            .chain((0..room.decorations.len()).map(Self::Decoration));
        spawns.into_iter().find(contains).or_else(|| {
            blocks.filter(contains).min_by(|a, b| {
                let area = |item: &Self| {
                    item.bounds(room, catalogs)
                        .map_or(f32::INFINITY, |rect| rect.width * rect.height)
                };
                area(a).total_cmp(&area(b))
            })
        })
    }
}

/// Which edges of a block a resize drag moves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Edges {
    left: bool,
    right: bool,
    bottom: bool,
    top: bool,
}

enum Drag {
    /// Moving the selection by dragging `item`, one of its items; `grab` is
    /// the cursor's offset from that item's origin, and `starts` holds each
    /// selected item's origin when the drag began.
    Move {
        item: EditorItem,
        grab: Vec2,
        starts: Vec<(EditorItem, Vec2)>,
        before: RoomConfig,
    },
    Resize {
        item: EditorItem,
        edges: Edges,
        before: RoomConfig,
    },
    /// Panning the view; `anchor` is the world point (in H) held under the cursor.
    Pan { anchor: Vec2 },
    /// Drawing a selection box from `start` (in H) to the cursor.
    Marquee { start: Vec2 },
}

#[derive(Resource)]
struct RoomEditor {
    room_id: u16,
    /// The chapter the room is shown in: its look, its mood and its enemies.
    chapter_id: u8,
    /// What the inspector shows while nothing is selected.
    page: Page,
    /// The selected items; the last one is the primary selection the
    /// inspector describes.
    selected: Vec<EditorItem>,
    hovered: Option<EditorItem>,
    drag: Option<Drag>,
    /// Inspector row Up/Down moves between.
    field: usize,
    /// Text being typed into the current inspector value.
    text_entry: Option<String>,
    /// The typing handled this frame's keys, so shortcuts ignore them.
    keys_consumed: bool,
    /// The mouse position in the room, in H.
    cursor_h: Option<Vec2>,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    /// Each edited room as it is on disk, to tell which rooms are unsaved.
    saved: BTreeMap<u16, RoomConfig>,
    /// Each edited chapter as its file reads on disk, to tell which are unsaved.
    saved_chapters: BTreeMap<u8, String>,
    /// The hitboxes as they are on disk, once one was edited.
    saved_hitboxes: Option<Hitboxes>,
    /// Which of the selected enemy's attacks the hitbox fields show.
    attack: usize,
    /// Who the next added enemy is: the last one placed or picked.
    enemy: Option<SpawnedEnemy>,
    /// What new platforms and decorations are painted with: the last fill picked.
    fill: Option<Fill>,
    /// The prop O adds: the last one placed or picked in the palette.
    prop: Option<PropId>,
    /// The kind of device T adds: the last one placed or picked.
    device: DeviceTag,
    /// The hue the color picker's shades are mixed from, in degrees.
    hue: f32,
    /// Items copied with Cmd+C or Cmd+X, ready to paste into any room.
    clipboard: Option<Clipboard>,
    /// The cursor is over an editor panel, so clicks don't reach the room.
    pointer_over_panel: bool,
    /// The layout overlays that are drawn over the room.
    overlays: Overlays,
    /// The playtest settings are open, on this row: Cmd+R asks how the room
    /// should be played before it plays it.
    playtest_row: Option<usize>,
    /// The playtest opens the test room (`RoomConfig::TEST_ROOM_ID`) rather
    /// than the room being edited.
    playtest_in_test_room: bool,
    /// The editor opened this frame: the key that opened it (D in a menu)
    /// must not also act as an editor shortcut.
    just_opened: bool,
    /// What the panel's `!` line says: the edited data failing validation,
    /// refreshed after each edit, or the last save refusing to write.
    problem: Option<String>,
    view_dirty: bool,
    /// Escape was pressed once and the status bar asks to confirm; a second
    /// press leaves.
    leave_armed: bool,
    /// The toolbar's Help keeps the shortcuts up without H held.
    help_pinned: bool,
}

impl Default for RoomEditor {
    fn default() -> Self {
        Self {
            room_id: 1,
            chapter_id: 1,
            page: Page::default(),
            selected: Vec::new(),
            hovered: None,
            drag: None,
            field: 0,
            text_entry: None,
            keys_consumed: false,
            cursor_h: None,
            undo: Vec::new(),
            redo: Vec::new(),
            saved: BTreeMap::new(),
            saved_chapters: BTreeMap::new(),
            saved_hitboxes: None,
            attack: 0,
            enemy: None,
            fill: None,
            prop: None,
            device: DeviceTag::Laser,
            hue: 0.0,
            clipboard: None,
            pointer_over_panel: false,
            overlays: Overlays::default(),
            playtest_row: None,
            playtest_in_test_room: false,
            just_opened: false,
            problem: None,
            view_dirty: true,
            leave_armed: false,
            help_pinned: false,
        }
    }
}

impl RoomEditor {
    /// Applies `change` to the edited room as one undoable step.
    fn edit(&mut self, data: &mut GameData, change: impl FnOnce(&mut RoomConfig)) {
        let Some(room) = data.rooms.get_mut(&self.room_id) else {
            return;
        };
        let before = room.clone();
        change(room);
        if *room != before {
            self.record(before);
        }
    }

    /// Records `before`, the edited room's state before a change, for undo.
    fn record(&mut self, before: RoomConfig) {
        self.saved
            .entry(self.room_id)
            .or_insert_with(|| before.clone());
        self.undo
            .push(Snapshot::Room(self.room_id, Box::new(before)));
        self.redo.clear();
        self.view_dirty = true;
        self.leave_armed = false;
    }

    /// Applies `change` to the look the edited room is drawn with, as one
    /// undoable step: the Hub's own, else that of the chapter it is viewed in.
    fn edit_look(&mut self, data: &mut GameData, change: impl FnOnce(&mut Look)) {
        if data
            .rooms
            .get(&self.room_id)
            .is_some_and(|room| room.look.is_some())
        {
            self.edit(data, |room| {
                if let Some(look) = room.look.as_mut() {
                    change(look);
                }
            });
            return;
        }
        self.edit_chapter(data, |chapter| change(&mut chapter.look));
    }

    /// Applies `change` to the chapter the room is shown in, as one undoable
    /// step.
    fn edit_chapter(&mut self, data: &mut GameData, change: impl FnOnce(&mut ChapterConfig)) {
        let chapter_id = data.chapter(self.chapter_id).chapter_id;
        let Some(chapter) = data.chapters.get_mut(&chapter_id) else {
            return;
        };
        let before = chapter.clone();
        let written = before.to_string();
        change(chapter);
        if chapter.to_string() != written {
            self.saved_chapters.entry(chapter_id).or_insert(written);
            self.undo
                .push(Snapshot::Chapter(chapter_id, Box::new(before)));
            self.redo.clear();
            self.view_dirty = true;
            self.leave_armed = false;
        }
    }

    /// Applies `change` to the hitboxes in `data` as one undoable step.
    fn edit_hitboxes(&mut self, data: &mut GameData, change: impl FnOnce(&mut GameData)) {
        let before = Hitboxes::of(data);
        change(data);
        if Hitboxes::of(data) != before {
            self.saved_hitboxes.get_or_insert_with(|| before.clone());
            self.undo.push(Snapshot::Hitboxes(before));
            self.redo.clear();
            self.view_dirty = true;
            self.leave_armed = false;
        }
    }

    /// The type of the enemy the inspector describes, if it is one.
    fn selected_enemy_type(&self, data: &GameData) -> Option<EnemyTypeId> {
        let Some(EditorItem::Enemy(index)) = self.primary() else {
            return None;
        };
        let chapter = data.chapter(self.chapter_id);
        data.rooms
            .get(&self.room_id)
            .and_then(|room| room.enemy_spawns.get(index))
            .map(|spawn| spawn.enemy.type_in(chapter).clone())
            .filter(|type_id| data.enemies.types.contains_key(type_id))
    }

    fn unsaved_chapters(&self, data: &GameData) -> Vec<u8> {
        self.saved_chapters
            .iter()
            .filter(|(chapter_id, saved)| {
                data.chapters
                    .get(chapter_id)
                    .is_some_and(|chapter| chapter.to_string() != **saved)
            })
            .map(|(chapter_id, _)| *chapter_id)
            .collect()
    }

    fn unsaved_hitboxes(&self, data: &GameData) -> bool {
        self.saved_hitboxes
            .as_ref()
            .is_some_and(|saved| *saved != Hitboxes::of(data))
    }

    fn unsaved_rooms(&self, data: &GameData) -> Vec<u16> {
        self.saved
            .iter()
            .filter(|(room_id, saved)| data.rooms.get(room_id) != Some(saved))
            .map(|(room_id, _)| *room_id)
            .collect()
    }

    /// Opens another room, keeping the edits made so far in memory. A boss
    /// room is shown in its own chapter.
    fn open_room(&mut self, room_id: u16) {
        self.room_id = room_id;
        if let Some(chapter_id) = RoomConfig::boss_room_of(room_id) {
            self.chapter_id = chapter_id;
        }
        self.selected.clear();
        self.hovered = None;
        self.drag = None;
        self.field = 0;
        self.text_entry = None;
        self.playtest_row = None;
        self.view_dirty = true;
        self.leave_armed = false;
    }

    fn fields(&self) -> &'static [Field] {
        Field::for_selection(&self.selected, self.page)
    }

    /// Shows the room in another chapter, the next (1) or the previous (-1)
    /// of those made. A boss room stays in its own.
    fn view_chapter(&mut self, data: &GameData, step: isize) {
        if RoomConfig::boss_room_of(self.room_id).is_some() {
            return;
        }
        let chapters = data.chapters.keys().copied().collect::<Vec<_>>();
        let index = chapters
            .iter()
            .position(|id| *id == self.chapter_id)
            .unwrap_or(0) as isize;
        let next = (index + step).rem_euclid(chapters.len().max(1) as isize);
        if let Some(chapter_id) = chapters.get(next.cast_unsigned()) {
            self.chapter_id = *chapter_id;
            self.view_dirty = true;
        }
    }

    /// The item the inspector describes: the last one selected.
    fn primary(&self) -> Option<EditorItem> {
        self.selected.last().copied()
    }

    /// Selects only `item`, or nothing.
    fn select(&mut self, item: Option<EditorItem>) {
        if self.selected.last().copied() != item || self.selected.len() > 1 {
            self.field = 0;
        }
        self.selected = item.into_iter().collect();
        self.attack = 0;
        self.leave_armed = false;
    }
}

/// One undo or redo step: a room, a chapter, or the hitboxes, as they were.
enum Snapshot {
    Room(u16, Box<RoomConfig>),
    Chapter(u8, Box<ChapterConfig>),
    Hitboxes(Hitboxes),
}

impl Snapshot {
    /// Puts this state back into `data`, returning the state it replaced.
    fn restore(self, data: &mut GameData) -> Option<Self> {
        match self {
            Self::Room(room_id, room) => data
                .rooms
                .insert(room_id, *room)
                .map(|current| Self::Room(room_id, Box::new(current))),
            Self::Chapter(chapter_id, chapter) => data
                .chapters
                .insert(chapter_id, *chapter)
                .map(|current| Self::Chapter(chapter_id, Box::new(current))),
            Self::Hitboxes(hitboxes) => {
                let current = Hitboxes::of(data);
                hitboxes.apply(data);
                Some(Self::Hitboxes(current))
            }
        }
    }
}

/// `value` rounded to the editor grid (finer while Shift is held).
fn snap(value: f32, fine: bool) -> f32 {
    let steps_per_h = if fine {
        1.0 / FINE_SNAP_H
    } else {
        1.0 / SNAP_H
    };
    // Adding 0.0 turns -0.0 into 0.0, which the room files would show as `-0`.
    (value * steps_per_h).round() / steps_per_h + 0.0
}

/// Every editor panel, despawned when the editor closes.
#[derive(Component)]
struct EditorUi;

fn enter_editor(
    mut commands: Commands,
    mut editor: ResMut<RoomEditor>,
    session: Res<RunSession>,
    data: Res<GameData>,
    asset_server: Res<AssetServer>,
    mut camera: Query<&mut Transform, With<RoomCamera>>,
) {
    editor.open_room(session.room_id);
    editor.chapter_id = session.chapter_id;
    editor.just_opened = true;
    if let (Ok(mut transform), Some(room)) = (camera.single_mut(), data.rooms.get(&session.room_id))
    {
        transform.translation.x = room.spawn().x_h * H_WORLD_UNITS;
        transform.translation.y =
            (room.spawn().y_h + data.gameplay.viewport.height_h / 2.0 - 1.0) * H_WORLD_UNITS;
    }
    ui::spawn_editor_ui(&mut commands, &data, &asset_server);
}

fn exit_editor(
    mut commands: Commands,
    panels: Query<Entity, With<EditorUi>>,
    mut projection: Query<&mut Projection, With<RoomCamera>>,
) {
    for entity in &panels {
        commands.entity(entity).despawn();
    }
    if let Ok(mut projection) = projection.single_mut()
        && let Projection::Orthographic(orthographic) = &mut *projection
    {
        orthographic.scale = 1.0;
    }
}

/// The room being edited is lit as it is played (`lighting`).
fn light_the_edited_room(editor: Res<RoomEditor>, mut shown: ResMut<lighting::ShownRoom>) {
    let edited = Some(PlannedRoom {
        room_id: editor.room_id,
        chapter_id: editor.chapter_id,
    });
    if shown.0 != edited {
        shown.0 = edited;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn clicks_pick_spawns_first_then_the_smallest_block_under_the_cursor() {
        // A fixed layout, independent of the authored rooms.
        let room: RoomConfig = yaml_serde::from_str(
            "
room_id: 3
size: { width_h: 48, height_h: 27 }
player_spawn: { x_h: 2.5, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 48, height: 1 } }
  - { color: \"#4C5A74\", rect_h: { x: 13, y: 6, width: 14, height: 1 } }
  - { material: city_pavement, rect_h: { x: 28, y: 1, width: 2, height: 1.5 } }
props:
  - { prop: crate, position_h: { x: 6, y: 1 } }
enemy_spawns: []
bonus: { x_h: 43, y_h: 1 }
",
        )
        .expect("the test layout should parse");
        let room = &room;
        // A crate 32 px square at 32 px per H: 1 H, standing on x 5.5..6.5.
        let props = &PropCatalog {
            px_per_h: 32.0,
            props: [(
                "crate".parse().expect("a valid prop ID"),
                crate::data::PropSprite {
                    sprite: String::from("crate.png"),
                    size_px: [32, 32],
                    animation: None,
                    solid_px: Vec::new(),
                    silhouette: false,
                },
            )]
            .into(),
        };
        let catalogs = Catalogs {
            props,
            devices: &DeviceArt {
                px_per_h: 32.0,
                kinds: BTreeMap::new(),
            },
        };

        let feet = Vec2::new(room.spawn().x_h, room.spawn().y_h + 0.5);
        assert_eq!(
            EditorItem::at(room, catalogs, feet),
            Some(EditorItem::PlayerSpawn)
        );
        // The crate stands in front of the floor, and is picked over it.
        assert_eq!(
            EditorItem::at(room, catalogs, Vec2::new(6.4, 1.9)),
            Some(EditorItem::Prop(0))
        );
        assert_eq!(
            EditorItem::at(room, catalogs, Vec2::new(6.6, 1.9)),
            None,
            "past the crate's right edge there is only air"
        );
        // The step (x 28..30) sits on the floor (x 0..48): both cover
        // this point, and the step is the smaller block.
        let step = room
            .platforms
            .iter()
            .position(|block| (block.rect_h.x - 28.0).abs() < f32::EPSILON)
            .map(EditorItem::Platform);
        assert_eq!(EditorItem::at(room, catalogs, Vec2::new(29.0, 1.0)), step);
        assert_eq!(EditorItem::at(room, catalogs, Vec2::new(-5.0, -5.0)), None);

        // Turned a quarter, the walkway (14 x 1 around 20, 6.5) stands on
        // end: a click finds it where it is drawn, not where it lay.
        let mut room = room.clone();
        room.platforms
            .get_mut(1)
            .expect("the room has a walkway")
            .placement
            .rotation_deg = 90.0;
        let walkway = Some(EditorItem::Platform(1));
        assert_eq!(
            EditorItem::at(&room, catalogs, Vec2::new(20.0, 12.0)),
            walkway
        );
        assert_eq!(EditorItem::at(&room, catalogs, Vec2::new(14.0, 6.5)), None);
    }

    #[test]
    fn positions_snap_to_the_grid_or_the_fine_grid() {
        assert_eq!(snap(2.37, false), 2.25);
        assert_eq!(snap(2.37, true), 2.35);
        assert!(snap(-0.1, false).is_sign_positive());
    }

    #[test]
    fn an_enemy_steps_through_the_slots_and_the_boss_and_shows_who_fills_it() {
        use crate::data::EnemySlot;
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let data = GameData::load(&asset_root).expect("Chapter 1 YAML should be valid");
        let mut room = data.rooms.get(&1).expect("room 1 is authored").clone();
        room.enemy_spawns
            .first_mut()
            .expect("room 1 has an enemy")
            .enemy = SpawnedEnemy::Slot(EnemySlot::Regular(0));
        let selection = [EditorItem::Enemy(0)];
        let chapter = data.chapter(1);

        Field::EnemyType.adjust(&mut room, &selection, &data, 1.0);
        assert_eq!(
            Field::EnemyType.value(&room, &selection, &data, chapter, 0),
            format!(
                "slot 2: {}  (ranged)",
                chapter.enemy_on(EnemySlot::Regular(1))
            )
        );
        // Left from slot 1 walks round to the boss.
        Field::EnemyType.adjust(&mut room, &selection, &data, -1.0);
        Field::EnemyType.adjust(&mut room, &selection, &data, -1.0);
        assert_eq!(
            room.enemy_spawns.first().map(|spawn| &spawn.enemy),
            Some(&SpawnedEnemy::Slot(EnemySlot::Boss))
        );
    }

    #[test]
    fn a_second_background_is_laid_over_the_first_and_taken_off_again() {
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let data = GameData::load(&asset_root).expect("Chapter 1 YAML should be valid");
        let mut look = data.chapter(1).look.clone();
        look.background_profiles.truncate(1);
        look.forget_unused_layers();
        let original = look.clone();

        Field::BackgroundOver.adjust_look(&mut look, &data, 1.0);
        assert_eq!(look.background_profiles.len(), 2);
        assert_eq!(
            look.background_profiles.first(),
            original.background_profiles.first()
        );

        Field::BackgroundOver.adjust_look(&mut look, &data, -1.0);
        assert_eq!(look, original);
    }

    #[test]
    fn a_typed_hex_code_paints_a_platform_and_either_background() {
        use crate::data::Backdrop;
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let mut data = GameData::load(&asset_root).expect("Chapter 1 YAML should be valid");
        let mut room = data.rooms.get(&1).expect("room 1 is authored").clone();
        let mut look = data.chapter(1).look.clone();
        look.background_profiles.truncate(1);
        let profile = look
            .background_profiles
            .first()
            .expect("chapter 1 has a background")
            .clone();
        let selection = [EditorItem::Platform(0)];

        Field::Fill.set_text(&mut room, &selection, &data, "#4c5a74");
        assert_eq!(
            room.platforms.first().map(|block| block.fill.to_string()),
            Some(String::from("#4C5A74"))
        );
        Field::Fill.set_text(&mut room, &selection, &data, "not a color");
        assert_eq!(
            room.platforms.first().map(|block| block.fill.to_string()),
            Some(String::from("#4C5A74")),
            "nonsense is ignored"
        );

        Field::Background.set_look_text(&mut look, &data, "203040");
        Field::BackgroundOver.set_look_text(&mut look, &data, "#ABC");
        let shown = |data: &mut GameData, look: &Look, field: Field| {
            data.chapters
                .get_mut(&1)
                .expect("chapter 1 is made")
                .look
                .clone_from(look);
            field.value(&room, &[], data, data.chapter(1), 0)
        };
        assert_eq!(shown(&mut data, &look, Field::Background), "#203040");
        assert_eq!(shown(&mut data, &look, Field::BackgroundOver), "#AABBCC");

        // Left/Right steps a color back onto the profiles, and C takes
        // Background 2 off.
        Field::Background.adjust_look(&mut look, &data, 1.0);
        assert!(matches!(
            look.background_profiles.first(),
            Some(Backdrop::Profile(_))
        ));
        Field::Background.set_look_text(&mut look, &data, &profile.to_string());
        assert_eq!(look.background_profiles.first(), Some(&profile));
        Field::BackgroundOver.clear_look(&mut look);
        assert_eq!(look.background_profiles, [profile]);

        Field::Background.set_look_text(&mut look, &data, "#203040");
        look.forget_unused_layers();
        shown(&mut data, &look, Field::Background);
        data.validate().expect("a color background is valid");
    }

    #[test]
    fn a_hidden_background_layer_is_shown_again_saved_and_forgotten_with_its_profile() {
        use crate::data::{Backdrop, ProfileLayer};
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let mut data = GameData::load(&asset_root).expect("Chapter 1 YAML should be valid");
        let set_look = |data: &mut GameData, look: &Look| {
            data.chapters
                .get_mut(&1)
                .expect("chapter 1 is made")
                .look
                .clone_from(look);
        };
        let mut look = data.chapter(1).look.clone();
        look.background_profiles = vec![Backdrop::Profile(String::from("city_pink_dusk"))];
        look.forget_unused_layers();
        assert!(
            look.shows_layer("city_pink_dusk", ProfileLayer::Sky),
            "all drawn at first"
        );

        let layer = "city_pink_dusk/3".parse().expect("a layer by number");
        look.toggle_layer("city_pink_dusk/sky".parse().expect("the sky"));
        look.toggle_layer(layer);
        assert!(!look.shows_layer("city_pink_dusk", ProfileLayer::Sky));
        assert!(!look.shows_layer("city_pink_dusk", ProfileLayer::Scenery(2)));
        assert!(look.shows_layer("city_pink_dusk", ProfileLayer::Scenery(1)));
        set_look(&mut data, &look);
        let chapter = data.chapter(1);
        let read_back: ChapterConfig =
            yaml_serde::from_str(&chapter.to_string()).expect("the written chapter is valid YAML");
        assert_eq!(read_back.look, look, "hidden layers survive a save");
        data.validate()
            .expect("hiding a layer of a drawn profile is valid");

        look.toggle_layer("city_pink_dusk/3".parse().expect("a layer by number"));
        assert!(
            look.shows_layer("city_pink_dusk", ProfileLayer::Scenery(2)),
            "shown again"
        );
        look.toggle_layer("city_pink_dusk/9".parse().expect("a layer by number"));
        set_look(&mut data, &look);
        assert!(data.validate().is_err(), "the profile has no ninth layer");

        // Another profile in its place leaves nothing hidden of the old one.
        look.drift_layer(
            "city_pink_dusk/2".parse().expect("a layer by number"),
            -0.05,
        );
        Field::Background.set_look_text(&mut look, &data, "city_blue_day");
        assert!(look.hidden_background_layers.is_empty());
        assert!(look.layer_drift.is_empty(), "nor drifting");
    }

    #[test]
    fn a_copied_selection_pastes_offset_paints_together_and_deletes_together() {
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let data = GameData::load(&asset_root).expect("Chapter 1 YAML should be valid");
        let mut room = data.rooms.get(&3).expect("room 3 is authored").clone();
        let selection = [
            EditorItem::Platform(1),
            EditorItem::Platform(0),
            EditorItem::Enemy(0),
            EditorItem::PlayerSpawn,
        ];
        let copied = Clipboard::copy(&room, Catalogs::from(&data), &selection)
            .expect("blocks and enemies copy");

        let offset = Vec2::new(5.0, 2.0);
        let pasted = copied.paste(&mut room, copied.origin + offset);
        assert_eq!(pasted.len(), 3, "the player spawn is not copied");
        for (original, copy) in selection.iter().zip(&pasted) {
            let moved = copy.origin(&room).zip(original.origin(&room));
            assert_eq!(moved.map(|(copy, original)| copy - original), Some(offset));
        }

        let before = pasted.get(1).and_then(|item| item.fill(&room)).cloned();
        Field::Fill.adjust(&mut room, &pasted, &data, 1.0);
        let painted = pasted.first().and_then(|item| item.fill(&room)).cloned();
        assert_ne!(painted, before, "Fill cycles to another material");
        assert_eq!(
            pasted.get(1).and_then(|item| item.fill(&room)).cloned(),
            painted,
            "one step paints the whole selection"
        );

        EditorItem::remove_all(&mut room, &pasted);
        assert_eq!(
            Some(&room),
            data.rooms.get(&3),
            "only the pasted items were painted"
        );
    }

    /// Each door is picked up by its doorway and moved up and down its own
    /// wall; the hero starts just inside the entrance wherever it stands, and
    /// still does once it is deleted.
    #[test]
    fn the_doors_move_along_their_walls_and_the_spawn_follows_the_entrance() {
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let data = GameData::load(&asset_root).expect("the game data should be valid");
        let catalogs = Catalogs::from(&data);
        let mut room = data.rooms.get(&1).expect("room 1").clone();
        let spawn = room.spawn();
        assert!(
            EditorItem::all(&room).all(|item| item != EditorItem::PlayerSpawn),
            "there is no spawn to place apart from the door"
        );

        for (door, x) in [
            (EditorItem::Entrance, 0.0),
            (EditorItem::Exit, room.size.width_h - 1.0),
        ] {
            assert!(EditorItem::all(&room).any(|item| item == door));
            let origin = door.origin(&room).expect("a doorway");
            let middle = origin + Vec2::new(0.5, 1.0);
            assert_eq!(EditorItem::at(&room, catalogs, middle), Some(door));
            // Dragged up, and sideways: only the first moves it.
            door.set_origin(&mut room, origin + Vec2::new(3.0, 2.0));
            assert_eq!(door.origin(&room), Some(Vec2::new(x, origin.y + 2.0)));
        }
        let moved = room.spawn();
        assert_eq!((moved.x_h, moved.y_h), (spawn.x_h, spawn.y_h + 2.0));
        let read_back: RoomConfig =
            yaml_serde::from_str(&room.to_string()).expect("the written room is valid YAML");
        assert_eq!(read_back, room, "both are kept through the file");

        EditorItem::remove_all(&mut room, &[EditorItem::Entrance, EditorItem::Exit]);
        assert_eq!((room.entrance, room.exit), (None, None));
        assert_eq!(room.player_spawn, Some(moved), "a spawn of its own again");
    }
}
