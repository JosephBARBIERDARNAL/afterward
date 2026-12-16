//! The game's 2D material shaders, drawn on `Mesh2d` quads: the background
//! layers' breathing city lights, the aura a `Glowing` thing wears, fire,
//! and the outline an `Outlined` sprite wears. The full-screen pass that
//! muffles the view behind a menu lives in `pause_blur.rs`.

use super::*;
use bevy::{
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dPlugin},
};

mod city_lights;
mod dissolve;
mod fire;
mod glow;
mod outline;

pub(super) use city_lights::{CityLightsMaterial, LayerFrames};
pub(in crate::game) use dissolve::{DissolveMaterial, DissolveSettings};
pub(super) use fire::Flame;
#[cfg(test)]
pub(super) use glow::GlowAttached;
pub(super) use glow::{Glowing, Halo, attach_glows};
#[cfg(test)]
pub(in crate::game) use outline::OutlineMaterial;
pub(in crate::game) use outline::{FlatSilhouette, Outlined, RingColor};

pub(super) struct ShaderPlugin;

impl Plugin for ShaderPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            Material2dPlugin::<CityLightsMaterial>::default(),
            Material2dPlugin::<glow::GlowMaterial>::default(),
            Material2dPlugin::<fire::FireMaterial>::default(),
            Material2dPlugin::<DissolveMaterial>::default(),
            Material2dPlugin::<outline::OutlineMaterial>::default(),
        ))
        .add_systems(Startup, initialize_shaded_quads)
        .add_systems(
            Update,
            (
                (fire::attach_flames, fire::stoke_the_flames).chain(),
                outline::attach_outlines,
            ),
        )
        // After every Update system has picked the frame the sprite shows.
        .add_systems(PostUpdate, outline::trace_outlines);
    }
}

/// Every shaded quad is the same unit square, sized by its transform, so one
/// mesh serves them all.
#[derive(Resource)]
pub(super) struct ShadedQuad(pub(super) Handle<Mesh>);

pub(super) fn initialize_shaded_quads(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    commands.insert_resource(ShadedQuad(meshes.add(Rectangle::new(1.0, 1.0))));
}

/// What a system needs to build shaded quads.
#[derive(SystemParam)]
pub(super) struct ShaderAssets<'w> {
    pub(super) quad: Res<'w, ShadedQuad>,
    pub(super) city_lights: ResMut<'w, Assets<CityLightsMaterial>>,
    glows: ResMut<'w, Assets<glow::GlowMaterial>>,
    fires: ResMut<'w, Assets<fire::FireMaterial>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn every_material_points_at_a_shader_that_is_there() {
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        for path in [
            city_lights::SHADER_PATH,
            // Imported by every material drawing a skyline layer.
            "shaders/layer_frames.wesl",
            glow::SHADER_PATH,
            dissolve::SHADER_PATH,
            fire::SHADER_PATH,
            outline::SHADER_PATH,
            crate::game::lighting::SHADER_PATH,
            crate::game::title::SHADER_PATH,
        ] {
            assert!(
                asset_root.join(path).is_file(),
                "missing shader source: {path}"
            );
        }
    }
}
