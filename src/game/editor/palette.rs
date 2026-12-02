//! The fill palette: a swatch for every colorway, then every surface
//! material, every prop and every device, drawn in the current colorway,
//! then a color picker (a field to type any hex code into, and a hue strip
//! over a grid of shades mixed from it). Clicking a material or a color
//! paints the selected platforms and decorations and becomes the fill new
//! ones use; clicking a prop turns the selected props into it and makes it
//! the one O adds; clicking a colorway redraws the selection in it and
//! makes it the one new items take. With nothing selected,
//! a color paints the room's background instead: the one the inspector
//! stands on, else Background 1.

use super::*;
use crate::data::{Backdrop, ColorwayId, DeviceTag, HexColor, MaterialId, PropId, PropSprite};
use bevy::{text::LineHeight, ui::RelativeCursorPosition};

const SWATCH_PX: f32 = 26.0;
const SWATCH_GAP_PX: f32 = 4.0;
/// The height of a line of the caption naming the hovered (or current) fill.
const CAPTION_LINE_PX: f32 = 16.0;
const COLUMNS: usize = 9;
/// Props and devices are pictures rather than patterns, so they get bigger
/// swatches; there are many, so not much bigger.
const PROP_SWATCH_PX: f32 = 29.0;
const PROP_COLUMNS: usize = 8;
/// The color picker's swatches, in a denser grid than the materials.
const COLOR_SWATCH_PX: f32 = 18.0;
const HUES: usize = 12;
/// Saturation steps across the shade grid, left (grey) to right (pure).
const SATURATIONS: usize = 12;
/// Brightness of each row of shades, dark to light.
const LIGHTNESSES: [f32; 4] = [0.16, 0.34, 0.54, 0.78];
const SWATCH_BORDER: Color = Color::srgba(1.0, 1.0, 1.0, 0.12);
const CURRENT_BORDER: Color = Color::srgb(1.0, 0.9, 0.2);
const HOVER_BORDER: Color = Color::WHITE;

/// The palette panel (an `EditorBlocker`, so clicks over it never reach the room).
#[derive(Component)]
pub(super) struct PalettePanel;

#[derive(Component)]
pub(super) enum PaletteSwatch {
    /// A colorway of `surfaces/colorways.yaml`, or none: the art's own colors.
    Colorway(Option<ColorwayId>),
    Material(MaterialId),
    /// A prop's sprite, as big as the swatch allows.
    Prop(PropId),
    /// A kind of device: clicking it makes it what T adds.
    Device(DeviceTag),
}

/// The image a material, prop or device swatch shows, by its path: redrawn
/// in the current colorway.
#[derive(Component)]
pub(super) struct SwatchArt(String);

/// A hue of the color picker, in degrees: clicking it mixes the shade grid
/// from that hue without painting anything.
#[derive(Component)]
pub(super) struct HueSwatch(f32);

/// Every shade swatch, with what the picked hue repaints each frame.
type Shades<'world, 'state> = Query<
    'world,
    'state,
    (
        &'static RelativeCursorPosition,
        &'static ShadeSwatch,
        &'static mut BorderColor,
        &'static mut BackgroundColor,
    ),
    (Without<PaletteSwatch>, Without<HueSwatch>),
>;

/// One shade of the picked hue.
#[derive(Component)]
pub(super) struct ShadeSwatch {
    saturation: f32,
    lightness: f32,
}

impl ShadeSwatch {
    fn color(&self, hue: f32) -> Color {
        Color::hsl(hue, self.saturation, self.lightness)
    }
}

/// The line naming the hovered (or current) fill.
#[derive(Component)]
pub(super) struct PaletteCaption;

/// The field a hex code is typed into: clicking it opens the inspector's
/// Fill row (or background row) for typing, which Enter keeps.
#[derive(Component)]
pub(super) struct HexField;

