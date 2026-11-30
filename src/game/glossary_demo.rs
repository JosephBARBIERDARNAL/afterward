//! The little scene a glossary box plays above a term's definition (`demo:`
//! of a term in `config/bonuses.yaml`): sprite sheets the game already plays,
//! laid in a panel as UI images, each shown for a stretch of a loop and
//! stepped through its frames here, on the real clock, so a paused run still
//! plays them.

use super::*;
use crate::data::GlossaryDemo;

/// The panel's size, in the pixels of the 720 px layout: as wide as the
/// inside of a glossary box.
const WIDTH_PX: f32 = 270.0;
const HEIGHT_PX: f32 = 96.0;
/// How far above the panel's bottom its floor runs.
const FLOOR_PX: f32 = 14.0;
const BACKGROUND: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);
const FLOOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.12);

/// A layer of a demo, with everything `play_demos` needs to step it.
#[derive(Component)]
pub(super) struct DemoSprite {
    frames: usize,
    fps: f32,
    once: bool,
    held: Option<usize>,
    loop_s: f32,
    from_s: f32,
    for_s: f32,
    /// Where the middle of its bottom edge stands as its stretch begins, from
    /// the middle of the floor, up being positive.
    at: Vec2,
    moves: Vec2,
    size: Vec2,
    /// The real clock when the panel was laid, which the loop counts from.
    started_s: f32,
}

/// Lays the panel of `demo` in `card`, its layers hidden until
/// `play_demos` brings each on.
pub(super) fn spawn_demo(
    card: &mut ChildSpawnerCommands,
    demo: &GlossaryDemo,
    sheets: &SpriteSheets,
    started_s: f32,
) {
    card.spawn((
        Node {
            width: px(WIDTH_PX),
            height: px(HEIGHT_PX),
            margin: UiRect::bottom(px(6)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(BACKGROUND),
        Pickable::IGNORE,
    ))
    .with_children(|panel| {
        panel.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                bottom: px(FLOOR_PX - 1.0),
                height: px(1),
                ..default()
            },
            BackgroundColor(FLOOR),
            Pickable::IGNORE,
        ));
        for layer in &demo.layers {
            let Some(sheet) = sheets.0.get(&layer.sheet) else {
                continue;
            };
            let size = sheet.frame_size * layer.scale.unwrap_or(demo.scale);
            panel.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: px(size.x),
                    height: px(size.y),
                    ..default()
                },
                ImageNode {
                    image: sheet.image.clone(),
                    texture_atlas: Some(TextureAtlas {
                        layout: sheet.layout.clone(),
                        index: 0,
                    }),
                    flip_x: layer.mirrored,
                    color: layer.tint.map_or(Color::WHITE, Color::from),
                    ..default()
                },
                Visibility::Hidden,
                DemoSprite {
                    frames: sheet.frames,
                    fps: sheet.fps,
                    once: layer.once,
                    held: layer.frame,
                    loop_s: demo.loop_s,
                    from_s: layer.from_s,
                    for_s: layer.for_s.unwrap_or(demo.loop_s - layer.from_s),
                    at: Vec2::from(layer.at_px),
                    moves: Vec2::from(layer.move_px),
                    size,
                    started_s,
                },
                Pickable::IGNORE,
            ));
        }
    });
}

/// Shows each layer of a demo during its stretch of the loop, on the frame
/// and at the spot it has come to.
pub(super) fn play_demos(
    time: Res<Time<Real>>,
    mut sprites: Query<(&DemoSprite, &mut Node, &mut ImageNode, &mut Visibility)>,
) {
    let now_s = time.elapsed_secs();
    for (demo, mut node, mut image, mut visibility) in &mut sprites {
        let local_s = (now_s - demo.started_s).rem_euclid(demo.loop_s) - demo.from_s;
        let on = (0.0..demo.for_s).contains(&local_s);
        visibility.set_if_neq(if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if !on {
            continue;
        }
        let played = usize::try_from((local_s * demo.fps) as i64).unwrap_or(0);
        let frame = if let Some(held) = demo.held {
            held.min(demo.frames.saturating_sub(1))
        } else if demo.once {
            played.min(demo.frames.saturating_sub(1))
        } else {
            played % demo.frames.max(1)
        };
        if image
            .texture_atlas
            .as_ref()
            .is_some_and(|atlas| atlas.index != frame)
            && let Some(atlas) = &mut image.texture_atlas
        {
            atlas.index = frame;
        }
        let at = demo.at + demo.moves * (local_s / demo.for_s);
        let (left, bottom) = (
            px(WIDTH_PX / 2.0 + at.x - demo.size.x / 2.0),
            px(FLOOR_PX + at.y),
        );
        if node.left != left || node.bottom != bottom {
            node.left = left;
            node.bottom = bottom;
        }
    }
}
