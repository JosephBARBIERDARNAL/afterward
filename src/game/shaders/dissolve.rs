//! A dead body eaten away from the wound. The body is redrawn for its last
//! moment on a quad of its own (`combat::dissolve`), which this material
//! eats: the pixels nearest where the blow went in go first.

use super::*;

pub(super) const SHADER_PATH: &str = "shaders/dissolve.wgsl";

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(in crate::game) struct DissolveMaterial {
    #[uniform(0)]
    pub(in crate::game) settings: DissolveSettings,
    #[texture(1)]
    #[sampler(2)]
    pub(in crate::game) sheet: Handle<Image>,
}

#[derive(Clone, ShaderType)]
pub(in crate::game) struct DissolveSettings {
    /// The colour the edge burns as it eats, and in `w` how much of it is
    /// taken.
    pub(in crate::game) edge: Vec4,
    /// The frame of the sheet the body is drawn from: `xy` its corner, `zw`
    /// its size, both from 0 to 1 across the sheet.
    pub(in crate::game) frame: Vec4,
    /// How far it has been eaten, how wide the burning edge is, -1 while the
    /// body is drawn mirrored, and this body's seed.
    pub(in crate::game) state: Vec4,
    /// The frame's size in art pixels, and the wound across the frame and
    /// down it from 0 to 1.
    pub(in crate::game) grid: Vec4,
}

impl Material2d for DissolveMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER_PATH.into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}
