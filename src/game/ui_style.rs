//! The look shared by the bonus screen and every menu: dark cards with a
//! thin border, key badges, and a large centered title.

use super::*;
use bevy::{
    asset::AssetPath,
    image::{ImageLoaderSettings, ImageSampler},
    text::FontSize,
};

// The interface's palette. Panels are semi-transparent, so the scene behind
// them shows through; the crimson of the hero's threads marks the focus.
pub(super) const PANEL: Color = Color::srgba(0.051, 0.059, 0.09, 0.88);
/// A panel the focus stands on: the panel lifted a little.
pub(super) const PANEL_HIGHLIGHT: Color = Color::srgba(0.12, 0.13, 0.19, 0.94);
pub(super) const BORDER: Color = Color::srgb(0.361, 0.337, 0.502);
pub(super) const ACCENT: Color = Color::srgb(0.851, 0.22, 0.322);
pub(super) const TEXT: Color = Color::srgb(0.925, 0.922, 0.957);
/// Running text: descriptions, details.
pub(super) const TEXT_BODY: Color = Color::srgb(0.84, 0.86, 0.92);
/// What the focus is not on, section headers, hints.
pub(super) const TEXT_MUTED: Color = Color::srgb(0.541, 0.518, 0.659);
/// A list's words while the focus is elsewhere: dimmed, yet clear of
/// whatever the scene behind holds.
pub(super) const TEXT_DIM: Color = Color::srgb(0.72, 0.7, 0.82);

/// The shadow under words laid straight over the scene, with no panel of
/// their own.
pub(super) fn text_shadow() -> TextShadow {
    TextShadow {
        offset: Vec2::splat(2.0),
        color: Color::srgba(0.0, 0.0, 0.0, 0.75),
    }
}
pub(super) const DANGER: Color = Color::srgb(1.0, 0.302, 0.369);
pub(super) const KEY_BACKGROUND: Color = Color::srgba(1.0, 1.0, 1.0, 0.1);
/// How strongly a button's own edge colour shows while the focus is elsewhere.
pub(super) const DIMMED_EDGE_ALPHA: f32 = 0.45;

// The type scale (the game's name on the main menu stands apart, larger), in pixels at the interface's reference height (`UiScale`
// does the rest). Eirian (`FontRole::Display`) is always uppercase; Space
// Mono is sentence case, and bold for numbers.
/// A screen's heading.
pub(super) const TITLE_PX: f32 = 36.0;
/// Menu items, the names of bonuses and wares.
pub(super) const HEADING_PX: f32 = 26.0;
/// Descriptions and figures.
pub(super) const BODY_PX: f32 = 18.0;
/// Section headers, tags, hints.
pub(super) const CAPTION_PX: f32 = 15.0;

/// The frame of every panel the interface reads from (`art/ui/`), nine-sliced
/// around its fill: `PANEL_FRAME_BORDER_PX` image pixels of frame, drawn
/// `PANEL_FRAME_SCALE` times larger. The focus variant is lit, in greys the
/// game tints.
const PANEL_FRAME_IMAGE: &str = "ui/panel_frame.png";
const PANEL_FRAME_FOCUS_IMAGE: &str = "ui/panel_frame_focus.png";
/// How bright a lit frame's tint stands while the focus is elsewhere.
pub(super) const DIMMED_FRAME: f32 = 0.5;
const PANEL_FRAME_BORDER_PX: f32 = 3.0;
const PANEL_FRAME_SCALE: f32 = 2.0;

/// Scales the whole interface (`UiScale`) to the height of the letterboxed
/// view, along `window.ui_scale`, so the HUD and the menus neither crowd a
/// small window nor shrink to nothing on a large one. A game with no view
/// (headless) keeps the scale it was laid out at.
pub(super) fn fit_the_interface(
    data: Res<GameData>,
    cameras: Query<&Camera, With<ScreenCamera>>,
    mut scale: ResMut<UiScale>,
) {
    let Some(height_px) = cameras
        .iter()
        .find_map(|camera| camera.logical_viewport_size())
        .map(|size| size.y)
    else {
        return;
    };
    let fitted = data.gameplay.window.ui_scale.for_height(height_px);
    if (scale.0 - fitted).abs() > 1e-3 {
        scale.0 = fitted;
    }
}

