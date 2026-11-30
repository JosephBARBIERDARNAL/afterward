//! The aura a `Glowing` thing wears. A health pickup and the door once it
//! unlocks carry
//! `Glowing`, and `attach_glows` hangs a pool of light behind it.

use super::*;

pub(super) const SHADER_PATH: &str = "shaders/glow.wgsl";
/// Just behind whatever glows, so the light pools around it rather than over it.
const GLOW_Z_OFFSET: f32 = -0.1;

/// A soft pool of light behind the entity carrying this, in its own colour and
/// reaching `radius_h` past it. `attach_glows` turns it into a drawn quad.
#[derive(Component)]
pub(in crate::game) struct Glowing {
    pub(in crate::game) color: Color,
    /// How far the light reaches past the thing it belongs to, in H.
    pub(in crate::game) radius_h: f32,
    /// How bright it burns, as a share of `effects.glow.strength`.
    pub(in crate::game) brightness: f32,
}

/// Marks a `Glowing` whose aura has been hung, so it is only built once.
#[derive(Component)]
pub(in crate::game) struct GlowAttached;

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(super) struct GlowMaterial {
    #[uniform(0)]
    settings: GlowSettings,
}

#[derive(Clone, ShaderType)]
struct GlowSettings {
    /// The colour of the light, its alpha being how bright the core is.
    color: Vec4,
    /// How far the brightness swings, how long one pulse takes, and this
    /// aura's phase, so two auras never pulse in step.
    pulse: Vec4,
}

impl Material2d for GlowMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER_PATH.into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// Hangs the aura of every `Glowing` that does not have one yet, as a child,
/// so it follows what it belongs to and dies with it.
pub(in crate::game) fn attach_glows(
    mut commands: Commands,
    data: Res<GameData>,
    mut assets: ShaderAssets,
    glowing: Query<(Entity, &Glowing), Without<GlowAttached>>,
) {
    let config = &data.gameplay.effects.glow;
    for (entity, glow) in &glowing {
        let span = glow.radius_h * 2.0 * H_WORLD_UNITS;
        // Each aura's phase comes from the entity it belongs to, so the ones
        // in a room are never caught pulsing together.
        let phase = (entity.index_u32() % 97) as f32 / 97.0;
        let material = assets.glows.add(GlowMaterial {
            settings: GlowSettings {
                color: LinearRgba::from(glow.color.with_alpha(config.strength * glow.brightness))
                    .to_vec4(),
                pulse: Vec4::new(config.pulse, config.pulse_period_s, phase, 0.0),
            },
        });
        commands.entity(entity).insert(GlowAttached).with_child((
            Mesh2d(assets.quad.0.clone()),
            MeshMaterial2d(material),
            Transform::from_xyz(0.0, 0.0, GLOW_Z_OFFSET).with_scale(Vec3::new(span, span, 1.0)),
        ));
    }
}

/// Lights the exit door the moment it unlocks.
pub(in crate::game) fn light_the_unlocked_door(
    mut commands: Commands,
    data: Res<GameData>,
    session: Res<RunSession>,
    doors: Query<Entity, (With<ExitDoor>, Without<Glowing>)>,
) {
    if !session.door_open {
        return;
    }
    for entity in &doors {
        commands.entity(entity).insert(Glowing {
            color: Color::from(data.gameplay.effects.glow.door_color),
            radius_h: data.gameplay.effects.glow.door_radius_h,
            brightness: 1.0,
        });
    }
}