/// The palette panel and its hex field, told apart by `Has<HexField>`.
type PanelParts<'world, 'state> = Query<
    'world,
    'state,
    (&'static RelativeCursorPosition, Has<HexField>),
    Or<(With<PalettePanel>, With<HexField>)>,
>;

/// The text of the hex field: the current color, or what is being typed.
#[derive(Component)]
pub(super) struct HexFieldText;

impl RoomEditor {
    /// The colorway the palette shows the art in: the selected item's, else
    /// the one new items take.
    fn current_colorway<'a>(&'a self, room: Option<&'a RoomConfig>) -> Option<&'a ColorwayId> {
        match room.and_then(|room| self.primary().and_then(|item| item.placement(room))) {
            Some(placement) => placement.colorway.as_ref(),
            None => self.colorway.as_ref(),
        }
    }

    /// The background the palette paints while nothing is selected: the one
    /// the inspector stands on, else Background 1. `None` while something is
    /// selected, which the palette paints instead.
    fn painted_background(&self) -> Option<Field> {
        self.selected
            .is_empty()
            .then(|| match self.fields().get(self.field) {
                Some(Field::BackgroundOver) => Field::BackgroundOver,
                _ => Field::Background,
            })
    }
}

pub(super) fn spawn_palette(
    commands: &mut Commands,
    data: &GameData,
    asset_server: &AssetServer,
    parent: Entity,
) {
    let width = COLUMNS as f32 * (SWATCH_PX + SWATCH_GAP_PX);
    let grid = |columns: usize, swatch_px: f32| Node {
        width: px(width),
        max_width: px(columns as f32 * (swatch_px + SWATCH_GAP_PX)),
        flex_direction: FlexDirection::Row,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(SWATCH_GAP_PX),
        row_gap: px(SWATCH_GAP_PX),
        ..default()
    };
    let cell = |swatch_px: f32| Node {
        width: px(swatch_px),
        height: px(swatch_px),
        border: UiRect::all(px(2)),
        border_radius: BorderRadius::all(px(4)),
        ..default()
    };
    commands
        .spawn((ui::card(10.0), PalettePanel, ChildOf(parent)))
        .with_children(|panel| {
            // Always two lines tall, whatever it names, so the swatches under
            // it never move as the pointer passes over them; a name longer
            // than that is cut.
            panel.spawn((
                Text::new(""),
                ui::font(ui::SMALL_PX + 1.0),
                LineHeight::Px(CAPTION_LINE_PX),
                TextColor(ui::TEXT),
                Node {
                    width: px(width),
                    height: px(2.0 * CAPTION_LINE_PX),
                    overflow: Overflow::clip(),
                    ..default()
                },
                PaletteCaption,
            ));
            panel.spawn(ui::heading("Colorway"));
            panel.spawn(grid(COLUMNS, SWATCH_PX)).with_children(|grid| {
                let colorways = data
                    .colorways
                    .colorways
                    .iter()
                    .map(|(id, colorway)| (Some(id.clone()), Color::from(colorway.swatch)));
                // The art's own colors first, as the pack's green trim.
                for (colorway, color) in
                    std::iter::once((None, Color::srgb(0.18, 0.5, 0.31))).chain(colorways)
                {
                    grid.spawn((
                        cell(SWATCH_PX),
                        BorderColor::all(SWATCH_BORDER),
                        BackgroundColor(color),
                        RelativeCursorPosition::default(),
                        PaletteSwatch::Colorway(colorway),
                    ));
                }
            });
            panel.spawn(ui::heading("Materials"));
            panel.spawn(grid(COLUMNS, SWATCH_PX)).with_children(|grid| {
                for (id, material) in &data.surfaces.materials {
                    grid.spawn((
                        cell(SWATCH_PX),
                        BorderColor::all(SWATCH_BORDER),
                        ImageNode::new(room_art::load_texture(asset_server, &material.texture)),
                        SwatchArt(material.texture.clone()),
                        RelativeCursorPosition::default(),
                        PaletteSwatch::Material(id.clone()),
                    ));
                }
            });
            panel.spawn(ui::heading("Props (O adds)"));
            panel
                .spawn(grid(PROP_COLUMNS, PROP_SWATCH_PX))
                .with_children(|grid| {
                    for (id, prop) in &data.props.props {
                        // The sprite at its own proportions.
                        let [width_px, height_px] = prop.size_px.map(|side| side as f32);
                        let inner = PROP_SWATCH_PX - 6.0;
                        let scale = (inner / width_px).min(inner / height_px);
                        grid.spawn((
                            Node {
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..cell(PROP_SWATCH_PX)
                            },
                            BorderColor::all(SWATCH_BORDER),
                            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.35)),
                            RelativeCursorPosition::default(),
                            PaletteSwatch::Prop(id.clone()),
                        ))
                        // An animated prop shows its first frame.
                        .with_child((
                            Node {
                                width: px(width_px * scale),
                                height: px(height_px * scale),
                                ..default()
                            },
                            ImageNode {
                                rect: Some(Rect::new(0.0, 0.0, width_px, height_px)),
                                ..ImageNode::new(room_art::load_texture(asset_server, &prop.sprite))
                            },
                            SwatchArt(prop.sprite.clone()),
                        ));
                    }
                });
            panel.spawn(ui::heading("Devices (T adds)"));
            panel
                .spawn(grid(PROP_COLUMNS, PROP_SWATCH_PX))
                .with_children(|grid| {
                    for tag in DeviceTag::ALL {
                        // The first frame of its first look.
                        let Some(kind) = data.devices.kinds.get(&tag) else {
                            continue;
                        };
                        let Some(sheet) = kind.sheets.values().next() else {
                            continue;
                        };
                        let [width_px, height_px] = sheet
                            .frame_px
                            .unwrap_or(kind.frame_px)
                            .map(|side| side as f32);
                        let inner = PROP_SWATCH_PX - 6.0;
                        let scale = (inner / width_px).min(inner / height_px);
                        grid.spawn((
                            Node {
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..cell(PROP_SWATCH_PX)
                            },
                            BorderColor::all(SWATCH_BORDER),
                            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.35)),
                            RelativeCursorPosition::default(),
                            PaletteSwatch::Device(tag),
                        ))
                        .with_child((
                            Node {
                                width: px(width_px * scale),
                                height: px(height_px * scale),
                                ..default()
                            },
                            ImageNode {
                                rect: Some(Rect::new(0.0, 0.0, width_px, height_px)),
                                ..ImageNode::new(room_art::load_texture(asset_server, &sheet.sheet))
                            },
                            SwatchArt(sheet.sheet.clone()),
                        ));
                    }
                });
            panel.spawn(ui::heading("Color"));
            panel
                .spawn((
                    Node {
                        width: px(width),
                        padding: UiRect::axes(px(8), px(5)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(5)),
                        ..default()
                    },
                    BorderColor::all(HOVER_BORDER.with_alpha(0.25)),
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
                    RelativeCursorPosition::default(),
                    HexField,
                ))
                .with_children(|field| {
                    field.spawn((
                        Text::new(""),
                        ui::font(ui::SMALL_PX + 1.0),
                        TextColor(ui::TEXT),
                        HexFieldText,
                    ));
                });
            panel
                .spawn(grid(HUES, COLOR_SWATCH_PX))
                .with_children(|strip| {
                    for index in 0..HUES {
                        let hue = index as f32 / HUES as f32 * 360.0;
                        strip.spawn((
                            cell(COLOR_SWATCH_PX),
                            BorderColor::all(SWATCH_BORDER),
                            BackgroundColor(Color::hsl(hue, 0.75, 0.5)),
                            RelativeCursorPosition::default(),
                            HueSwatch(hue),
                        ));
                    }
                });
            panel
                .spawn(grid(SATURATIONS, COLOR_SWATCH_PX))
                .with_children(|shades| {
                    for lightness in LIGHTNESSES {
                        for column in 0..SATURATIONS {
                            let shade = ShadeSwatch {
                                saturation: column as f32 / (SATURATIONS - 1) as f32,
                                lightness,
                            };
                            shades.spawn((
                                cell(COLOR_SWATCH_PX),
                                BorderColor::all(SWATCH_BORDER),
                                BackgroundColor(shade.color(0.0)),
                                RelativeCursorPosition::default(),
                                shade,
                            ));
                        }
                    }
                });
        });
}

