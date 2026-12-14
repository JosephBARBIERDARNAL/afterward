//! The inspector: the editable fields of the selection (or of the room when
//! nothing is selected), changed with Left/Right, typed into, or cleared.
//! With several items selected, Fill repaints all of them and X/Y move them
//! together. Fill and the two backgrounds take a typed hex code (`#4C5A74`,
//! `4c5a74`, `#ABC`) as well as a material or profile name. The backgrounds
//! and the colorway are the look the room is drawn with: its chapter's (or
//! the Hub's own), so changing them changes every room of the chapter.

use super::*;
use crate::data::{
    Backdrop, ColorwayId, DecorationLayer, DeviceKind, DeviceTag, EnemySlot, EntranceStyle, Facing,
    HexColor, LightScale, MaterialId, MoodConfig, MoodValue, ParamValue, Placement, RoomExit,
};
use std::sync::LazyLock;

/// How far one Left/Right press grows or shrinks the room, in H.
const ROOM_SIZE_STEP_H: f32 = 0.5;
/// How far one Left/Right press turns a platform, in degrees.
const ROTATION_STEP_DEG: f32 = 5.0;
/// How much one Left/Right press fades an item in or out.
const OPACITY_STEP: f32 = 0.05;
/// Light brightness and reach step by tenths, up to this many times the kind's.
const LIGHT_STEPS_PER_UNIT: f32 = 10.0;
const MAX_LIGHT_SCALE: f32 = 4.0;
const MAX_WAVE: u8 = 9;

/// What the inspector shows while nothing is selected (M walks through
/// them): the room, the chapter it is shown in, or that chapter's mood.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Page {
    #[default]
    Room,
    Chapter,
    Mood,
}

