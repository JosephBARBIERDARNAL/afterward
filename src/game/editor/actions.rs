//! Everything the editor does on request, as one message: a shortcut and a
//! click on a button write the same `EditorAction`, and `run_actions` carries
//! it out, so the two can never disagree.

use super::*;
use crate::data::{
    BackgroundLayerRef, ChapterConfig, DecorationConfig, DecorationLayer, DeviceConfig, DeviceKind,
    EnemySlot, EnemySpawnConfig, Facing, Placement, PropConfig, SpawnPosition, SpawnedEnemy,
};
use std::fs;

/// What a new item added with P, D, E, O or T (or the toolbar) is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NewItem {
    Platform,
    Decoration,
    Enemy,
    Prop,
    Device,
    /// A spot an echo of the hero may stand on.
    Echo,
}

/// A playtest setting: the rows of the settings Cmd+R opens.
pub(super) const PLAYTEST_ROWS: usize = 4;

#[derive(Message, Clone, Debug, PartialEq)]
pub(super) enum EditorAction {
    Save,
    /// Opens the playtest settings, which ask how the room is to be played.
    OpenPlaytest,
    Undo,
    Redo,
    Duplicate,
    Copy,
    Cut,
    Paste,
    SelectAll,
    ToggleFrame,
    ToggleSight,
    /// Hides the grid, the outlines, the overlays and the panels, to see
    /// the room alone as it is played.
    ToggleClean,
    ToggleHelp,
    /// Deselects and shows the next page of rows: the room, its chapter,
    /// the chapter's mood.
    NextPage,
    Add(NewItem),
    /// Tab: from the one selected item to the closest of its kind.
    SelectNextOfKind,
    Delete,
    /// The previous (-1) or next (1) room.
    Room(isize),
    FitRoom,
    /// Moves the inspector's focus up (-1) or down (1).
    MoveField(isize),
    /// Changes the focused inspector row by this many steps.
    StepField(f32),
    /// Focuses an inspector row and changes it.
    StepFieldAt(usize, f32),
    /// Focuses an inspector row, and opens it for typing if it takes text.
    EditField(usize),
    /// Opens the focused row for typing, if it takes text.
    TypeField,
    ClearField,
    ClearFieldAt(usize),
    /// Leaves the clean view, deselects, closes the help, then leaves (twice
    /// with unsaved edits).
    Escape,
    /// Hides or shows one layer of the room's backgrounds.
    ToggleLayer(BackgroundLayerRef),
    /// Fades a background layer of the room in (1) or out (-1) by a tenth.
    FadeLayer(BackgroundLayerRef, i8),
    /// Speeds a background layer's drift up rightwards (1) or leftwards (-1)
    /// by a hundredth of an H per second.
    DriftLayer(BackgroundLayerRef, i8),
    /// Shows every background layer of the room again.
    ShowAllLayers,
    /// Moves the playtest settings' focus up (-1) or down (1).
    PlaytestMove(isize),
    /// Focuses a playtest setting and changes it, one way or the other.
    PlaytestChange(usize, isize),
    PlaytestStart,
    PlaytestCancel,
}

impl EditorAction {
    /// Whether a button for this action is lit (a toggle that is on, or
    /// something waiting to be done), and whether it can be pressed at all.
    pub(super) fn looks(&self, editor: &RoomEditor, data: &GameData) -> (bool, bool) {
        let unsaved = || {
            !editor.unsaved_rooms(data).is_empty()
                || !editor.unsaved_chapters(data).is_empty()
                || editor.unsaved_hitboxes(data)
        };
        match self {
            Self::ToggleFrame => (editor.overlays.viewport, true),
            Self::ToggleSight => (editor.overlays.sight, true),
            Self::ToggleClean => (editor.overlays.clean, true),
            Self::ToggleHelp => (editor.help_pinned, true),
            Self::Save => (unsaved(), unsaved()),
            Self::Undo => (false, !editor.undo.is_empty()),
            Self::Redo => (false, !editor.redo.is_empty()),
            Self::Duplicate | Self::Copy | Self::Cut | Self::Delete => {
                (false, !editor.selected.is_empty())
            }
            Self::Paste => (false, editor.clipboard.is_some()),
            Self::EditField(row) => (*row == editor.field, true),
            Self::PlaytestChange(row, _) => (editor.playtest_row == Some(*row), true),
            Self::PlaytestStart => (true, true),
            Self::ShowAllLayers => {
                let hidden = !data
                    .look_of(editor.room_id, editor.chapter_id)
                    .hidden_background_layers
                    .is_empty();
                (false, hidden)
            }
            _ => (false, true),
        }
    }
}