/// Paints the selection with a clicked material or shade and remembers it for
/// new blocks; a clicked hue only remixes the shades.
pub(super) fn handle_palette(
    mouse: Res<ButtonInput<MouseButton>>,
    mut editor: ResMut<RoomEditor>,
    mut data: ResMut<GameData>,
    panels: PanelParts,
    swatches: Query<(&RelativeCursorPosition, &PaletteSwatch)>,
    hues: Query<(&RelativeCursorPosition, &HueSwatch)>,
    shades: Query<(&RelativeCursorPosition, &ShadeSwatch)>,
) {
    let over_palette = panels
        .iter()
        .any(|(cursor, is_field)| !is_field && cursor.cursor_over());
    if !mouse.just_pressed(MouseButton::Left) || editor.playtest_row.is_some() {
        return;
    }
    if panels
        .iter()
        .any(|(cursor, is_field)| is_field && cursor.cursor_over())
    {
        // Typing goes through the inspector row it changes, so Enter keeps
        // it and Escape drops it there as anywhere.
        let target = editor.painted_background().unwrap_or(Field::Fill);
        if let Some(row) = editor.fields().iter().position(|field| *field == target) {
            editor.field = row;
            editor.text_entry = Some(String::from("#"));
        }
        return;
    }
    if !over_palette {
        return;
    }
    editor.text_entry = None;
    if let Some((_, HueSwatch(hue))) = hues.iter().find(|(cursor, _)| cursor.cursor_over()) {
        editor.hue = *hue;
        return;
    }
    let swatch = swatches
        .iter()
        .find(|(cursor, _)| cursor.cursor_over())
        .map(|(_, swatch)| swatch);
    if let Some(PaletteSwatch::Device(tag)) = swatch {
        editor.device = *tag;
        return;
    }
    if let Some(PaletteSwatch::Colorway(colorway)) = swatch {
        let selection = editor.selected.clone();
        editor.edit(&mut data, |room| {
            for item in &selection {
                if let Some(placement) = item.placement_mut(room) {
                    placement.colorway.clone_from(colorway);
                }
            }
        });
        editor.colorway.clone_from(colorway);
        return;
    }
    if let Some(PaletteSwatch::Prop(prop)) = swatch {
        let selection = editor.selected.clone();
        if selection
            .iter()
            .any(|item| matches!(item, EditorItem::Prop(_)))
        {
            editor.edit(&mut data, |room| {
                for item in &selection {
                    if let EditorItem::Prop(index) = item
                        && let Some(placed) = room.props.get_mut(*index)
                    {
                        placed.prop = prop.clone();
                    }
                }
            });
        }
        editor.prop = Some(prop.clone());
        return;
    }
    let picked = match swatch {
        Some(PaletteSwatch::Material(material)) => Some(Fill::Material(material.clone())),
        _ => None,
    }
    .or_else(|| {
        let hue = editor.hue;
        shades
            .iter()
            .find(|(cursor, _)| cursor.cursor_over())
            .map(|(_, shade)| Fill::Color(HexColor::from(shade.color(hue))))
    });
    let Some(fill) = picked else {
        return;
    };
    if let Some(field) = editor.painted_background() {
        if let Fill::Color(color) = fill {
            editor.edit(&mut data, |room| {
                field.set_backdrop(room, Some(Backdrop::Color(color)));
            });
        }
        return;
    }
    let selection = editor.selected.clone();
    editor.edit(&mut data, |room| {
        for item in &selection {
            item.set_fill(room, &fill);
        }
    });
    editor.fill = Some(fill);
}

