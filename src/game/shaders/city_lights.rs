//! The background layers' material: lit windows and stars breathe, each at its
//! own pace, while the rest of the layer is drawn as the sprite drew it.

use super::*;
use crate::data::LayerAnimation;
use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    render::render_resource::{
        BlendComponent, BlendFactor, BlendOperation, BlendState, RenderPipelineDescriptor,
        SpecializedMeshPipelineError,
    },
    sprite_render::{Material2dKey, Material2dPipeline},
};

pub(super) const SHADER_PATH: &str = "shaders/city_lights.wesl";

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(in crate::game) struct CityLightsMaterial {
    #[uniform(0)]
    pub(in crate::game) settings: CityLightsSettings,
    #[texture(1)]
    #[sampler(2)]
    pub(in crate::game) layer: Handle<Image>,
}

#[derive(Clone, ShaderType)]
pub(in crate::game) struct CityLightsSettings {
    pub(in crate::game) tint: Vec4,
    /// How far above its surroundings a pixel must stand to count as a light,
    /// the margin over which that fades in, how far its brightness swings, and
    /// how long one breath takes.
    light: Vec4,
    /// How bright a light's surroundings may be, the layer's phase, so the
    /// layers never breathe in step, and for a layer that plays frames, how
    /// many of them one stride takes.
    surround: Vec4,
    /// The haze laid over the layer, and how thick it is: the further the
    /// layer, the thicker (`lighting`'s mood).
    pub(in crate::game) haze: Vec4,
    /// For a layer that plays frames: how many, how many a second, how many
    /// to a row of its image (none: a still layer), and how far on its region
    /// moves on each stride, in parts of the tile.
    frames: Vec4,
    /// Where on the tile a frame is drawn: its left, top, width and height,
    /// in parts of the tile.
    region: Vec4,
}

impl CityLightsMaterial {
    /// The material for one background layer: `depth` is 0 for the backdrop
    /// and grows with each layer in front of it, spreading their phases.
    pub(in crate::game) fn new(
        layer: Handle<Image>,
        tint: Color,
        depth: usize,
        config: &crate::data::CityLightsConfig,
        haze: Color,
    ) -> Self {
        Self {
            settings: CityLightsSettings {
                tint: LinearRgba::from(tint).to_vec4(),
                light: Vec4::new(
                    config.light_threshold,
                    config.light_softness,
                    config.swing,
                    config.period_s,
                ),
                surround: Vec4::new(config.surround_ceiling, depth as f32 * 0.37, 0.0, 0.0),
                haze: LinearRgba::from(haze).to_vec4(),
                frames: Vec4::ZERO,
                region: Vec4::new(0.0, 0.0, 1.0, 1.0),
            },
            layer,
        }
    }

    /// Plays the layer's image as a grid of frames over a tile of
    /// `source_size`, if it is one.
    pub(in crate::game) fn animated(
        mut self,
        animation: Option<LayerAnimation>,
        source_size: Vec2,
    ) -> Self {
        if let Some(animation) = animation {
            let played = LayerFrames::new(&animation, source_size);
            self.settings.surround.z = played.stride_frames;
            self.settings.frames = played.frames;
            self.settings.region = played.region;
        }
        self
    }

    /// Draws the layer `opacity` opaque, for a backdrop that fades in and out.
    pub(in crate::game) fn set_opacity(&mut self, opacity: f32) {
        self.settings.tint.w = opacity;
    }
}

/// How a background layer playing frames lays them over its tile, as
/// `layer_frames.wesl` takes it, whichever material draws the layer.
pub(in crate::game) struct LayerFrames {
    /// How many, how many a second, how many to a row of the image, and how
    /// far on the region moves on each stride, in parts of the tile.
    pub(in crate::game) frames: Vec4,
    /// Where on the tile a frame is drawn: its left, top, width and height,
    /// in parts of the tile.
    pub(in crate::game) region: Vec4,
    /// How many frames one stride takes.
    pub(in crate::game) stride_frames: f32,
}

impl LayerFrames {
    pub(in crate::game) fn new(animation: &LayerAnimation, source_size: Vec2) -> Self {
        let region = animation.region_px;
        Self {
            frames: Vec4::new(
                animation.frames as f32,
                animation.fps,
                animation.columns as f32,
                animation.stride_px as f32 / source_size.x,
            ),
            region: Vec4::new(
                region.x as f32 / source_size.x,
                region.y as f32 / source_size.y,
                region.width as f32 / source_size.x,
                region.height as f32 / source_size.y,
            ),
            stride_frames: animation.cycle_frames() as f32,
        }
    }
}

impl Material2d for CityLightsMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER_PATH.into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }

    /// Blends its colour as any layer would, but never raises the picture's
    /// alpha: the room camera clears to an alpha of 0 and anything else drawn
    /// raises it, so the lighting pass tells the backdrop from the room by
    /// it. A layer lowers it as much as it covers what was drawn before it,
    /// so the skyline drawn over a room (a chapter crossing) is backdrop too.
    fn specialize(
        _pipeline: &Material2dPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: Material2dKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(fragment) = descriptor.fragment.as_mut() {
            for target in fragment.targets.iter_mut().flatten() {
                target.blend = Some(BlendState {
                    color: BlendComponent {
                        src_factor: BlendFactor::SrcAlpha,
                        dst_factor: BlendFactor::OneMinusSrcAlpha,
                        operation: BlendOperation::Add,
                    },
                    alpha: BlendComponent {
                        src_factor: BlendFactor::Zero,
                        dst_factor: BlendFactor::OneMinusSrcAlpha,
                        operation: BlendOperation::Add,
                    },
                });
            }
        }
        Ok(())
    }
}