#[derive(SystemParam)]
pub(super) struct EditorActionResources<'w, 's> {
    actions: MessageReader<'w, 's, EditorAction>,
    editor: ResMut<'w, RoomEditor>,
    data: ResMut<'w, GameData>,
    session: ResMut<'w, RunSession>,
    start_room: ResMut<'w, StartRoom>,
    random: ResMut<'w, RandomState>,
    save: Res<'w, PlayerSave>,
    next_screen: ResMut<'w, NextState<GameScreen>>,
    camera: Query<'w, 's, (&'static mut Transform, &'static mut Projection), With<RoomCamera>>,
}

pub(super) fn run_actions(resources: EditorActionResources) {
    let EditorActionResources {
        mut actions,
        mut editor,
        mut data,
        mut session,
        mut start_room,
        mut random,
        save,
        mut next_screen,
        mut camera,
    } = resources;
    for action in actions.read() {
        if editor.playtest_row.is_some() {
            // The settings take every request until they are answered.
            let playtest = &mut session.playtest;
            match action {
                EditorAction::PlaytestCancel | EditorAction::Escape => editor.playtest_row = None,
                EditorAction::PlaytestStart | EditorAction::OpenPlaytest => {
                    editor.playtest_row = None;
                    *start_room = StartRoom {
                        room_id: if editor.playtest_in_test_room {
                            RoomConfig::TEST_ROOM_ID
                        } else {
                            editor.room_id
                        },
                        chapter_id: editor.chapter_id,
                    };
                    next_screen.set(screens::reset_run(
                        &mut session,
                        &data,
                        *start_room,
                        &mut random,
                        &save.slot().bought,
                    ));
                }
                EditorAction::PlaytestMove(step) => {
                    editor.playtest_row = editor.playtest_row.map(|row| {
                        (row as isize + step).rem_euclid(PLAYTEST_ROWS as isize) as usize
                    });
                }
                EditorAction::PlaytestChange(row, step) => {
                    editor.playtest_row = Some(*row);
                    match row {
                        0 => editor.playtest_in_test_room = !editor.playtest_in_test_room,
                        1 => playtest.infinite_health = !playtest.infinite_health,
                        2 => playtest.no_enemies = !playtest.no_enemies,
                        _ => {
                            let choices = STARTING_BONUSES;
                            let at = choices
                                .iter()
                                .position(|choice| *choice == playtest.starting_bonuses)
                                .unwrap_or(0) as isize;
                            let next = (at + step).rem_euclid(choices.len() as isize) as usize;
                            if let Some(&choice) = choices.get(next) {
                                playtest.starting_bonuses = choice;
                            }
                        }
                    }
                }
                _ => {}
            }
            continue;
        }
        if *action != EditorAction::Escape {
            editor.leave_armed = false;
        }
        // Where an added or pasted item lands: under the cursor, or in the
        // middle of the view when the cursor is on a panel.
        let view_center_h = camera
            .single()
            .map(|(transform, _)| transform.translation.truncate() / H_WORLD_UNITS)
            .unwrap_or_default();
        let at_h = editor
            .cursor_h
            .filter(|_| !editor.pointer_over_panel)
            .unwrap_or(view_center_h);
        match action {
            EditorAction::Save => editor.save(&mut data),
            EditorAction::OpenPlaytest => {
                // A room that fails validation would not load; the panel says why.
                if let Err(problem) = data.validate() {
                    editor.problem = Some(problem.to_string());
                } else {
                    editor.playtest_row = Some(0);
                    editor.text_entry = None;
                }
            }
            EditorAction::Undo => editor.step_history(&mut data, true),
            EditorAction::Redo => editor.step_history(&mut data, false),
            EditorAction::Duplicate => {
                let Some(copied) = data.rooms.get(&editor.room_id).and_then(|room| {
                    Clipboard::copy(room, Catalogs::from(&*data), &editor.selected)
                }) else {
                    continue;
                };
                let mut duplicates = Vec::new();
                // Duplicates land one H to the right of the originals.
                editor.edit(&mut data, |room| {
                    duplicates = copied.paste(room, copied.origin + Vec2::X);
                });
                editor.selected = duplicates;
                editor.field = 0;
            }
            EditorAction::Copy | EditorAction::Cut => {
                let room = data.rooms.get(&editor.room_id);
                let Some(copied) = room.and_then(|room| {
                    Clipboard::copy(room, Catalogs::from(&*data), &editor.selected)
                }) else {
                    continue;
                };
                editor.clipboard = Some(copied);
                if *action == EditorAction::Cut {
                    let selection = editor.selected.clone();
                    editor.edit(&mut data, |room| EditorItem::remove_all(room, &selection));
                    editor.select(None);
                }
            }
            EditorAction::Paste => {
                let Some(copied) = editor.clipboard.clone() else {
                    continue;
                };
                let at = Vec2::new(snap(at_h.x, false), snap(at_h.y, false));
                let mut pasted = Vec::new();
                editor.edit(&mut data, |room| pasted = copied.paste(room, at));
                editor.selected = pasted;
                editor.field = 0;
            }
            EditorAction::SelectAll => {
                if let Some(room) = data.rooms.get(&editor.room_id) {
                    editor.selected = EditorItem::all(room)
                        .filter(|item| !matches!(item, EditorItem::PlayerSpawn | EditorItem::Bonus))
                        .collect();
                    editor.field = 0;
                }
            }
            EditorAction::ToggleFrame => editor.overlays.viewport = !editor.overlays.viewport,
            EditorAction::ToggleSight => editor.overlays.sight = !editor.overlays.sight,
            EditorAction::ToggleClean => editor.overlays.clean = !editor.overlays.clean,
            EditorAction::ToggleHelp => editor.help_pinned = !editor.help_pinned,
            EditorAction::NextPage => {
                editor.select(None);
                editor.page = editor.page.next();
                editor.field = 0;
                editor.text_entry = None;
            }
            EditorAction::Add(new) => editor.add(&mut data, *new, at_h),
            EditorAction::SelectNextOfKind => {
                // From the one item selected to its nearest neighbor of the
                // same kind, measured middle to middle.
                let (&[selected], Some(room)) =
                    (editor.selected.as_slice(), data.rooms.get(&editor.room_id))
                else {
                    continue;
                };
                let middle = |item: EditorItem| {
                    item.bounds(room, Catalogs::from(&*data)).map(|rect| {
                        Vec2::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0)
                    })
                };
                let Some(from) = middle(selected) else {
                    continue;
                };
                let closest = EditorItem::all(room)
                    .filter(|item| {
                        *item != selected
                            && std::mem::discriminant(item) == std::mem::discriminant(&selected)
                    })
                    .filter_map(|item| Some((item, middle(item)?.distance_squared(from))))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(item, _)| item);
                if closest.is_some() {
                    editor.select(closest);
                }
            }
            EditorAction::Delete => {
                if editor.selected.is_empty() {
                    continue;
                }
                let selection = editor.selected.clone();
                editor.edit(&mut data, |room| EditorItem::remove_all(room, &selection));
                editor.select(None);
            }
            EditorAction::Room(step) => {
                let room_ids = data.rooms.keys().copied().collect::<Vec<_>>();
                let next = room_ids
                    .iter()
                    .position(|id| *id == editor.room_id)
                    .and_then(|position| {
                        room_ids
                            .get(usize::try_from(position as isize + step).ok()?)
                            .copied()
                    });
                if let Some(room_id) = next {
                    editor.open_room(room_id);
                }
            }
            EditorAction::FitRoom => {
                let (Ok((mut transform, mut projection)), Some(room)) =
                    (camera.single_mut(), data.rooms.get(&editor.room_id))
                else {
                    continue;
                };
                let room_size_h = Vec2::new(room.size.width_h, room.size.height_h);
                let view_size_h = Vec2::new(
                    data.gameplay.viewport_width_h(),
                    data.gameplay.viewport.height_h,
                );
                if let Projection::Orthographic(orthographic) = &mut *projection {
                    orthographic.scale = (room_size_h / view_size_h * 1.05)
                        .max_element()
                        .clamp(MIN_ZOOM, MAX_ZOOM);
                }
                transform.translation.x = room_size_h.x / 2.0 * H_WORLD_UNITS;
                transform.translation.y = room_size_h.y / 2.0 * H_WORLD_UNITS;
            }
            EditorAction::MoveField(step) => {
                let count = editor.fields().len().max(1) as isize;
                editor.field = (editor.field as isize + step).rem_euclid(count) as usize;
                editor.text_entry = None;
            }
            EditorAction::StepFieldAt(row, steps) => {
                editor.field = *row;
                editor.text_entry = None;
                editor.step_field(&mut data, *steps);
            }
            EditorAction::StepField(steps) => editor.step_field(&mut data, *steps),
            EditorAction::EditField(row) => {
                editor.field = *row;
                editor.text_entry = None;
                editor.start_typing(&data);
            }
            EditorAction::TypeField => editor.start_typing(&data),
            EditorAction::ClearFieldAt(row) => {
                editor.field = *row;
                editor.text_entry = None;
                editor.clear_field(&mut data);
            }
            EditorAction::ClearField => editor.clear_field(&mut data),
            EditorAction::Escape => {
                let unsaved = !editor.unsaved_rooms(&data).is_empty()
                    || !editor.unsaved_chapters(&data).is_empty()
                    || editor.unsaved_hitboxes(&data);
                if editor.overlays.clean {
                    editor.overlays.clean = false;
                } else if editor.help_pinned {
                    editor.help_pinned = false;
                } else if !editor.selected.is_empty() {
                    editor.select(None);
                } else if !unsaved || editor.leave_armed {
                    next_screen.set(GameScreen::MainMenu);
                } else {
                    editor.leave_armed = true;
                }
            }
            EditorAction::ToggleLayer(layer) => {
                let layer = layer.clone();
                editor.edit_look(&mut data, |look| look.toggle_layer(layer));
            }
            EditorAction::ShowAllLayers => {
                editor.edit_look(&mut data, |look| look.hidden_background_layers.clear());
            }
            EditorAction::FadeLayer(layer, way) => {
                let (layer, step) = (layer.clone(), f32::from(*way) / 10.0);
                editor.edit_look(&mut data, |look| look.fade_layer(layer, step));
            }
            EditorAction::DriftLayer(layer, way) => {
                let (layer, step) = (layer.clone(), f32::from(*way) / 100.0);
                editor.edit_look(&mut data, |look| look.drift_layer(layer, step));
            }
            EditorAction::PlaytestMove(_)
            | EditorAction::PlaytestChange(..)
            | EditorAction::PlaytestStart
            | EditorAction::PlaytestCancel => {}
        }
    }
}

