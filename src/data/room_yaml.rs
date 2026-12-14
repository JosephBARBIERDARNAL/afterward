//! Writes a room back to YAML in the layout of `rooms/room_NNN.yaml`, so the
//! debug editor's saves stay readable and diff cleanly against hand edits.

use std::fmt::{self, Display, Formatter};

use super::{
    Backdrop, ChapterConfig, DecorationConfig, DecorationLayer, DeviceConfig, EnemySpawnConfig,
    EntranceStyle, Facing, Fill, LightScale, Look, ParamValue, Placement, PlatformConfig,
    PropConfig, RectH, RoomConfig, SizeH, SpawnedEnemy,
};

impl Display for RoomConfig {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        writeln!(formatter, "room_id: {}", self.room_id)?;
        if self.playable {
            writeln!(formatter, "playable: true")?;
        }
        writeln!(formatter, "size:")?;
        writeln!(formatter, "  width_h: {}", self.size.width_h)?;
        writeln!(formatter, "  height_h: {}", self.size.height_h)?;
        if let Some(look) = &self.look {
            writeln!(formatter, "look:")?;
            write!(formatter, "{}", YamlLook(look))?;
        }
        if let Some(spawn) = self.player_spawn {
            writeln!(formatter, "player_spawn:")?;
            writeln!(formatter, "  x_h: {}", spawn.x_h)?;
            writeln!(formatter, "  y_h: {}", spawn.y_h)?;
        }
        if let Some(entrance) = self.entrance {
            writeln!(
                formatter,
                "# The door in, in the left wall: the floor it opens on, which the hero\n\
                 # starts on."
            )?;
            writeln!(formatter, "entrance:")?;
            writeln!(formatter, "  y_h: {}", entrance.y_h)?;
        }
        if let Some(exit) = self.exit {
            writeln!(
                formatter,
                "# The door out, in the right wall: the floor it opens on."
            )?;
            writeln!(formatter, "exit:")?;
            writeln!(formatter, "  y_h: {}", exit.y_h)?;
        }
        writeln!(
            formatter,
            "# Solid platforms: land on their top, stop against their sides, bump\n\
             # your head on their underside. They stop shots too."
        )?;
        write!(formatter, "{}", YamlList("platforms", &self.platforms))?;
        writeln!(
            formatter,
            "# Decorations: non-solid panels behind the platforms or in front of the bodies."
        )?;
        write!(formatter, "{}", YamlList("decorations", &self.decorations))?;
        if !self.props.is_empty() {
            writeln!(
                formatter,
                "# Props: sprites standing on a spot (the middle of their bottom edge)."
            )?;
            write!(formatter, "{}", YamlList("props", &self.props))?;
        }
        if !self.devices.is_empty() {
            writeln!(
                formatter,
                "# Devices: traps, moving and folding platforms, buttons, doors and\n\
                 # ladders, each standing on a spot (the middle of its bottom edge)."
            )?;
            write!(formatter, "{}", YamlList("devices", &self.devices))?;
        }
        write!(
            formatter,
            "{}",
            YamlList("enemy_spawns", &self.enemy_spawns)
        )?;
        writeln!(
            formatter,
            "# The bonus item, laid once every enemy is down."
        )?;
        writeln!(formatter, "bonus:")?;
        writeln!(formatter, "  x_h: {}", self.bonus.x_h)?;
        writeln!(formatter, "  y_h: {}", self.bonus.y_h)?;
        if !self.echo_spots.is_empty() {
            writeln!(
                formatter,
                "# Where an echo of the hero may stand (its feet), one for each run\n\
                 # that died, each on a spot drawn at random."
            )?;
            writeln!(formatter, "echo_spots:")?;
            for spot in &self.echo_spots {
                writeln!(formatter, "  - {{ x_h: {}, y_h: {} }}", spot.x_h, spot.y_h)?;
            }
        }
        Ok(())
    }
}

/// A look's fields, each indented under its `look:` key.
struct YamlLook<'a>(&'a Look);