impl Page {
    pub(super) fn next(self) -> Self {
        match self {
            Self::Room => Self::Chapter,
            Self::Chapter => Self::Mood,
            Self::Mood => Self::Room,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Field {
    Room,
    /// The chapter the room is shown in, which fills its slots and gives it
    /// its look and mood: the one the chapter rows edit, and the one a
    /// playtest plays it in.
    Chapter,
    /// Whether runs may draw the room.
    Playable,
    RoomWidth,
    RoomHeight,
    /// Whether the room is walked into through a door, which the hero then
    /// starts at.
    RoomEntrance,
    /// Whether the room is left through a door: with none, as smoke.
    Exit,
    Background,
    BackgroundOver,
    Fill,
    Layer,
    /// Which sprite of `props/props.yaml` a prop is.
    PropType,
    /// Whether bodies stand on a prop and bump into it.
    Solid,
    /// One of the values a kind of device lists (`DeviceKind::params`), by
    /// its place in that list.
    DeviceParam(DeviceTag, u8),
    EnemyType,
    EnemyFacing,
    X,
    Y,
    Width,
    Height,
    Rotation,
    /// Flipped left to right, and how opaque: of anything a room places.
    Mirrored,
    Opacity,
    /// How many times as bright, and as far, as its kind a lamp shines.
    LightBrightness,
    LightReach,
    /// The colorway of `surfaces/colorways.yaml` the room's look redraws
    /// its art in.
    Colorway,
    /// How the chapter's enemies come into a room.
    Entrance,
    /// The type a slot of the chapter holds (counted from 0), and the
    /// stronger one it now and then holds instead.
    Slot(u8),
    StrongerSlot(u8),
    /// The chapter's boss.
    Boss,
    /// One of the values of the chapter's mood (`MoodConfig::values`).
    Mood(u8),
    Wave,
    // Shared by every enemy of a type or by the player, in every room
    // (hitboxes.rs): the size the player is drawn at, then the hitboxes.
    BodyHeight,
    HurtboxWidth,
    HurtboxHeight,
    Attack,
    HitboxX,
    HitboxY,
    HitboxWidth,
    HitboxHeight,
}

/// The rows of each kind of device: its spot, then every value
/// its kind lists.
static DEVICE_FIELDS: LazyLock<BTreeMap<DeviceTag, Vec<Field>>> = LazyLock::new(|| {
    DeviceTag::ALL
        .into_iter()
        .map(|tag| {
            let count = DeviceKind::from(tag).params().len();
            let params = (0..count).filter_map(|index| u8::try_from(index).ok());
            let fields = [
                Field::X,
                Field::Y,
                Field::Rotation,
                Field::Mirrored,
                Field::Opacity,
            ]
            .into_iter()
            .chain(params.map(|index| Field::DeviceParam(tag, index)))
            .collect();
            (tag, fields)
        })
        .collect()
});

/// The rows of the chapter page: the chapter, its look, how its enemies come
/// in, its slots and their stronger types, then its boss.
static CHAPTER_FIELDS: LazyLock<Vec<Field>> = LazyLock::new(|| {
    let slots = 0..ChapterConfig::ENEMY_SLOTS as u8;
    [
        Field::Chapter,
        Field::Background,
        Field::BackgroundOver,
        Field::Colorway,
        Field::Entrance,
    ]
    .into_iter()
    .chain(slots.clone().map(Field::Slot))
    .chain(slots.map(Field::StrongerSlot))
    .chain([Field::Boss])
    .collect()
});

/// The rows of the mood page: the chapter, then the values of its mood.
static MOOD_FIELDS: LazyLock<Vec<Field>> = LazyLock::new(|| {
    std::iter::once(Field::Chapter)
        .chain((0..MoodConfig::EDITED.len() as u8).map(Field::Mood))
        .collect()
});

impl Field {
    pub(super) fn for_selection(selection: &[EditorItem], page: Page) -> &'static [Self] {
        let item = match selection {
            [] => None,
            [item] => Some(*item),
            _ if selection.iter().any(|item| {
                matches!(item, EditorItem::Platform(_) | EditorItem::Decoration(_))
            }) =>
            {
                return &[Self::Fill, Self::X, Self::Y];
            }
            _ if selection
                .iter()
                .any(|item| matches!(item, EditorItem::Prop(_) | EditorItem::Device(..))) =>
            {
                return &[Self::X, Self::Y];
            }
            _ => return &[Self::X, Self::Y],
        };
        match (item, page) {
            (None, Page::Room) => &[
                Self::Room,
                Self::Chapter,
                Self::Playable,
                Self::RoomWidth,
                Self::RoomHeight,
                Self::RoomEntrance,
                Self::Exit,
            ],
            (None, Page::Chapter) => CHAPTER_FIELDS.as_slice(),
            (None, Page::Mood) => MOOD_FIELDS.as_slice(),
            (Some(item), _) => Self::for_item(item),
        }
    }

    fn for_item(item: EditorItem) -> &'static [Self] {
        match Some(item) {
            Some(EditorItem::Platform(_)) => &[
                Self::Fill,
                Self::X,
                Self::Y,
                Self::Width,
                Self::Height,
                Self::Rotation,
                Self::Mirrored,
                Self::Opacity,
            ],
            Some(EditorItem::Decoration(_)) => &[
                Self::Fill,
                Self::Layer,
                Self::X,
                Self::Y,
                Self::Width,
                Self::Height,
                Self::Rotation,
                Self::Mirrored,
                Self::Opacity,
            ],
            Some(EditorItem::Enemy(_)) => &[
                Self::EnemyType,
                Self::EnemyFacing,
                Self::X,
                Self::Y,
                Self::Wave,
                Self::HurtboxWidth,
                Self::HurtboxHeight,
                Self::Attack,
                Self::HitboxX,
                Self::HitboxY,
                Self::HitboxWidth,
                Self::HitboxHeight,
            ],
            Some(EditorItem::PlayerSpawn) => &[
                Self::X,
                Self::Y,
                Self::BodyHeight,
                Self::HurtboxWidth,
                Self::HurtboxHeight,
            ],
            Some(EditorItem::Prop(_)) => &[
                Self::PropType,
                Self::Layer,
                Self::Solid,
                Self::X,
                Self::Y,
                Self::Rotation,
                Self::Mirrored,
                Self::Opacity,
                Self::LightBrightness,
                Self::LightReach,
            ],
            Some(EditorItem::Device(_, tag)) => DEVICE_FIELDS
                .get(&tag)
                .map_or(&[Self::X, Self::Y], Vec::as_slice),
            Some(EditorItem::Exit) => &[Self::Y],
            // The hero starts at it, so it has their rows too.
            Some(EditorItem::Entrance) => &[
                Self::Y,
                Self::BodyHeight,
                Self::HurtboxWidth,
                Self::HurtboxHeight,
            ],
            Some(EditorItem::Bonus | EditorItem::Echo(_)) | None => &[Self::X, Self::Y],
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Room => "Room",
            Self::Chapter => "Chapter",
            Self::Entrance => "Entrance",
            Self::Slot(slot) => ["Slot 1", "Slot 2", "Slot 3", "Slot 4"]
                .get(usize::from(slot))
                .copied()
                .unwrap_or("Slot"),
            Self::StrongerSlot(slot) => [
                "Slot 1 stronger",
                "Slot 2 stronger",
                "Slot 3 stronger",
                "Slot 4 stronger",
            ]
            .get(usize::from(slot))
            .copied()
            .unwrap_or("Slot stronger"),
            Self::Boss => "Boss",
            Self::Mood(index) => MoodConfig::EDITED
                .get(usize::from(index))
                .map_or("", |(name, _)| name),
            Self::Playable => "Playable",
            Self::RoomWidth => "Room width",
            Self::RoomHeight => "Room height",
            Self::RoomEntrance => "Entrance",
            Self::Exit => "Exit",
            Self::Background => "Background 1",
            Self::BackgroundOver => "Background 2",
            Self::Fill => "Fill",
            Self::Layer => "Layer",
            Self::PropType => "Prop",
            Self::Solid => "Solid",
            Self::EnemyType => "Type",
            Self::EnemyFacing => "Facing",
            Self::X => "X",
            Self::Y => "Y",
            Self::Width => "Width",
            Self::Height => "Height",
            Self::Rotation => "Rotation",
            Self::Mirrored => "Mirrored",
            Self::Opacity => "Opacity",
            Self::LightBrightness => "Light brightness",
            Self::LightReach => "Light reach",
            Self::Colorway => "Colorway",
            Self::Wave => "Wave",
            Self::BodyHeight => "Body height",
            Self::HurtboxWidth => "Hurtbox width",
            Self::HurtboxHeight => "Hurtbox height",
            Self::Attack => "Attack",
            Self::HitboxX => "Hitbox x",
            Self::HitboxY => "Hitbox y",
            Self::HitboxWidth => "Hitbox width",
            Self::HitboxHeight => "Hitbox height",
            Self::DeviceParam(tag, index) => {
                let mut kind = DeviceKind::from(tag);
                kind.params()
                    .get(usize::from(index))
                    .map_or("", |param| param.name)
            }
        }
    }

    pub(super) fn is_text(self) -> bool {
        matches!(self, Self::Fill | Self::Background | Self::BackgroundOver)
            || self.is_device_words()
            || self.is_mood_color()
    }

    /// Whether this is a color of the mood: typed as a hex code, never stepped.
    fn is_mood_color(self) -> bool {
        matches!(self, Self::Mood(index)
            if MoodConfig::EDITED.get(usize::from(index)).is_some_and(|(_, color)| *color))
    }

    /// Whether the field is part of the chapter itself, beyond its look:
    /// edited through `ChapterConfig` and saved to the chapter file.
    pub(super) fn edits_chapter(self) -> bool {
        matches!(
            self,
            Self::Entrance | Self::Slot(_) | Self::StrongerSlot(_) | Self::Boss | Self::Mood(_)
        )
    }

    /// The field's value in `chapter`, for a field it edits.
    pub(super) fn chapter_value(self, chapter: &ChapterConfig) -> String {
        let mut chapter = chapter.clone();
        match self {
            Self::Entrance => chapter.enemy_entrance.to_string(),
            Self::Slot(slot) => chapter
                .enemy_slots
                .get(usize::from(slot))
                .map_or_else(String::new, |slot| slot.base.to_string()),
            Self::StrongerSlot(slot) => chapter
                .enemy_slots
                .get(usize::from(slot))
                .map_or_else(String::new, |slot| slot.stronger.to_string()),
            Self::Boss => chapter.boss.to_string(),
            Self::Mood(index) => chapter
                .mood
                .values()
                .into_iter()
                .nth(usize::from(index))
                .map_or_else(String::new, |value| value.to_string()),
            _ => String::new(),
        }
    }

    /// Steps a field of `chapter` by `steps`: the entrances in turn, a slot
    /// through every type but the bosses, the boss through the bosses, a
    /// mood value by its step.
    pub(super) fn adjust_chapter(self, chapter: &mut ChapterConfig, data: &GameData, steps: f32) {
        let cycle = |options: Vec<&EnemyTypeId>, current: &EnemyTypeId| {
            let index = options
                .iter()
                .position(|option| *option == current)
                .unwrap_or(0) as isize;
            let next = (index + steps.signum() as isize).rem_euclid(options.len().max(1) as isize);
            options.get(next.cast_unsigned()).copied().cloned()
        };
        let types = |boss: bool| {
            data.enemies
                .by_category()
                .into_iter()
                .filter(|type_id| {
                    data.enemies
                        .types
                        .get(*type_id)
                        .is_some_and(|enemy| (enemy.category() == "boss") == boss)
                })
                .collect::<Vec<_>>()
        };
        match self {
            Self::Entrance => {
                let styles = [
                    EntranceStyle::Rise,
                    EntranceStyle::Glitch,
                    EntranceStyle::Summoning,
                    EntranceStyle::Kindle,
                    EntranceStyle::Heave,
                    EntranceStyle::Mirage,
                    EntranceStyle::Paper,
                ];
                let index = styles
                    .iter()
                    .position(|style| *style == chapter.enemy_entrance)
                    .unwrap_or(0) as isize;
                let next = (index + steps.signum() as isize).rem_euclid(styles.len() as isize);
                if let Some(style) = styles.get(next.cast_unsigned()) {
                    chapter.enemy_entrance = *style;
                }
            }
            Self::Slot(slot) | Self::StrongerSlot(slot) => {
                let stronger = matches!(self, Self::StrongerSlot(_));
                if let Some(slot) = chapter.enemy_slots.get_mut(usize::from(slot)) {
                    let current = if stronger {
                        &mut slot.stronger
                    } else {
                        &mut slot.base
                    };
                    if let Some(next) = cycle(types(false), current) {
                        *current = next;
                    }
                }
            }
            Self::Boss => {
                if let Some(next) = cycle(types(true), &chapter.boss) {
                    chapter.boss = next;
                }
            }
            Self::Mood(index) => {
                if let Some(value) = chapter.mood.values().into_iter().nth(usize::from(index)) {
                    value.step(steps);
                }
            }
            _ => {}
        }
    }

    /// Sets a color of the chapter's mood from a typed hex code; anything
    /// else is left alone.
    pub(super) fn set_chapter_text(self, chapter: &mut ChapterConfig, text: &str) {
        if let Self::Mood(index) = self
            && let Ok(typed) = text.trim().parse::<HexColor>()
            && let Some(MoodValue::Color(color)) =
                chapter.mood.values().into_iter().nth(usize::from(index))
        {
            *color = typed;
        }
    }

    /// Whether this is a device's words (a terminal's text): typed, never
    /// stepped.
    fn is_device_words(self) -> bool {
        let Self::DeviceParam(tag, index) = self else {
            return false;
        };
        let mut kind = DeviceKind::from(tag);
        kind.params()
            .get(usize::from(index))
            .is_some_and(|param| matches!(param.value, ParamValue::Text(_)))
    }

    /// Whether Left/Right (and the row's < and >) change the field.
    pub(super) fn steps(self) -> bool {
        !self.is_device_words() && !self.is_mood_color()
    }

    /// Whether C (and the row's x) clears the field: see `Field::clear`.
    pub(super) fn clears(self) -> bool {
        matches!(
            self,
            Self::BackgroundOver
                | Self::Rotation
                | Self::Mirrored
                | Self::Opacity
                | Self::Colorway
                | Self::Solid
                | Self::Exit
        )
    }

    /// Whether the field is part of the look the room is drawn with, which
    /// its chapter holds (or the Hub itself).
    pub(super) fn edits_look(self) -> bool {
        matches!(
            self,
            Self::Background | Self::BackgroundOver | Self::Colorway
        )
    }

    /// Which of the room's backgrounds a background row stands for.
    fn backdrop_index(self) -> usize {
        usize::from(self == Self::BackgroundOver)
    }

    /// The field's text, for typing into it.
    pub(super) fn text(self, room: &RoomConfig, item: Option<EditorItem>) -> Option<String> {
        match (self, item) {
            (Self::Fill, Some(item)) => item.fill(room).map(ToString::to_string),
            (Self::DeviceParam(_, param), Some(EditorItem::Device(index, _))) => {
                let mut kind = room.devices.get(index)?.kind.clone();
                kind.params()
                    .into_iter()
                    .nth(usize::from(param))
                    .and_then(|param| match param.value {
                        ParamValue::Text(text) => Some(text.clone()),
                        _ => None,
                    })
            }
            _ => None,
        }
    }

    /// Sets a text field from what was typed. A fill or a background takes a material or profile name it
    /// knows, else a hex code, and is left alone by anything else; Background
    /// 2 is taken off by empty text.
    pub(super) fn set_text(
        self,
        room: &mut RoomConfig,
        selection: &[EditorItem],
        data: &GameData,
        text: &str,
    ) {
        let text = text.trim();
        match self {
            Self::Fill => {
                let fill = text
                    .parse::<MaterialId>()
                    .ok()
                    .filter(|material| data.surfaces.materials.contains_key(material))
                    .map(Fill::Material)
                    .or_else(|| text.parse().ok().map(Fill::Color));
                if let Some(fill) = fill {
                    for item in selection {
                        item.set_fill(room, &fill);
                    }
                }
            }
            Self::DeviceParam(_, param) => {
                if let Some(EditorItem::Device(index, _)) = selection.last()
                    && let Some(device) = room.devices.get_mut(*index)
                    && let Some(ParamValue::Text(words)) = device
                        .kind
                        .params()
                        .into_iter()
                        .nth(usize::from(param))
                        .map(|param| param.value)
                {
                    text.clone_into(words);
                }
            }
            _ => {}
        }
    }

    /// The text of a look's background row, for typing into it.
    pub(super) fn look_text(self, look: &Look) -> Option<String> {
        look.background_profiles
            .get(self.backdrop_index())
            .map(ToString::to_string)
            .filter(|_| self != Self::Colorway)
    }

    /// Sets a background of the look from what was typed: a profile name it
    /// knows, else a hex code; Background 2 is taken off by empty text.
    pub(super) fn set_look_text(self, look: &mut Look, data: &GameData, text: &str) {
        let text = text.trim();
        if !matches!(self, Self::Background | Self::BackgroundOver) {
            return;
        }
        if text.is_empty() {
            self.set_backdrop(look, None);
        } else if data.backgrounds.profiles.contains_key(text) {
            self.set_backdrop(look, Some(Backdrop::Profile(text.to_string())));
        } else if let Ok(color) = text.parse::<HexColor>() {
            self.set_backdrop(look, Some(Backdrop::Color(color)));
        }
    }

    /// Steps a field of the look by `steps`. Left/Right walk the profiles; a
    /// color (typed, or picked in the palette) steps onto the first of them.
    /// For Background 2 an empty name stands for nothing, so Left/Right walk
    /// through it like any other, as they walk the colorways through none.
    /// Profiles a hand-written file stacks beyond that are left alone.
    pub(super) fn adjust_look(self, look: &mut Look, data: &GameData, steps: f32) {
        let cycle = |options: Vec<String>, current: &str| {
            let count = options.len();
            let index = options
                .iter()
                .position(|option| option == current)
                .unwrap_or(0);
            let next = (index as isize + steps.signum() as isize).rem_euclid(count.max(1) as isize);
            options.get(next.cast_unsigned()).cloned()
        };
        match self {
            Self::Background | Self::BackgroundOver => {
                let none = (self == Self::BackgroundOver).then(String::new);
                let profiles = none
                    .into_iter()
                    .chain(data.backgrounds.profiles.keys().cloned())
                    .collect();
                let current = look
                    .background_profiles
                    .get(self.backdrop_index())
                    .map(ToString::to_string)
                    .unwrap_or_default();
                if let Some(profile) = cycle(profiles, &current) {
                    let backdrop = Some(profile)
                        .filter(|profile| !profile.is_empty())
                        .map(Backdrop::Profile);
                    self.set_backdrop(look, backdrop);
                }
            }
            Self::Colorway => {
                let colorways = std::iter::once(String::new())
                    .chain(data.colorways.colorways.keys().map(ToString::to_string))
                    .collect();
                let current = look
                    .colorway
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default();
                if let Some(colorway) = cycle(colorways, &current) {
                    look.colorway = colorway.parse::<ColorwayId>().ok();
                }
            }
            _ => {}
        }
    }

    /// Takes Background 2 or the colorway off the look.
    pub(super) fn clear_look(self, look: &mut Look) {
        match self {
            Self::BackgroundOver => self.set_backdrop(look, None),
            Self::Colorway => look.colorway = None,
            _ => {}
        }
    }

    /// Sets Background 1 or 2. `None` takes Background 2 off and leaves
    /// Background 1, which a look cannot do without, as it is.
    pub(super) fn set_backdrop(self, look: &mut Look, backdrop: Option<Backdrop>) {
        let index = self.backdrop_index();
        match backdrop {
            None if index == 1 && look.background_profiles.len() > 1 => {
                look.background_profiles.remove(1);
            }
            None => {}
            Some(backdrop) => match look.background_profiles.get_mut(index) {
                Some(slot) => *slot = backdrop,
                None => look.background_profiles.push(backdrop),
            },
        }
        look.forget_unused_layers();
    }

    /// The field's value as the inspector shows it, the room played in
    /// `chapter`.
    pub(super) fn value(
        self,
        room: &RoomConfig,
        selection: &[EditorItem],
        data: &GameData,
        chapter: &ChapterConfig,
        attack: usize,
    ) -> String {
        if selection.len() > 1 {
            return match self {
                Self::Fill => {
                    let mut fills = selection.iter().filter_map(|item| item.fill(room));
                    let first = fills.next();
                    match first {
                        Some(first) if fills.all(|fill| fill == first) => first.to_string(),
                        _ => String::from("mixed"),
                    }
                }
                _ => format!("Left/Right moves all {}", selection.len()),
            };
        }
        let item = selection.last().copied();
        let rect = item.and_then(|item| item.bounds(room, Catalogs::from(data)));
        let placed = match item {
            Some(EditorItem::Prop(index)) => room.props.get(index),
            _ => None,
        };
        let origin = item.and_then(|item| item.origin(room));
        let spawn = match item {
            Some(EditorItem::Enemy(index)) => room.enemy_spawns.get(index),
            _ => None,
        };
        let look = room.look.as_ref().unwrap_or(&chapter.look);
        let defaults = spawn.and_then(|spawn| data.enemies.types.get(spawn.enemy.type_in(chapter)));
        match self {
            Self::Room => format!("{:02}", room.room_id),
            Self::Chapter => chapter.chapter_id.to_string(),
            Self::Entrance | Self::Slot(_) | Self::StrongerSlot(_) | Self::Boss | Self::Mood(_) => {
                self.chapter_value(chapter)
            }
            Self::Playable => String::from(if room.playable { "yes" } else { "no" }),
            Self::RoomWidth => room.size.width_h.to_string(),
            Self::RoomHeight => room.size.height_h.to_string(),
            Self::RoomEntrance => String::from(if room.entrance.is_some() { "yes" } else { "no" }),
            Self::Exit => String::from(if room.exit.is_some() { "yes" } else { "no" }),
            Self::Background => look
                .background_profiles
                .first()
                .map_or_else(String::new, ToString::to_string),
            Self::BackgroundOver => match look.background_profiles.get(1..) {
                Some([]) | None => String::from("None"),
                Some(over) => over
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", "),
            },
            Self::Fill => item
                .and_then(|item| item.fill(room))
                .map_or_else(String::new, ToString::to_string),
            Self::Layer => match item {
                Some(EditorItem::Decoration(index)) => room
                    .decorations
                    .get(index)
                    .map_or_else(String::new, |decoration| decoration.layer.to_string()),
                _ => placed.map_or_else(String::new, |placed| placed.layer.to_string()),
            },
            Self::PropType => placed.map_or_else(String::new, |placed| placed.prop.to_string()),
            Self::Solid => placed.map_or_else(String::new, |placed| {
                String::from(if data.props.is_solid(placed) {
                    "yes"
                } else {
                    "no"
                })
            }),
            Self::LightBrightness | Self::LightReach => placed
                .filter(|placed| data.gameplay.lighting.props.contains_key(&placed.prop))
                .map_or_else(
                    || String::from("no light"),
                    |placed| {
                        let scale = if self == Self::LightReach {
                            placed.light.reach
                        } else {
                            placed.light.brightness
                        };
                        format!("{scale}x")
                    },
                ),
            Self::DeviceParam(_, param) => match item {
                Some(EditorItem::Device(index, _)) => {
                    room.devices.get(index).map_or_else(String::new, |device| {
                        let mut kind = device.kind.clone();
                        kind.params()
                            .get(usize::from(param))
                            .map_or_else(String::new, |param| param.value.to_string())
                    })
                }
                _ => String::new(),
            },
            Self::EnemyType => spawn.map_or_else(String::new, |spawn| {
                let type_id = spawn.enemy.type_in(chapter);
                let shown = match &spawn.enemy {
                    SpawnedEnemy::Slot(slot) => format!("slot {slot}: {type_id}"),
                    SpawnedEnemy::TypeId(_) => type_id.to_string(),
                };
                match data.enemies.types.get(type_id) {
                    Some(enemy) => format!("{shown}  ({})", enemy.category()),
                    None => shown,
                }
            }),
            Self::EnemyFacing => spawn.map_or_else(String::new, |spawn| spawn.facing.to_string()),
            Self::X => origin.map_or_else(String::new, |origin| origin.x.to_string()),
            Self::Y => origin.map_or_else(String::new, |origin| origin.y.to_string()),
            Self::Width => rect.map_or_else(String::new, |rect| rect.width.to_string()),
            Self::Height => rect.map_or_else(String::new, |rect| rect.height.to_string()),
            Self::Rotation => item
                .and_then(|item| item.placement(room))
                .map_or_else(String::new, |placement| placement.rotation_deg.to_string()),
            Self::Mirrored => item
                .and_then(|item| item.placement(room))
                .map_or_else(String::new, |placement| {
                    String::from(if placement.mirrored { "yes" } else { "no" })
                }),
            Self::Opacity => item
                .and_then(|item| item.placement(room))
                .map_or_else(String::new, |placement| placement.opacity.to_string()),
            Self::Colorway => look
                .colorway
                .as_ref()
                .map_or_else(|| String::from("none"), ToString::to_string),
            Self::Wave => spawn.map_or_else(String::new, |spawn| spawn.wave.to_string()),
            Self::BodyHeight
            | Self::HurtboxWidth
            | Self::HurtboxHeight
            | Self::Attack
            | Self::HitboxX
            | Self::HitboxY
            | Self::HitboxWidth
            | Self::HitboxHeight => self.hitbox_value(data, defaults, attack),
        }
    }