impl RoomEditor {
    /// Writes every changed room and the changed hitboxes. Saving is refused
    /// while the data is invalid, and a write that fails leaves the rest
    /// unsaved: either way the panel says why.
    fn save(&mut self, data: &mut GameData) {
        if let Err(problem) = data.validate() {
            self.problem = Some(problem.to_string());
            return;
        }
        for room_id in self.unsaved_rooms(data) {
            let Some(room) = data.rooms.get(&room_id) else {
                continue;
            };
            let path = RoomConfig::file_path(&data.asset_root, room_id);
            if let Err(error) = fs::write(&path, room.to_string()) {
                self.problem = Some(format!("Could not write {}: {error}", path.display()));
                return;
            }
            self.saved.insert(room_id, room.clone());
        }
        for chapter_id in self.unsaved_chapters(data) {
            let Some(chapter) = data.chapters.get(&chapter_id) else {
                continue;
            };
            let path = ChapterConfig::file_path(&data.asset_root, chapter_id);
            let written = chapter.to_string();
            if let Err(error) = fs::write(&path, &written) {
                self.problem = Some(format!("Could not write {}: {error}", path.display()));
                return;
            }
            self.saved_chapters.insert(chapter_id, written);
        }
        if self.unsaved_hitboxes(data) {
            let hitboxes = Hitboxes::of(data);
            if let Err(error) = hitboxes.save(&data.asset_root) {
                self.problem = Some(format!("Hitboxes not saved: {error}"));
                return;
            }
            self.saved_hitboxes = Some(hitboxes);
        }
    }