impl Display for YamlLook<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let look = self.0;
        // A color is quoted: unquoted, YAML reads `#` as a comment.
        let backdrops = look
            .background_profiles
            .iter()
            .map(|backdrop| match backdrop {
                Backdrop::Profile(profile) => profile.clone(),
                Backdrop::Color(color) => format!("\"{color}\""),
            })
            .collect::<Vec<_>>();
        writeln!(
            formatter,
            "  background_profiles: [{}]",
            backdrops.join(", ")
        )?;
        if !look.hidden_background_layers.is_empty() {
            let hidden = look
                .hidden_background_layers
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>();
            writeln!(
                formatter,
                "  hidden_background_layers: [{}]",
                hidden.join(", ")
            )?;
        }
        if !look.layer_opacity.is_empty() {
            let faded = look
                .layer_opacity
                .iter()
                .map(|(layer, opacity)| format!("{layer}: {opacity}"))
                .collect::<Vec<_>>();
            writeln!(formatter, "  layer_opacity: {{ {} }}", faded.join(", "))?;
        }
        if !look.layer_drift.is_empty() {
            let drifting = look
                .layer_drift
                .iter()
                .map(|(layer, drift)| format!("{layer}: {drift}"))
                .collect::<Vec<_>>();
            writeln!(formatter, "  layer_drift: {{ {} }}", drifting.join(", "))?;
        }
        if let Some(colorway) = &look.colorway {
            writeln!(formatter, "  colorway: {colorway}")?;
        }
        Ok(())
    }
}

/// Writes a chapter back in the layout of `chapters/chapter_NN.yaml`.
impl Display for ChapterConfig {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        writeln!(formatter, "chapter_id: {}", self.chapter_id)?;
        writeln!(
            formatter,
            "# How its rooms are drawn: the backdrop, and the colorway every\n\
             # platform, decoration, prop and device is redrawn in."
        )?;
        writeln!(formatter, "look:")?;
        write!(formatter, "{}", YamlLook(&self.look))?;
        if let Some(blackout) = &self.blackout {
            writeln!(formatter, "blackout:")?;
            writeln!(formatter, "  silhouette: \"{}\"", blackout.silhouette)?;
            writeln!(formatter, "  hero_glow: \"{}\"", blackout.hero_glow)?;
            writeln!(
                formatter,
                "  hero_glow_radius_h: {}",
                blackout.hero_glow_radius_h
            )?;
            let [shortest, longest] = blackout.pulse_interval_s;
            writeln!(formatter, "  pulse_interval_s: [{shortest}, {longest}]")?;
            writeln!(
                formatter,
                "  pulse_duration_s: {}",
                blackout.pulse_duration_s
            )?;
            writeln!(formatter, "  pulse_length_h: {}", blackout.pulse_length_h)?;
            if let Some(minimum) = blackout.pulse_min_length_h {
                writeln!(formatter, "  pulse_min_length_h: {minimum}")?;
            } else {
                writeln!(formatter, "  pulse_min_length_h: null")?;
            }
        }
        if let Some(bloom) = self.bloom {
            writeln!(formatter, "bloom:")?;
            writeln!(formatter, "  trail_radius_h: {}", bloom.trail_radius_h)?;
            writeln!(formatter, "  kill_radius_h: {}", bloom.kill_radius_h)?;
            writeln!(formatter, "  growth_s: {}", bloom.growth_s)?;
            writeln!(formatter, "  clear_spread_s: {}", bloom.clear_spread_s)?;
        }
        writeln!(formatter, "enemy_entrance: {}", self.enemy_entrance)?;
        writeln!(
            formatter,
            "# The enemy types on a room's slots 1 to 4: the one it holds, and the\n\
             # stronger one it now and then holds instead."
        )?;
        writeln!(formatter, "enemy_slots:")?;
        for slot in &self.enemy_slots {
            writeln!(
                formatter,
                "  - {{ base: {}, stronger: {} }}",
                slot.base, slot.stronger
            )?;
        }
        writeln!(formatter, "boss: {}", self.boss)?;
        writeln!(
            formatter,
            "# How dark its rooms stand, the grade over them, and what drifts in them."
        )?;
        writeln!(formatter, "mood:")?;
        let mood = yaml_serde::to_string(&self.mood).map_err(|_unwritable| fmt::Error)?;
        mood.lines()
            .try_for_each(|line| writeln!(formatter, "  {line}"))
    }
}

/// A top-level YAML list: `key: []` when empty, else one entry per item.
struct YamlList<'a, T>(&'a str, &'a [T]);

impl<T: Display> Display for YamlList<'_, T> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let Self(key, items) = self;
        if items.is_empty() {
            return writeln!(formatter, "{key}: []");
        }
        writeln!(formatter, "{key}:")?;
        items
            .iter()
            .try_for_each(|item| write!(formatter, "{item}"))
    }
}

