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

pub(super) const SHADER_PATH: &str = "shaders/city_lights.wgsl";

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
    /// layers never breathe in step, and how many frames its image holds side
    /// by side and how many it plays a second (none: one, still).
    surround: Vec4,
    /// The haze laid over the layer, and how thick it is: the further the
    /// layer, the thicker (`lighting`'s mood).
    pub(in crate::game) haze: Vec4,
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
            },
            layer,
        }
    }

    /// Plays the layer's image as a strip of frames, if it is one.
    pub(in crate::game) fn animated(mut self, animation: Option<LayerAnimation>) -> Self {
        if let Some(animation) = animation {
            self.settings.surround.z = animation.frames as f32;
            self.settings.surround.w = animation.fps;
        }
        self
    }

    /// Draws the layer `opacity` opaque, for a backdrop that fades in and out.
    pub(in crate::game) fn set_opacity(&mut self, opacity: f32) {
        self.settings.tint.w = opacity;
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