    /// Undoes (or redoes) one step, opening the room it changed.
    fn step_history(&mut self, data: &mut GameData, undo: bool) {
        let step = if undo {
            self.undo.pop()
        } else {
            self.redo.pop()
        };
        let Some(step) = step else {
            return;
        };
        let room_id = match &step {
            Snapshot::Room(room_id, _) => Some(*room_id),
            Snapshot::Chapter(..) | Snapshot::Hitboxes(_) => None,
        };
        if let Some(current) = step.restore(data) {
            if undo {
                self.redo.push(current);
            } else {
                self.undo.push(current);
            }
        }
        if let Some(room_id) = room_id.filter(|room_id| *room_id != self.room_id) {
            self.open_room(room_id);
        }
        self.view_dirty = true;
    }

    /// Adds a platform, decoration, enemy, prop, device or echo spot around `at_h` and
    /// selects it.
    fn add(&mut self, data: &mut GameData, new: NewItem, at_h: Vec2) {
        let Some(room) = data.rooms.get(&self.room_id) else {
            return;
        };
        let mut added = None;
        if new == NewItem::Enemy {
            let enemy = self
                .enemy
                .clone()
                .unwrap_or(SpawnedEnemy::Slot(EnemySlot::Regular(0)));
            self.edit(data, |room| {
                room.enemy_spawns.push(EnemySpawnConfig {
                    label: None,
                    enemy,
                    position_h: SpawnPosition {
                        x_h: snap(at_h.x, false),
                        y_h: snap(at_h.y, false),
                    },
                    facing: Facing::default(),
                    wave: 0,
                });
                added = Some(EditorItem::Enemy(room.enemy_spawns.len() - 1));
            });
            self.select(added);
            return;
        }
        if new == NewItem::Echo {
            self.edit(data, |room| {
                room.echo_spots.push(SpawnPosition {
                    x_h: snap(at_h.x, false),
                    y_h: snap(at_h.y, false),
                });
                added = Some(EditorItem::Echo(room.echo_spots.len() - 1));
            });
            self.select(added);
            return;
        }
        if new == NewItem::Device {
            // A new device of the kind placed or picked last, standing on
            // the cursor.
            let tag = self.device;
            self.edit(data, |room| {
                room.devices.push(DeviceConfig {
                    label: None,
                    position_h: SpawnPosition {
                        x_h: snap(at_h.x, false),
                        y_h: snap(at_h.y, false),
                    },
                    kind: DeviceKind::from(tag),
                    placement: Placement::default(),
                });
                added = Some(EditorItem::Device(room.devices.len() - 1, tag));
            });
            self.select(added);
            return;
        }
        if new == NewItem::Prop {
            // The prop placed or picked last, else the catalog's first,
            // standing on the cursor.
            let Some(prop) = self
                .prop
                .clone()
                .or_else(|| data.props.props.keys().next().cloned())
            else {
                return;
            };
            self.edit(data, |room| {
                room.props.push(PropConfig {
                    label: None,
                    prop,
                    position_h: SpawnPosition {
                        x_h: snap(at_h.x, false),
                        y_h: snap(at_h.y, false),
                    },
                    layer: DecorationLayer::default(),
                    solid: None,
                    placement: Placement::default(),
                });
                added = Some(EditorItem::Prop(room.props.len() - 1));
            });
            self.select(added);
            return;
        }
        let decoration = new == NewItem::Decoration;
        let (width, height) = if decoration {
            (4.0, 3.0)
        } else {
            (3.0, SNAP_H)
        };
        // The fill picked last, else the one this room already paints this
        // kind of item with, else the catalog's first material.
        let same_kind = if decoration {
            room.decorations.first().map(|decoration| &decoration.fill)
        } else {
            room.platforms.first().map(|block| &block.fill)
        };
        let Some(fill) = self.fill.as_ref().or(same_kind).cloned().or_else(|| {
            data.surfaces
                .materials
                .keys()
                .next()
                .cloned()
                .map(Fill::Material)
        }) else {
            return;
        };
        let rect_h = RectH {
            x: snap(at_h.x - width / 2.0, false),
            y: snap(at_h.y - height / 2.0, false),
            width,
            height,
        };
        self.edit(data, |room| {
            added = Some(if decoration {
                room.decorations.push(DecorationConfig {
                    label: None,
                    fill,
                    layer: DecorationLayer::Background,
                    rect_h,
                    placement: Placement::default(),
                });
                EditorItem::Decoration(room.decorations.len() - 1)
            } else {
                room.platforms.push(PlatformConfig {
                    label: None,
                    fill,
                    rect_h,
                    placement: Placement::default(),
                });
                EditorItem::Platform(room.platforms.len() - 1)
            });
        });
        self.select(added);
    }