/// Mixes the shade grid from the picked hue, outlines the current fill's
/// swatch and the hovered one, and names the hovered fill (or the current
/// one) above the grids.
pub(super) fn refresh_palette(
    editor: Res<RoomEditor>,
    data: Res<GameData>,
    mut swatches: Query<(&RelativeCursorPosition, &PaletteSwatch, &mut BorderColor)>,
    mut hues: Query<
        (&RelativeCursorPosition, &HueSwatch, &mut BorderColor),
        Without<PaletteSwatch>,
    >,
    mut shades: Shades,
    mut caption: Query<&mut Text, With<PaletteCaption>>,
    mut hex_text: Query<&mut Text, (With<HexFieldText>, Without<PaletteCaption>)>,
) {
    let room = data.rooms.get(&editor.room_id);
    let background = editor.painted_background();
    let current = match background {
        Some(field) => room
            .and_then(|room| {
                room.background_profiles
                    .get(usize::from(field == Field::BackgroundOver))
            })
            .and_then(|backdrop| match backdrop {
                Backdrop::Color(color) => Some(Fill::Color(*color)),
                Backdrop::Profile(_) => None,
            }),
        None => room
            .and_then(|room| editor.primary().and_then(|item| item.fill(room)))
            .or(editor.fill.as_ref())
            .cloned(),
    };
    let current = current.as_ref();
    let mut hovered = None;
    let border = |cursor: &RelativeCursorPosition, is_current: bool| {
        if cursor.cursor_over() {
            HOVER_BORDER
        } else if is_current {
            CURRENT_BORDER
        } else {
            SWATCH_BORDER
        }
    };
    // The selected prop, else the one O adds next.
    let current_prop = room
        .and_then(|room| match editor.primary() {
            Some(EditorItem::Prop(index)) => room.props.get(index).map(|placed| &placed.prop),
            _ => None,
        })
        .or(editor.prop.as_ref());
    let current_colorway = editor.current_colorway(room);
    for (cursor, swatch, mut outline) in &mut swatches {
        let (name, is_current) = match swatch {
            PaletteSwatch::Colorway(colorway) => (
                colorway.as_ref().map_or_else(
                    || String::from("colorway: none (the art's own colors)"),
                    |colorway| format!("colorway: {colorway}"),
                ),
                colorway.as_ref() == current_colorway,
            ),
            PaletteSwatch::Material(material) => (
                material.to_string(),
                matches!(current, Some(Fill::Material(picked)) if picked == material),
            ),
            PaletteSwatch::Prop(prop) => {
                let sprite = data.props.props.get(prop);
                let kind = if sprite.is_some_and(|sprite| sprite.silhouette) {
                    "silhouette, in front, sliding past"
                } else if sprite.is_some_and(PropSprite::solid_by_default) {
                    "solid"
                } else {
                    "scenery"
                };
                (format!("{prop}  ({kind})"), current_prop == Some(prop))
            }
            PaletteSwatch::Device(tag) => (format!("device: {tag}"), editor.device == *tag),
        };
        if cursor.cursor_over() {
            hovered = Some(name);
        }
        *outline = BorderColor::all(border(cursor, is_current));
    }
    for (cursor, HueSwatch(hue), mut outline) in &mut hues {
        let is_current = (*hue - editor.hue).abs() < f32::EPSILON;
        *outline = BorderColor::all(border(cursor, is_current));
    }
    for (cursor, shade, mut outline, mut background) in &mut shades {
        let color = HexColor::from(shade.color(editor.hue));
        if cursor.cursor_over() {
            hovered = Some(color.to_string());
        }
        let is_current = matches!(current, Some(Fill::Color(picked)) if *picked == color);
        *outline = BorderColor::all(border(cursor, is_current));
        background.0 = Color::from(color);
    }
    let name = hovered
        .or_else(|| current.map(ToString::to_string))
        .unwrap_or_else(|| String::from("-"));
    let target = background.map_or("Fill", Field::name).to_uppercase();
    let line = format!("{target}  {name}");
    for mut text in &mut caption {
        if text.0 != line {
            text.0.clone_from(&line);
        }
    }
    let typing = editor
        .text_entry
        .as_ref()
        .filter(|_| editor.fields().get(editor.field) == Some(&background.unwrap_or(Field::Fill)));
    let hex = match (typing, current) {
        (Some(text), _) => format!("HEX  {text}_   Enter keeps, Esc cancels"),
        (None, Some(Fill::Color(color))) => format!("HEX  {color}   click to type"),
        (None, _) => String::from("HEX  click to type a code"),
    };
    for mut text in &mut hex_text {
        if text.0 != hex {
            text.0.clone_from(&hex);
        }
    }
}