    /// Steps the field by `steps` (negative to decrease) in the edited room,
    /// for every selected item.
    pub(super) fn adjust(
        self,
        room: &mut RoomConfig,
        selection: &[EditorItem],
        data: &GameData,
        steps: f32,
    ) {
        let item = selection.last().copied();
        let cycle = |options: Vec<String>, current: &str| {
            let count = options.len();
            let index = options
                .iter()
                .position(|option| option == current)
                .unwrap_or(0);
            let next = (index as isize + steps.signum() as isize).rem_euclid(count.max(1) as isize);
            options.get(next.cast_unsigned()).cloned()
        };
        match self {
            // The look's fields and the chapter's, edited through
            // `adjust_look` and `adjust_chapter`; the chapter shown, by the
            // editor itself.
            Self::Background
            | Self::BackgroundOver
            | Self::Colorway
            | Self::Chapter
            | Self::Entrance
            | Self::Slot(_)
            | Self::StrongerSlot(_)
            | Self::Boss
            | Self::Mood(_) => {}
            Self::Playable => room.playable = !room.playable,
            // Both sides keep at least one viewport, so the view never
            // shows past the room.
            Self::RoomWidth => {
                room.size.width_h = (room.size.width_h + steps * ROOM_SIZE_STEP_H)
                    .max(data.gameplay.viewport_width_h());
            }
            Self::RoomHeight => {
                room.size.height_h = (room.size.height_h + steps * ROOM_SIZE_STEP_H)
                    .max(data.gameplay.viewport.height_h);
            }
            Self::RoomEntrance => {
                if room.entrance.is_some() {
                    EditorItem::remove_all(room, &[EditorItem::Entrance]);
                } else {
                    let y_h = room.spawn().y_h;
                    room.player_spawn = None;
                    room.entrance = Some(RoomEntrance { y_h });
                }
            }
            Self::Exit => {
                room.exit = match room.exit {
                    Some(_) => None,
                    // A new door opens on the floor the hero starts on.
                    None => Some(RoomExit {
                        y_h: room.spawn().y_h,
                    }),
                };
            }
            Self::Fill => {
                let materials = data
                    .surfaces
                    .materials
                    .keys()
                    .map(ToString::to_string)
                    .collect();
                let current = match selection.iter().rev().find_map(|item| item.fill(room)) {
                    Some(Fill::Material(material)) => material.to_string(),
                    Some(Fill::Color(_)) | None => String::new(),
                };
                if let Some(material) =
                    cycle(materials, &current).and_then(|material| material.parse().ok())
                {
                    let fill = Fill::Material(material);
                    for item in selection {
                        item.set_fill(room, &fill);
                    }
                }
            }
            Self::Layer => {
                let layer = match item {
                    Some(EditorItem::Decoration(index)) => room
                        .decorations
                        .get_mut(index)
                        .map(|decoration| &mut decoration.layer),
                    Some(EditorItem::Prop(index)) => {
                        room.props.get_mut(index).map(|placed| &mut placed.layer)
                    }
                    _ => None,
                };
                if let Some(layer) = layer {
                    *layer = match layer {
                        DecorationLayer::Background => DecorationLayer::Foreground,
                        DecorationLayer::Foreground => DecorationLayer::Background,
                    };
                }
            }
            Self::DeviceParam(_, param) => {
                if let Some(EditorItem::Device(index, _)) = item
                    && let Some(device) = room.devices.get_mut(index)
                    && let Some(mut param) =
                        device.kind.params().into_iter().nth(usize::from(param))
                {
                    param.value.step(steps);
                }
            }
            Self::PropType => {
                if let Some(EditorItem::Prop(index)) = item
                    && let Some(placed) = room.props.get_mut(index)
                {
                    let names = data.props.props.keys().map(ToString::to_string).collect();
                    if let Some(prop) =
                        cycle(names, &placed.prop).and_then(|prop| prop.parse().ok())
                    {
                        placed.prop = prop;
                    }
                }
            }
            Self::Solid => {
                if let Some(EditorItem::Prop(index)) = item
                    && let Some(placed) = room.props.get_mut(index)
                {
                    // Back to what its sprite says is no choice at all, and
                    // is left out of the file.
                    let solid = !data.props.is_solid(placed);
                    placed.solid = None;
                    if data.props.is_solid(placed) != solid {
                        placed.solid = Some(solid);
                    }
                }
            }
            Self::EnemyType => {
                if let Some(EditorItem::Enemy(index)) = item
                    && let Some(spawn) = room.enemy_spawns.get_mut(index)
                {
                    // A slot steps through the slots; a type named outright
                    // (in the test room) through the types.
                    match &mut spawn.enemy {
                        SpawnedEnemy::Slot(slot) => {
                            let slots = EnemySlot::all().map(|slot| slot.to_string()).collect();
                            if let Some(next) = cycle(slots, &slot.to_string())
                                .and_then(|next| next.parse::<EnemySlot>().ok())
                            {
                                *slot = next;
                            }
                        }
                        SpawnedEnemy::TypeId(type_id) => {
                            let types = data
                                .enemies
                                .by_category()
                                .into_iter()
                                .map(ToString::to_string)
                                .collect();
                            if let Some(next) = cycle(types, type_id)
                                .and_then(|next| next.parse::<EnemyTypeId>().ok())
                            {
                                *type_id = next;
                            }
                        }
                    }
                }
            }
            Self::EnemyFacing => {
                if let Some(EditorItem::Enemy(index)) = item
                    && let Some(spawn) = room.enemy_spawns.get_mut(index)
                {
                    spawn.facing = match spawn.facing {
                        Facing::Left => Facing::Right,
                        Facing::Right => Facing::Left,
                    };
                }
            }
            Self::X | Self::Y => {
                let step = Vec2::new(
                    if self == Self::X { steps * SNAP_H } else { 0.0 },
                    if self == Self::Y { steps * SNAP_H } else { 0.0 },
                );
                for item in selection {
                    if let Some(origin) = item.origin(room) {
                        item.set_origin(room, origin + step);
                    }
                }
            }
            Self::Width | Self::Height => {
                if let Some(rect) = item.and_then(|item| item.rect_mut(room)) {
                    let size = if self == Self::Width {
                        &mut rect.width
                    } else {
                        &mut rect.height
                    };
                    *size = (*size + steps * SNAP_H).max(SNAP_H);
                }
            }
            Self::Rotation => {
                // Half a turn brings a platform's rectangle back onto
                // itself, so its angle stays within a quarter turn either
                // way; anything else is turned all the way round. Adding 0.0
                // turns -0.0 into 0.0.
                let half_turn = if matches!(item, Some(EditorItem::Platform(_))) {
                    90.0
                } else {
                    180.0
                };
                if let Some(placement) = item.and_then(|item| item.placement_mut(room)) {
                    let turned = placement.rotation_deg + steps * ROTATION_STEP_DEG;
                    placement.rotation_deg =
                        (turned + half_turn).rem_euclid(2.0 * half_turn) - half_turn + 0.0;
                }
            }
            Self::Mirrored => {
                if let Some(placement) = item.and_then(|item| item.placement_mut(room)) {
                    placement.mirrored = !placement.mirrored;
                }
            }
            Self::Opacity => {
                if let Some(placement) = item.and_then(|item| item.placement_mut(room)) {
                    // Rounded to the step, so repeated presses don't drift.
                    let faded = ((placement.opacity + steps * OPACITY_STEP) / OPACITY_STEP).round()
                        * OPACITY_STEP;
                    placement.opacity = faded.clamp(0.0, 1.0);
                }
            }
            Self::LightBrightness | Self::LightReach => {
                if let Some(EditorItem::Prop(index)) = item
                    && let Some(placed) = room.props.get_mut(index)
                    && data.gameplay.lighting.props.contains_key(&placed.prop)
                {
                    // A light may go out, but one that shines reaches somewhere.
                    let (scale, least) = if self == Self::LightReach {
                        (&mut placed.light.reach, LIGHT_STEPS_PER_UNIT.recip())
                    } else {
                        (&mut placed.light.brightness, 0.0)
                    };
                    // Rounded to the step, so repeated presses don't drift.
                    let stepped =
                        (*scale * LIGHT_STEPS_PER_UNIT + steps).round() / LIGHT_STEPS_PER_UNIT;
                    *scale = stepped.clamp(least, MAX_LIGHT_SCALE);
                }
            }
            Self::Wave => {
                if let Some(EditorItem::Enemy(index)) = item
                    && let Some(spawn) = room.enemy_spawns.get_mut(index)
                {
                    spawn.wave = if steps < 0.0 {
                        spawn.wave.saturating_sub(1)
                    } else {
                        spawn.wave.saturating_add(1).min(MAX_WAVE)
                    };
                }
            }
            // Hitboxes live outside the room: see `Field::adjust_hitbox`.
            Self::Room
            | Self::BodyHeight
            | Self::HurtboxWidth
            | Self::HurtboxHeight
            | Self::Attack
            | Self::HitboxX
            | Self::HitboxY
            | Self::HitboxWidth
            | Self::HitboxHeight => {}
        }
    }

    /// Stands a turned platform square again, leaves a prop as solid as its
    /// sprite is and as bright as its kind, or takes the room's exit away.
    pub(super) fn clear(self, room: &mut RoomConfig, item: Option<EditorItem>) {
        if matches!(self, Self::Rotation | Self::Mirrored | Self::Opacity)
            && let Some(placement) = item.and_then(|item| item.placement_mut(room))
        {
            let as_drawn = Placement::default();
            match self {
                Self::Rotation => placement.rotation_deg = as_drawn.rotation_deg,
                Self::Mirrored => placement.mirrored = as_drawn.mirrored,
                _ => placement.opacity = as_drawn.opacity,
            }
            return;
        }
        if self == Self::Exit {
            room.exit = None;
            return;
        }
        if let Some(EditorItem::Prop(index)) = item
            && let Some(placed) = room.props.get_mut(index)
        {
            match self {
                Self::Solid => placed.solid = None,
                Self::LightBrightness => {
                    placed.light.brightness = LightScale::default().brightness;
                }
                Self::LightReach => placed.light.reach = LightScale::default().reach,
                _ => {}
            }
        }
    }
}