    /// Changes the focused inspector row by `steps` (negative to decrease).
    fn step_field(&mut self, data: &mut GameData, steps: f32) {
        let Some(field) = self.fields().get(self.field).copied() else {
            return;
        };
        let direction = steps.signum();
        let selection = self.selected.clone();
        let item = self.primary();
        match field {
            Field::Room => {
                let room_ids = data.rooms.keys().copied().collect::<Vec<_>>();
                let next =
                    room_ids
                        .iter()
                        .position(|id| *id == self.room_id)
                        .and_then(|position| {
                            let next = position as isize + direction as isize;
                            room_ids.get(usize::try_from(next).ok()?).copied()
                        });
                if let Some(room_id) = next {
                    self.open_room(room_id);
                }
            }
            Field::Attack => {
                let count = self
                    .selected_enemy_type(data)
                    .and_then(|type_id| data.enemies.types.get(&type_id))
                    .map_or(0, |enemy| {
                        usize::from(enemy.attack.is_some()) + enemy.attacks.len()
                    });
                self.attack = (self.attack as isize + direction as isize)
                    .rem_euclid(count.max(1) as isize) as usize;
            }
            field if field.is_hitbox() => {
                let type_id = self.selected_enemy_type(data);
                let attack = self.attack;
                self.edit_hitboxes(data, |data| {
                    field.adjust_hitbox(data, type_id.as_ref(), attack, steps);
                });
            }
            Field::Chapter => self.view_chapter(data, direction as isize),
            field if field.edits_chapter() => {
                let mut chapter = data.chapter(self.chapter_id).clone();
                field.adjust_chapter(&mut chapter, data, steps);
                self.edit_chapter(data, |edited| *edited = chapter);
            }
            field if field.edits_look() => {
                let mut look = data.look_of(self.room_id, self.chapter_id).clone();
                field.adjust_look(&mut look, data, steps);
                self.edit_look(data, |edited| *edited = look);
            }
            field => {
                let snapshot = &*data;
                let Some(mut room) = snapshot.rooms.get(&self.room_id).cloned() else {
                    return;
                };
                field.adjust(&mut room, &selection, snapshot, steps);
                self.edit(data, |edited| *edited = room);
                if let Some(EditorItem::Enemy(index)) = item
                    && field == Field::EnemyType
                {
                    self.enemy = data
                        .rooms
                        .get(&self.room_id)
                        .and_then(|room| room.enemy_spawns.get(index))
                        .map(|spawn| spawn.enemy.clone());
                }
                if let Some(EditorItem::Prop(index)) = item
                    && field == Field::PropType
                {
                    self.prop = data
                        .rooms
                        .get(&self.room_id)
                        .and_then(|room| room.props.get(index))
                        .map(|placed| placed.prop.clone());
                }
                if field == Field::Fill {
                    self.fill = data
                        .rooms
                        .get(&self.room_id)
                        .and_then(|room| item.and_then(|item| item.fill(room)))
                        .cloned();
                }
            }
        }
    }

    /// Opens the focused row for typing, holding its current text.
    fn start_typing(&mut self, data: &GameData) {
        let Some(field) = self
            .fields()
            .get(self.field)
            .copied()
            .filter(|field| field.is_text())
        else {
            return;
        };
        let item = self.primary();
        let text = if field.edits_chapter() {
            Some(field.chapter_value(data.chapter(self.chapter_id)))
        } else if field.edits_look() {
            field.look_text(data.look_of(self.room_id, self.chapter_id))
        } else {
            data.rooms
                .get(&self.room_id)
                .and_then(|room| field.text(room, item))
        };
        self.text_entry = Some(text.unwrap_or_default());
    }

    fn clear_field(&mut self, data: &mut GameData) {
        if let Some(field) = self.fields().get(self.field).copied() {
            if field.edits_look() {
                self.edit_look(data, |look| field.clear_look(look));
                return;
            }
            let item = self.primary();
            self.edit(data, |room| field.clear(room, item));
        }
    }
}