/// Redraws the swatches of materials, props and devices in the current
/// colorway once it changes.
pub(super) fn recolor_swatch_art(
    editor: Res<RoomEditor>,
    data: Res<GameData>,
    colorways: Res<ColorwayImages>,
    asset_server: Res<AssetServer>,
    mut shown: Local<Option<Option<ColorwayId>>>,
    mut art: Query<(&SwatchArt, &mut ImageNode)>,
) {
    let current = editor
        .current_colorway(data.rooms.get(&editor.room_id))
        .cloned();
    if shown.as_ref() == Some(&current) {
        return;
    }
    for (SwatchArt(path), mut image) in &mut art {
        image.image = colorways.texture(&asset_server, path, current.as_ref());
    }
    *shown = Some(current);
}

/// Shows the palette while it has something to paint: the room's background
/// with nothing selected, or a selection holding a platform, a decoration, a
/// prop or a device.
pub(super) fn show_palette(
    editor: Res<RoomEditor>,
    mut panels: Query<&mut Node, With<PalettePanel>>,
) {
    let paints = editor.selected.is_empty()
        || editor.selected.iter().any(|item| {
            matches!(
                item,
                EditorItem::Platform(_)
                    | EditorItem::Decoration(_)
                    | EditorItem::Prop(_)
                    | EditorItem::Device(..)
            )
        });
    let display = if paints { Display::Flex } else { Display::None };
    for mut node in &mut panels {
        if node.display != display {
            node.display = display;
        }
    }
}