impl Display for PlatformConfig {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let fields = [
            YamlFill(&self.fill).to_string(),
            format!("rect_h: {}", self.rect_h),
        ]
        .into_iter()
        .chain(placement_fields(&self.placement))
        .collect();
        write!(formatter, "{}", YamlEntry(fields))
    }
}

impl Display for DecorationConfig {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let fields = [
            YamlFill(&self.fill).to_string(),
            format!("layer: {}", self.layer),
            format!("rect_h: {}", self.rect_h),
        ]
        .into_iter()
        .chain(placement_fields(&self.placement))
        .collect();
        write!(formatter, "{}", YamlEntry(fields))
    }
}

impl Display for EnemySpawnConfig {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let wave = (self.wave > 0).then(|| format!("wave: {}", self.wave));
        let fields = [
            match &self.enemy {
                SpawnedEnemy::Slot(slot) => format!("slot: {slot}"),
                SpawnedEnemy::TypeId(type_id) => format!("type_id: {type_id}"),
            },
            format!(
                "position_h: {{ x: {}, y: {} }}",
                self.position_h.x_h, self.position_h.y_h
            ),
            format!("facing: {}", self.facing),
        ]
        .into_iter()
        .chain(wave)
        .collect();
        write!(formatter, "{}", YamlEntry(fields))
    }
}

impl Display for PropConfig {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let fields = [
            format!("prop: {}", self.prop),
            format!(
                "position_h: {{ x: {}, y: {} }}",
                self.position_h.x_h, self.position_h.y_h
            ),
        ]
        .into_iter()
        .chain((self.layer != DecorationLayer::default()).then(|| format!("layer: {}", self.layer)))
        .chain(self.solid.map(|solid| format!("solid: {solid}")))
        .chain((self.light != LightScale::default()).then(|| {
            format!(
                "light: {{ brightness: {}, reach: {} }}",
                self.light.brightness, self.light.reach
            )
        }))
        .chain(placement_fields(&self.placement))
        .collect();
        write!(formatter, "{}", YamlEntry(fields))
    }
}

impl Display for DeviceConfig {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        // Every value its kind lists, in the order the kind lists them.
        let mut kind = self.kind.clone();
        let params = kind
            .params()
            .into_iter()
            .map(|param| match &param.value {
                // Words are quoted as YAML strings.
                ParamValue::Text(text) => format!("{}: {}", param.key, YamlText(text)),
                value => format!("{}: {value}", param.key),
            })
            .collect::<Vec<_>>();
        let fields = [
            format!("kind: {}", self.kind.tag()),
            format!(
                "position_h: {{ x: {}, y: {} }}",
                self.position_h.x_h, self.position_h.y_h
            ),
        ]
        .into_iter()
        .chain(params)
        .chain(placement_fields(&self.placement))
        .collect();
        write!(formatter, "{}", YamlEntry(fields))
    }
}

/// The fields of a placement that differ from an item as drawn.
fn placement_fields(placement: &Placement) -> impl Iterator<Item = String> {
    // Adding 0.0 turns -0.0 into 0.0, which is no turn at all.
    let rotation = placement.rotation_deg + 0.0;
    [
        placement.mirrored.then(|| String::from("mirrored: true")),
        (rotation != 0.0).then(|| format!("rotation_deg: {rotation}")),
        (1.0 - placement.opacity != 0.0).then(|| format!("opacity: {}", placement.opacity)),
    ]
    .into_iter()
    .flatten()
}

/// The field a fill is written as: `material: <id>` or a quoted `color:`,
/// since an unquoted `#RRGGBB` would read back as a comment.
struct YamlFill<'a>(&'a Fill);

impl Display for YamlFill<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            Fill::Material(material) => write!(formatter, "material: {material}"),
            Fill::Color(color) => write!(formatter, "color: \"{color}\""),
        }
    }
}

/// One list entry's fields: `  - ` before the first, `    ` before the rest.
struct YamlEntry(Vec<String>);

impl Display for YamlEntry {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        self.0.iter().enumerate().try_for_each(|(index, field)| {
            let indent = if index == 0 { "  - " } else { "    " };
            writeln!(formatter, "{indent}{field}")
        })
    }
}

impl Display for RectH {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{{ x: {}, y: {}, width: {}, height: {} }}",
            self.x, self.y, self.width, self.height
        )
    }
}

/// Also written by the debug editor into `gameplay.yaml` and `enemy_types.yaml`.
impl Display for SizeH {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{{ width: {}, height: {} }}",
            self.width, self.height
        )
    }
}

impl Display for Facing {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Left => "left",
            Self::Right => "right",
        })
    }
}

