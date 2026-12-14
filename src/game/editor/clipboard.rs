//! Copy and paste: the selected platforms, decorations, props, devices,
//! enemies and echo spots, kept relative to their lower-left corner so they paste at the cursor of any
//! room.

use super::*;
use crate::data::{
    DecorationConfig, DeviceConfig, EnemySpawnConfig, PlatformConfig, PropConfig, SpawnPosition,
};

#[derive(Clone)]
pub(super) struct Clipboard {
    /// Where the copied items' lower-left corner was in their room.
    pub(super) origin: Vec2,
    platforms: Vec<PlatformConfig>,
    decorations: Vec<DecorationConfig>,
    props: Vec<PropConfig>,
    devices: Vec<DeviceConfig>,
    enemies: Vec<EnemySpawnConfig>,
    echo_spots: Vec<SpawnPosition>,
}

impl Clipboard {
    /// Copies `items` of `room`; the player spawn, bonus and doors are left out.
    /// `None` when nothing copyable is selected.
    pub(super) fn copy(
        room: &RoomConfig,
        catalogs: Catalogs,
        items: &[EditorItem],
    ) -> Option<Self> {
        let anchor = items
            .iter()
            .filter(|item| {
                !matches!(
                    item,
                    EditorItem::PlayerSpawn
                        | EditorItem::Bonus
                        | EditorItem::Entrance
                        | EditorItem::Exit
                )
            })
            .filter_map(|item| item.bounds(room, catalogs))
            .map(|rect| Vec2::new(rect.x, rect.y))
            .reduce(Vec2::min)?;
        let mut clipboard = Self {
            origin: anchor,
            platforms: Vec::new(),
            decorations: Vec::new(),
            props: Vec::new(),
            devices: Vec::new(),
            enemies: Vec::new(),
            echo_spots: Vec::new(),
        };
        for item in items {
            match *item {
                EditorItem::Platform(index) => {
                    clipboard
                        .platforms
                        .extend(room.platforms.get(index).cloned());
                }
                EditorItem::Decoration(index) => {
                    clipboard
                        .decorations
                        .extend(room.decorations.get(index).cloned());
                }
                EditorItem::Prop(index) => {
                    clipboard.props.extend(room.props.get(index).cloned());
                }
                EditorItem::Device(index, _) => {
                    clipboard.devices.extend(room.devices.get(index).cloned());
                }
                EditorItem::Enemy(index) => {
                    clipboard
                        .enemies
                        .extend(room.enemy_spawns.get(index).cloned());
                }
                EditorItem::Echo(index) => {
                    clipboard
                        .echo_spots
                        .extend(room.echo_spots.get(index).copied());
                }
                EditorItem::PlayerSpawn
                | EditorItem::Bonus
                | EditorItem::Entrance
                | EditorItem::Exit => {}
            }
        }
        clipboard.shift(-anchor);
        Some(clipboard)
    }

    /// Adds a copy of the clipboard to `room` with its lower-left corner at
    /// `at`, and returns the pasted items.
    pub(super) fn paste(&self, room: &mut RoomConfig, at: Vec2) -> Vec<EditorItem> {
        let mut pasted = self.clone();
        pasted.shift(at);
        let start = (
            room.platforms.len(),
            room.decorations.len(),
            room.props.len(),
            room.devices.len(),
            room.enemy_spawns.len(),
            room.echo_spots.len(),
        );
        room.platforms.extend(pasted.platforms);
        room.decorations.extend(pasted.decorations);
        room.props.extend(pasted.props);
        room.devices.extend(pasted.devices);
        room.enemy_spawns.extend(pasted.enemies);
        room.echo_spots.extend(pasted.echo_spots);
        (start.0..room.platforms.len())
            .map(EditorItem::Platform)
            .chain((start.1..room.decorations.len()).map(EditorItem::Decoration))
            .chain((start.2..room.props.len()).map(EditorItem::Prop))
            .chain(
                room.devices
                    .iter()
                    .enumerate()
                    .skip(start.3)
                    .map(|(index, device)| EditorItem::Device(index, device.kind.tag())),
            )
            .chain((start.4..room.enemy_spawns.len()).map(EditorItem::Enemy))
            .chain((start.5..room.echo_spots.len()).map(EditorItem::Echo))
            .collect()
    }

    fn shift(&mut self, offset: Vec2) {
        let rects = self
            .platforms
            .iter_mut()
            .map(|block| &mut block.rect_h)
            .chain(
                self.decorations
                    .iter_mut()
                    .map(|decoration| &mut decoration.rect_h),
            );
        for rect in rects {
            rect.x += offset.x;
            rect.y += offset.y;
        }
        let positions = self
            .enemies
            .iter_mut()
            .map(|spawn| &mut spawn.position_h)
            .chain(self.props.iter_mut().map(|placed| &mut placed.position_h))
            .chain(self.devices.iter_mut().map(|device| &mut device.position_h))
            .chain(self.echo_spots.iter_mut());
        for position in positions {
            position.x_h += offset.x;
            position.y_h += offset.y;
        }
    }
}
