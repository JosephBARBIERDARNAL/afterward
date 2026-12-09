//! The interface's motion: pieces fading and sliding in as they are laid out,
//! and a whole subtree faded by one [`UiOpacity`]. Everything here runs on
//! real time, so it moves the same while the game is paused, and none of it
//! holds input back: a press acts at once, whatever is still easing.

use super::*;

/// How long a piece takes to come in.
pub(super) const APPEAR_S: f32 = 0.16;
/// The beat between one row coming in and the next.
pub(super) const APPEAR_STAGGER_S: f32 = 0.03;
/// Rows past this many come in with the last of them.
const APPEAR_STAGGERED_ROWS: usize = 5;
/// How far a list's rows slide in from.
pub(super) const LIST_SLIDE_PX: f32 = 8.0;
/// How far a page slides in from as a menu goes a level deeper (from the
/// right) or back out (from the left).
pub(super) const PAGE_SLIDE_PX: f32 = 24.0;
/// How long the focus takes to settle on a button, or leave it.
pub(super) const FOCUS_S: f32 = 0.09;

pub(super) fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Fades the node and everything inside it: their colours are drawn at this
/// share of their own alpha, and given back untouched every frame.
#[derive(Component, Clone, Copy)]
pub(super) struct UiOpacity(pub(super) f32);

/// Comes in from `from` (in pixels), fading up, `delay_s` after it is spawned.
#[derive(Component)]
#[require(UiTransform)]
pub(super) struct Appear {
    from: Vec2,
    delay_s: f32,
    elapsed_s: f32,
}

impl Appear {
    pub(super) fn from(from: Vec2) -> Self {
        Self {
            from,
            delay_s: 0.0,
            elapsed_s: 0.0,
        }
    }

    /// The `index`th row of a list: a beat after the one above.
    pub(super) fn row(from: Vec2, index: usize) -> Self {
        Self {
            delay_s: APPEAR_STAGGER_S * index.min(APPEAR_STAGGERED_ROWS) as f32,
            ..Self::from(from)
        }
    }
}

pub(super) fn animate_appearing(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut pieces: Query<(Entity, &mut Appear, &mut UiTransform)>,
) {
    for (entity, mut appear, mut transform) in &mut pieces {
        appear.elapsed_s += time.delta_secs();
        let shown = ease_out_cubic((appear.elapsed_s - appear.delay_s) / APPEAR_S);
        let offset = appear.from * (1.0 - shown);
        transform.translation = Val2::px(offset.x, offset.y);
        if shown >= 1.0 {
            commands.entity(entity).remove::<(Appear, UiOpacity)>();
        } else {
            commands.entity(entity).insert(UiOpacity(shown));
        }
    }
}

/// The colours a faded piece had before its fade was laid on, given back at
/// the start of the next frame so whatever dresses it sees its own colours.
#[derive(Component)]
pub(super) struct FadedColors {
    background: Option<Color>,
    border: Option<BorderColor>,
    text: Option<Color>,
    image: Option<Color>,
    outline: Option<Color>,
    shadow: Option<Color>,
}

type Colored = (
    Option<&'static mut BackgroundColor>,
    Option<&'static mut BorderColor>,
    Option<&'static mut TextColor>,
    Option<&'static mut ImageNode>,
    Option<&'static mut Outline>,
    Option<&'static mut TextShadow>,
);

pub(super) fn restore_faded_colors(
    mut commands: Commands,
    mut pieces: Query<(Entity, &FadedColors, Colored)>,
) {
    for (entity, faded, (background, border, text, image, outline, shadow)) in &mut pieces {
        if let (Some(mut color), Some(was)) = (background, faded.background) {
            color.0 = was;
        }
        if let (Some(mut color), Some(was)) = (border, faded.border) {
            *color = was;
        }
        if let (Some(mut color), Some(was)) = (text, faded.text) {
            color.0 = was;
        }
        if let (Some(mut node), Some(was)) = (image, faded.image) {
            node.color = was;
        }
        if let (Some(mut node), Some(was)) = (outline, faded.outline) {
            node.color = was;
        }
        if let (Some(mut node), Some(was)) = (shadow, faded.shadow) {
            node.color = was;
        }
        commands.entity(entity).remove::<FadedColors>();
    }
}

pub(super) fn apply_ui_opacity(
    mut commands: Commands,
    roots: Query<(Entity, &UiOpacity)>,
    children: Query<&Children>,
    mut pieces: Query<Colored, Without<FadedColors>>,
) {
    let fade = |color: Color, by: f32| color.with_alpha(color.alpha() * by);
    // A piece inside several fading nodes is faded once, by them all.
    let mut shares = bevy::platform::collections::HashMap::<Entity, f32>::default();
    for (root, opacity) in &roots {
        let by = opacity.0.clamp(0.0, 1.0);
        if by >= 1.0 {
            continue;
        }
        for entity in std::iter::once(root).chain(children.iter_descendants(root)) {
            *shares.entry(entity).or_insert(1.0) *= by;
        }
    }
    for (entity, by) in shares {
        {
            let Ok((background, border, text, image, outline, shadow)) = pieces.get_mut(entity)
            else {
                continue;
            };
            let mut faded = FadedColors {
                background: None,
                border: None,
                text: None,
                image: None,
                outline: None,
                shadow: None,
            };
            if let Some(mut color) = background {
                faded.background = Some(color.0);
                color.0 = fade(color.0, by);
            }
            if let Some(mut color) = border {
                faded.border = Some(*color);
                *color = BorderColor {
                    top: fade(color.top, by),
                    right: fade(color.right, by),
                    bottom: fade(color.bottom, by),
                    left: fade(color.left, by),
                };
            }
            if let Some(mut color) = text {
                faded.text = Some(color.0);
                color.0 = fade(color.0, by);
            }
            if let Some(mut node) = image {
                faded.image = Some(node.color);
                node.color = fade(node.color, by);
            }
            if let Some(mut node) = outline {
                faded.outline = Some(node.color);
                node.color = fade(node.color, by);
            }
            if let Some(mut node) = shadow {
                faded.shadow = Some(node.color);
                node.color = fade(node.color, by);
            }
            commands.entity(entity).insert(faded);
        }
    }
}

/// How far the focus has settled on a button: 0 away, 1 on it. Whatever
/// dresses the button reads this rather than whether it is lit, so the
/// focus eases from one button to the next.
#[derive(Component, Default, Clone, Copy)]
pub(super) struct FocusBlend(pub(super) f32);

impl FocusBlend {
    /// Moves a frame's worth towards `lit`.
    pub(super) fn ease(&mut self, lit: bool, delta_s: f32) {
        let step = delta_s / FOCUS_S;
        self.0 = if lit {
            (self.0 + step).min(1.0)
        } else {
            (self.0 - step).max(0.0)
        };
    }

    /// The blend eased out, for drawing.
    pub(super) fn shown(self) -> f32 {
        1.0 - (1.0 - self.0).powi(2)
    }
}

/// `from` and `to` mixed by `by`.
pub(super) fn mix(from: Color, to: Color, by: f32) -> Color {
    from.mix(&to, by.clamp(0.0, 1.0))
}