/// The ring drawn a little outside the edge of the button or box the focus
/// stands on, in its edge's colour, so the focus reads at a glance; every
/// other button wears it in `Color::NONE`.
pub(super) fn focus_ring(color: Color) -> Outline {
    Outline::new(px(2), px(4), color)
}

/// A full-screen layer that centers its content above the game.
pub(super) fn overlay_root() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        GlobalZIndex(1),
        Visibility::Hidden,
        Pickable::IGNORE,
    )
}

/// The screen's heading, centered above its cards.
pub(super) fn title(text: impl Into<String>) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font_size: FontSize::Px(TITLE_PX),
            ..default()
        },
        TextLayout::justify(Justify::Center),
        TextColor(TEXT),
        FontRole::Display,
        // The main menu's title stands over moving water, which is bright
        // where its web of light crosses.
        TextShadow {
            offset: Vec2::splat(2.0),
            color: Color::srgba(0.0, 0.0, 0.0, 0.7),
        },
        Node {
            margin: UiRect::bottom(px(8)),
            ..default()
        },
    )
}

/// A bordered box holding a key name. It is at least `size` square and
/// widens for long names such as `ESCAPE`.
pub(super) fn key_badge(size: f32) -> impl Bundle {
    (
        Node {
            min_width: px(size),
            height: px(size),
            flex_shrink: 0.0,
            padding: UiRect::horizontal(px(8)),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(6)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(KEY_BACKGROUND),
        BorderColor::all(BORDER),
        Pickable::IGNORE,
    )
}

/// Loads a pixel-art image (drawn in Typst, see `art/ui/`) so it stays crisp
/// at whatever size it is drawn.
pub(super) fn load_pixel_art(
    asset_server: &AssetServer,
    path: impl Into<AssetPath<'static>>,
) -> Handle<Image> {
    asset_server
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            settings.sampler = ImageSampler::nearest();
        })
        .load(path)
}

/// The two looks of the panel frame, loaded once.
#[derive(Resource)]
pub(super) struct PanelFrames {
    plain: Handle<Image>,
    focus: Handle<Image>,
}

impl PanelFrames {
    /// The frame image, sliced, for a panel the focus is or is not on. The
    /// focus frame is drawn in greys, to be tinted (`ImageNode::color`).
    pub(super) fn image(&self, focused: bool) -> ImageNode {
        ImageNode::new(if focused {
            self.focus.clone()
        } else {
            self.plain.clone()
        })
        .with_mode(NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(PANEL_FRAME_BORDER_PX),
            max_corner_scale: PANEL_FRAME_SCALE,
            ..default()
        }))
    }

    /// The frame, as the first child of a `panel_node`: a UI image is drawn
    /// inside its node's padding, so the frame is a node of its own,
    /// stretched over its panel's whole box behind what the panel holds.
    pub(super) fn frame(&self, focused: bool) -> impl Bundle {
        (
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                ..default()
            },
            self.image(focused),
            Pickable::IGNORE,
        )
    }
}

pub(super) fn load_panel_frames(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(PanelFrames {
        plain: load_pixel_art(&asset_server, PANEL_FRAME_IMAGE),
        focus: load_pixel_art(&asset_server, PANEL_FRAME_FOCUS_IMAGE),
    });
}

/// A framed panel's node: its padding clears the frame
/// (`PanelFrames::frame`, its first child).
pub(super) fn panel_node(node: Node) -> Node {
    let inset = px(PANEL_FRAME_BORDER_PX * PANEL_FRAME_SCALE + 18.0);
    Node {
        padding: UiRect::all(inset),
        ..node
    }
}

/// A text in the default face (Space Mono Bold); a `FontRole` beside it
/// picks another.
pub(super) fn label(content: impl Into<String>, font_px: f32, color: Color) -> impl Bundle {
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