impl Display for EntranceStyle {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Rise => "rise",
            Self::Glitch => "glitch",
            Self::Summoning => "summoning",
            Self::Kindle => "kindle",
            Self::Heave => "heave",
            Self::Mirage => "mirage",
            Self::Paper => "paper",
        })
    }
}

impl Display for DecorationLayer {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Background => "background",
            Self::Foreground => "foreground",
        })
    }
}

/// A YAML string scalar: plain when that reads back unchanged, otherwise
/// double-quoted with `\` and `"` escaped.
struct YamlText<'a>(&'a str);

impl Display for YamlText<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let text = self.0;
        let is_plain = text.chars().next().is_some_and(char::is_alphabetic)
            && !text.ends_with(' ')
            && text
                .chars()
                .all(|character| character.is_alphanumeric() || " _-.,()/'".contains(character))
            && !matches!(
                text.to_ascii_lowercase().as_str(),
                "true" | "false" | "yes" | "no" | "on" | "off" | "null" | "y" | "n"
            );
        if is_plain {
            formatter.write_str(text)
        } else {
            write!(
                formatter,
                "\"{}\"",
                text.replace('\\', "\\\\").replace('"', "\\\"")
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::GameData;
    use std::path::Path;

    #[test]
    fn every_room_reads_back_unchanged_after_being_written() {
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let data = GameData::load(&asset_root).expect("Chapter 1 YAML should be valid");
        for room in data.rooms.values() {
            let written = room.to_string();
            let read_back: RoomConfig =
                yaml_serde::from_str(&written).expect("written rooms are valid YAML");
            assert_eq!(&read_back, room, "room {} round trip", room.room_id);
        }
    }

    #[test]
    fn every_chapter_is_written_the_same_once_read_back() {
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let data = GameData::load(&asset_root).expect("Chapter 1 YAML should be valid");
        for chapter in data.chapters.values() {
            let written = chapter.to_string();
            let read_back: ChapterConfig =
                yaml_serde::from_str(&written).expect("written chapters are valid YAML");
            assert_eq!(read_back.look, chapter.look);
            assert_eq!(read_back.enemy_slots, chapter.enemy_slots);
            assert_eq!(
                read_back.to_string(),
                written,
                "chapter {}",
                chapter.chapter_id
            );
        }
    }

    #[test]
    fn a_platform_and_a_background_painted_a_plain_color_are_written_back_quoted() {
        let room: RoomConfig = yaml_serde::from_str(
            "
room_id: 0
size: { width_h: 24, height_h: 13.5 }
look:
  background_profiles: [city_blue_day, \"#203040\"]
player_spawn: { x_h: 2, y_h: 1 }
platforms:
  - { color: \"#2DE2D5\", rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns: []
bonus: { x_h: 20, y_h: 1 }
",
        )
        .expect("a color fill parses");
        let written = room.to_string();
        assert!(
            written.contains("color: \"#2DE2D5\""),
            "an unquoted #RRGGBB would read back as a YAML comment: {written}"
        );
        assert!(
            written.contains("background_profiles: [city_blue_day, \"#203040\"]"),
            "a background color is quoted too: {written}"
        );
        let read_back: RoomConfig =
            yaml_serde::from_str(&written).expect("the written room is valid YAML");
        assert_eq!(read_back, room);
    }

    #[test]
    fn a_platform_keeps_its_turn_through_a_round_trip() {
        let room: RoomConfig = yaml_serde::from_str(
            "
room_id: 3
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 2, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
  - { material: city_pavement, rect_h: { x: 8, y: 1, width: 6, height: 0.5 }, rotation_deg: -20 }
enemy_spawns: []
bonus: { x_h: 20, y_h: 1 }
",
        )
        .expect("a turned platform parses");
        assert_eq!(
            room.platforms
                .first()
                .expect("the room has a floor")
                .placement
                .rotation_deg,
            0.0
        );
        let written = room.to_string();
        assert_eq!(
            written.matches("rotation_deg").count(),
            1,
            "only the turned platform carries it: {written}"
        );
        assert!(written.contains("rotation_deg: -20"), "{written}");
        let read_back: RoomConfig =
            yaml_serde::from_str(&written).expect("the written room is valid YAML");
        assert_eq!(read_back, room);
    }

    /// Values stepped as the editor steps them, which release builds compile
    /// out.
    #[cfg(debug_assertions)]
    mod edited {
        use super::*;
        use crate::data::{BackgroundLayerRef, DeviceKind, DeviceTag, ProfileLayer, SpawnPosition};

        #[test]
        fn every_kind_of_device_keeps_all_its_values_through_a_round_trip() {
            let mut room: RoomConfig = yaml_serde::from_str(
                "
    room_id: 3
    size: { width_h: 24, height_h: 13.5 }
    player_spawn: { x_h: 2, y_h: 1 }
    platforms:
      - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
    devices:
      - { kind: laser, position_h: { x: 4, y: 1 }, length_h: 4.5, orientation: horizontal }
    enemy_spawns: []
    bonus: { x_h: 20, y_h: 1 }
    ",
            )
            .expect("a device with some of its values left out parses");
            assert!(matches!(
                room.devices.first().map(|device| &device.kind),
                Some(DeviceKind::Laser(laser))
                    if (laser.length_h - 4.5).abs() < f32::EPSILON
                        && (laser.on_s - 1.0).abs() < f32::EPSILON
            ));
            // Every kind, each value stepped off its default so a value the
            // writer drops cannot pass for one left at its default.
            for (index, tag) in DeviceTag::ALL.into_iter().enumerate() {
                let mut kind = DeviceKind::from(tag);
                for mut param in kind.params() {
                    param.value.step(1.0);
                }
                room.devices.push(DeviceConfig {
                    position_h: SpawnPosition {
                        x_h: index as f32,
                        y_h: 1.0,
                    },
                    kind,
                    // Mirrored, turned and faded, so a placement the
                    // writer drops cannot pass for one left as drawn.
                    placement: Placement {
                        mirrored: true,
                        rotation_deg: 15.0 * index as f32,
                        opacity: 0.5,
                    },
                });
            }
            let written = room.to_string();
            let read_back: RoomConfig =
                yaml_serde::from_str(&written).expect("the written room is valid YAML");
            assert_eq!(read_back, room, "{written}");
        }

        #[test]
        fn drifting_background_layers_keep_their_speed_and_a_still_one_is_left_out() {
            let mut room: RoomConfig = yaml_serde::from_str(
                "
    room_id: 0
    size: { width_h: 24, height_h: 13.5 }
    look:
      background_profiles: [city_blue_morning]
      layer_drift: { city_blue_morning/1: -0.05 }
    player_spawn: { x_h: 2, y_h: 1 }
    platforms:
      - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
    enemy_spawns: []
    bonus: { x_h: 20, y_h: 1 }
    ",
            )
            .expect("a drifting layer parses");
            let layer = |text: &str| text.parse::<BackgroundLayerRef>().expect("a layer");
            assert_eq!(
                room.look
                    .as_mut()
                    .expect("the Hub has a look")
                    .layer_drift("city_blue_morning", ProfileLayer::Scenery(0)),
                -0.05
            );
            // The first layer brought to a stop, the second set drifting.
            for _ in 0..5 {
                room.look
                    .as_mut()
                    .expect("the Hub has a look")
                    .drift_layer(layer("city_blue_morning/1"), 0.01);
            }
            room.look
                .as_mut()
                .expect("the Hub has a look")
                .drift_layer(layer("city_blue_morning/2"), 0.01);
            let written = room.to_string();
            assert!(
                written.contains("layer_drift: { city_blue_morning/2: 0.01 }"),
                "only the drifting layer is written: {written}"
            );
            let read_back: RoomConfig =
                yaml_serde::from_str(&written).expect("the written room is valid YAML");
            assert_eq!(read_back, room, "{written}");
        }

        #[test]
        fn faded_background_layers_keep_their_opacity_and_a_whole_one_is_left_out() {
            let mut room: RoomConfig = yaml_serde::from_str(
                "
    room_id: 0
    size: { width_h: 24, height_h: 13.5 }
    look:
      background_profiles: [city_blue_morning]
      layer_opacity: { city_blue_morning/sky: 0.4 }
    player_spawn: { x_h: 2, y_h: 1 }
    platforms:
      - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
    enemy_spawns: []
    bonus: { x_h: 20, y_h: 1 }
    ",
            )
            .expect("a faded sky parses");
            let layer = |text: &str| text.parse::<BackgroundLayerRef>().expect("a layer");
            assert_eq!(
                room.look
                    .as_mut()
                    .expect("the Hub has a look")
                    .layer_opacity("city_blue_morning", ProfileLayer::Sky),
                0.4
            );
            // Faded out a step, then the sky back in to whole.
            room.look
                .as_mut()
                .expect("the Hub has a look")
                .fade_layer(layer("city_blue_morning/2"), -0.1);
            for _ in 0..6 {
                room.look
                    .as_mut()
                    .expect("the Hub has a look")
                    .fade_layer(layer("city_blue_morning/sky"), 0.1);
            }
            let written = room.to_string();
            assert!(
                written.contains("layer_opacity: { city_blue_morning/2: 0.9 }"),
                "only the faded layer is written: {written}"
            );
            let read_back: RoomConfig =
                yaml_serde::from_str(&written).expect("the written room is valid YAML");
            assert_eq!(read_back, room);
        }
    }

    #[test]
    fn props_keep_their_spot_and_layer_through_a_round_trip() {
        let room: RoomConfig = yaml_serde::from_str(
            "
room_id: 3
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 2, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
props:
  - { prop: sci_fi_small_crate, position_h: { x: 6.5, y: 1 } }
  - { prop: sci_fi_ceiling_lamp, position_h: { x: 10, y: 8 }, layer: foreground }
  - { prop: sci_fi_crate_stack, position_h: { x: 14, y: 1 }, solid: false }
  - { prop: cage_lamp, position_h: { x: 18, y: 8 }, light: { brightness: 1.5, reach: 0.8 } }
enemy_spawns: []
bonus: { x_h: 20, y_h: 1 }
",
        )
        .expect("props parse");
        let written = room.to_string();
        assert!(
            !written.contains("layer: background"),
            "the default layer is left out: {written}"
        );
        assert_eq!(
            written.matches("solid:").count(),
            1,
            "only the prop that says whether it is solid writes it: {written}"
        );
        assert_eq!(
            written.matches("light:").count(),
            1,
            "only the lamp that differs from its kind writes its light: {written}"
        );
        let read_back: RoomConfig =
            yaml_serde::from_str(&written).expect("the written room is valid YAML");
        assert_eq!(read_back, room);
    }

    #[test]
    fn echo_spots_keep_their_place_through_a_round_trip_and_none_are_left_out() {
        let room: RoomConfig = yaml_serde::from_str(
            "
room_id: 0
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 2, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns: []
bonus: { x_h: 20, y_h: 1 }
echo_spots:
  - { x_h: 6.5, y_h: 1 }
  - { x_h: 11, y_h: 3.5 }
",
        )
        .expect("echo spots parse");
        assert_eq!(room.echo_spots.len(), 2);
        let written = room.to_string();
        let read_back: RoomConfig =
            yaml_serde::from_str(&written).expect("the written room is valid YAML");
        assert_eq!(read_back, room);
        let bare = RoomConfig {
            echo_spots: Vec::new(),
            ..room
        };
        assert!(
            !bare.to_string().contains("echo_spots"),
            "a room with no echo spots leaves the key out"
        );
    }

    #[test]
    fn an_enemy_keeps_the_way_it_faces_through_a_round_trip() {
        let room: RoomConfig = yaml_serde::from_str(
            "
room_id: 3
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 2, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns:
  - { slot: 1, position_h: { x: 10, y: 1 }, facing: right }
  - { slot: boss, position_h: { x: 14, y: 1 } }
  - { type_id: blade_unit, position_h: { x: 16, y: 1 } }
bonus: { x_h: 20, y_h: 1 }
",
        )
        .expect("a spawn facing right parses");
        let facings = room
            .enemy_spawns
            .iter()
            .map(|spawn| spawn.facing)
            .collect::<Vec<_>>();
        // An enemy watches the way the player walks in from unless the room
        // says otherwise.
        assert_eq!(facings, [Facing::Right, Facing::Left, Facing::Left]);
        let written = room.to_string();
        assert!(
            written.contains("facing: right"),
            "every spawn is written with the way it faces: {written}"
        );
        assert!(
            ["slot: 1", "slot: boss", "type_id: blade_unit"]
                .iter()
                .all(|who| written.contains(who)),
            "every spawn is written with who stands there: {written}"
        );
        let read_back: RoomConfig =
            yaml_serde::from_str(&written).expect("the written room is valid YAML");
        assert_eq!(read_back, room);
    }

    #[test]
    fn labels_that_yaml_would_misread_are_quoted() {
        assert_eq!(YamlText("hanging rock").to_string(), "hanging rock");
        assert_eq!(YamlText("Walkway: west").to_string(), "\"Walkway: west\"");
        assert_eq!(YamlText("no").to_string(), "\"no\"");
        assert_eq!(YamlText("say \"hi\"").to_string(), "\"say \\\"hi\\\"\"");
    }
}
