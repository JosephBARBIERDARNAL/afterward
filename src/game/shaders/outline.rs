//! The double outline an `Outlined` sprite wears so it reads on any
//! backdrop: a light ring round its body, then a dark one round that. The
//! hero's body is near black, so it stands out of a light chapter by itself
//! and out of a dark one by the light ring. The rings are drawn on a quad
//! behind the sprite, traced each frame from the frame it shows. Tuned from
//! `player.outline` of `config/gameplay.yaml`.

use super::*;
use bevy::{camera::visibility::RenderLayers, sprite::Anchor};

pub(super) const SHADER_PATH: &str = "shaders/outline.wgsl";
/// Just behind the sprite, so the rings only show past its edge.
const OUTLINE_Z_OFFSET: f32 = -0.01;
/// How many art pixels the rings reach past the frame's edge.
const MARGIN_PX: f32 = 2.0;

/// Wears the double outline. `attach_outlines` hangs its quad.
#[derive(Component, Default)]
pub(in crate::game) struct Outlined;

/// Draws just the silhouette of the sprite's current frame in this color.
#[derive(Component)]
#[require(Outlined, RenderLayers = RenderLayers::none())]
pub(in crate::game) struct FlatSilhouette {
    pub(in crate::game) fill: Color,
    /// The color of the pixels along its edge, when not the same.
    pub(in crate::game) rim: Option<Color>,
}

/// The color of the light ring of an `Outlined` sprite, in place of the one
/// `player.outline` gives.
#[derive(Component)]
pub(in crate::game) struct RingColor(pub(in crate::game) Color);

/// The material of an `Outlined` sprite's quad, once hung.
#[derive(Component)]
pub(super) struct OutlineQuad(Handle<OutlineMaterial>);

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(in crate::game) struct OutlineMaterial {
    #[uniform(0)]
    pub(in crate::game) settings: OutlineSettings,
    #[texture(1)]
    sheet: Handle<Image>,
}

#[derive(Clone, ShaderType)]
pub(in crate::game) struct OutlineSettings {
    /// The inner ring's colour, its alpha how strongly it is drawn.
    pub(in crate::game) light: Vec4,
    /// The outer ring's colour, likewise.
    pub(in crate::game) dark: Vec4,
    /// The frame drawn, in texels of the sheet: `xy` its corner, `zw` its
    /// size.
    pub(in crate::game) frame: Vec4,
    /// -1 while the sprite is drawn mirrored, the sprite's alpha, how dark a
    /// pixel must be to count as body, and the margin in art pixels.
    pub(in crate::game) state: Vec4,
}

impl Material2d for OutlineMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER_PATH.into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

type NewlyOutlined = (
    Entity,
    &'static Sprite,
    Option<&'static FlatSilhouette>,
    Option<&'static RingColor>,
);

/// Hangs the outline quad of every sprite newly `Outlined`, as a
/// child, so it follows the sprite and dies with it.
pub(super) fn attach_outlines(
    mut commands: Commands,
    data: Res<GameData>,
    quad: Res<ShadedQuad>,
    mut materials: ResMut<Assets<OutlineMaterial>>,
    outlined: Query<NewlyOutlined, Added<Outlined>>,
) {
    let config = &data.gameplay.player.outline;
    for (entity, sprite, silhouette, ring) in &outlined {
        let light = ring.map_or_else(
            || LinearRgba::from(Color::from(config.light)).with_alpha(config.light_alpha),
            |ring| LinearRgba::from(ring.0),
        );
        let dark = LinearRgba::from(Color::from(config.dark)).with_alpha(config.dark_alpha);
        let material = materials.add(OutlineMaterial {
            settings: OutlineSettings {
                light: silhouette
                    .map_or(light, |flat| LinearRgba::from(flat.fill))
                    .to_vec4(),
                dark: silhouette
                    .map_or(dark, |flat| {
                        flat.rim.map_or(LinearRgba::NONE, LinearRgba::from)
                    })
                    .to_vec4(),
                frame: Vec4::ZERO,
                state: if silhouette.is_some() {
                    Vec4::new(1.0, 1.0, -1.0, 0.0)
                } else {
                    Vec4::new(1.0, 0.0, config.body_luminance, MARGIN_PX)
                },
            },
            sheet: sprite.image.clone(),
        });
        commands
            .entity(entity)
            .insert(OutlineQuad(material.clone()))
            .with_children(|parent| {
                let mut quad = parent.spawn((
                    Mesh2d(quad.0.clone()),
                    MeshMaterial2d(material),
                    Transform::from_xyz(0.0, 0.0, OUTLINE_Z_OFFSET).with_scale(Vec3::ZERO),
                ));
                if silhouette.is_some() {
                    quad.insert(Unlit);
                }
            });
    }
}

type TracedSprite = (
    &'static Sprite,
    &'static Anchor,
    &'static OutlineQuad,
    &'static Children,
    Option<&'static FlatSilhouette>,
);

/// Keeps every outline on the frame its sprite shows, facing its way, as
/// faint as it is, and standing exactly where it stands.
pub(super) fn trace_outlines(
    layouts: Res<Assets<TextureAtlasLayout>>,
    mut materials: ResMut<Assets<OutlineMaterial>>,
    outlined: Query<TracedSprite>,
    mut quads: Query<&mut Transform, With<MeshMaterial2d<OutlineMaterial>>>,
) {
    for (sprite, anchor, outline, children, silhouette) in &outlined {
        let Some(cell) = sprite.texture_atlas.as_ref().and_then(|atlas| {
            layouts
                .get(&atlas.layout)
                .and_then(|layout| layout.textures.get(atlas.index))
        }) else {
            continue;
        };
        let frame_px = cell.size().as_vec2();
        let size = sprite.custom_size.unwrap_or(frame_px);
        let world_per_px = size / frame_px;
        let Some(mut material) = materials.get_mut(&outline.0) else {
            continue;
        };
        material.sheet = sprite.image.clone();
        material.settings.frame =
            Vec4::new(cell.min.x as f32, cell.min.y as f32, frame_px.x, frame_px.y);
        material.settings.state.x = if sprite.flip_x { -1.0 } else { 1.0 };
        material.settings.state.y = sprite.color.alpha();
        if let Some(flat) = silhouette {
            material.settings.light = LinearRgba::from(flat.fill).to_vec4();
        }
        let margin = material.settings.state.w;
        // A sprite is drawn about its origin, half an `Anchor` off the
        // middle of its frame; the quad reaches the margin past it.
        for &child in children {
            let Ok(mut transform) = quads.get_mut(child) else {
                continue;
            };
            transform.translation = (-anchor.0 * size).extend(OUTLINE_Z_OFFSET);
            transform.scale = (size + 2.0 * margin * world_per_px).extend(1.0);
        }
    }
}
