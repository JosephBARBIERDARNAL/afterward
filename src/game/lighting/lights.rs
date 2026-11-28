//! What gives light: a `Light` on anything that shines, from the presets of
//! `lighting.lights`, kept in step with what it hangs from (a fire's heat, an
//! enemy's wind-up, a device's cycle), and the `Flare` a moment leaves.

use super::*;
use crate::{
    data::{DeviceKind, LightPreset, Orientation},
    game::{
        bonus_pickup::{BonusPickup, Opening},
        combat::HealthPickup,
        devices::Device,
        entrances::EnemyEntrance,
        room_pan,
    },
};

/// A light, at its entity, `offset_h` from it. One drawn along a line has a
/// far end `reach_h` from its near one; a beam is a band `beam_width_h` wide
/// running down `reach_h` from it.
#[derive(Component, Clone, Copy)]
pub(in crate::game) struct Light {
    pub(in crate::game) color: LinearRgba,
    pub(in crate::game) radius_h: f32,
    pub(in crate::game) intensity: f32,
    pub(in crate::game) shadows: bool,
    pub(in crate::game) offset_h: Vec2,
    pub(in crate::game) reach_h: Vec2,
    pub(in crate::game) beam_width_h: f32,
    /// The share of it the backdrop takes, when not the mood's.
    pub(in crate::game) backdrop_share: Option<f32>,
}

impl From<&LightPreset> for Light {
    fn from(preset: &LightPreset) -> Self {
        Self {
            color: LinearRgba::from(Color::from(preset.color)),
            radius_h: preset.radius_h,
            intensity: preset.intensity,
            shadows: preset.shadows,
            offset_h: Vec2::ZERO,
            reach_h: Vec2::ZERO,
            beam_width_h: 0.0,
            backdrop_share: None,
        }
    }
}

/// A light that flares and dies: its brightness falls from `peak` to nothing
/// over its timer, and it goes with it.
#[derive(Component)]
pub(super) struct Flare {
    timer: Timer,
    peak: f32,
}

/// Lights `at` for a moment, as `preset` gives, in `color` when given.
pub(in crate::game) fn flare(
    commands: &mut Commands,
    at: Vec2,
    preset: &LightPreset,
    color: Option<Color>,
) {
    let mut light = Light::from(preset);
    if let Some(color) = color {
        light.color = LinearRgba::from(color);
    }
    commands.spawn((
        light,
        Flare {
            timer: Timer::from_seconds(preset.duration_s.max(0.01), TimerMode::Once),
            peak: preset.intensity,
        },
        Transform::from_translation(at.extend(0.0)),
        RoomEntity,
    ));
}

pub(super) fn fade_the_flares(
    mut commands: Commands,
    time: Res<Time>,
    mut flares: Query<(Entity, &mut Flare, &mut Light)>,
) {
    for (entity, mut flare, mut light) in &mut flares {
        flare.timer.tick(time.delta());
        let left = 1.0 - flare.timer.fraction();
        light.intensity = flare.peak * left * left;
        if flare.timer.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

/// Something glowing, and whether it is the bonus item or a health drop
/// (else the door).
type GlowingThing = (
    Entity,
    &'static Glowing,
    Has<BonusPickup>,
    Has<HealthPickup>,
);

/// A light and what it may be keeping in step with.
type LitThing = (
    Entity,
    &'static mut Light,
    Option<&'static Shine>,
    Option<&'static Glowing>,
    Option<&'static Flame>,
    Option<&'static Opening>,
    Option<(
        &'static Sprite,
        &'static EnemyBody,
        Option<&'static EnemyEntrance>,
    )>,
    Option<(&'static AnimatedSprite, &'static room_pan::CrossingPortal)>,
);

/// What carries a light of its own.
#[derive(SystemParam)]
pub(super) struct Shining<'w, 's> {
    player: Query<'w, 's, Entity, (With<PlayerBody>, Without<Light>)>,
    enemies: Query<'w, 's, Entity, (With<EnemyBody>, Without<Light>)>,
    glowing: Query<'w, 's, GlowingThing, Without<Light>>,
    flames: Query<'w, 's, (Entity, &'static Flame), Without<Light>>,
    portals: Query<'w, 's, Entity, (With<room_pan::CrossingPortal>, Without<Light>)>,
    shots: Query<'w, 's, Entity, (With<combat::CombatProjectile>, Without<Light>)>,
}

/// Hangs a light on everything that shines and has none yet, then keeps the
/// ones that change with what they hang from in step with it.
pub(super) fn light_the_world(
    mut commands: Commands,
    data: Res<GameData>,
    in_reach: Res<InReach>,
    shining: Shining,
    mut lit: Query<LitThing>,
) {
    let config = &data.gameplay.lighting;
    let presets = &config.lights;
    for entity in &shining.player {
        commands.entity(entity).insert(Light::from(&presets.player));
    }
    for entity in &shining.enemies {
        let mut light = Light::from(&presets.telegraph);
        light.intensity = 0.0;
        commands.entity(entity).insert(light);
    }
    for (entity, glowing, bonus, health) in &shining.glowing {
        let preset = if bonus {
            &presets.bonus
        } else if health {
            &presets.health
        } else {
            &presets.door
        };
        let mut light = Light::from(preset);
        light.color = LinearRgba::from(glowing.color);
        commands
            .entity(entity)
            .insert((light, Shine(preset.intensity)));
    }
    for (entity, flame) in &shining.flames {
        let mut light = Light::from(&presets.hazard);
        light.offset_h = Vec2::new(0.0, flame.size.y * 0.3 / H_WORLD_UNITS);
        light.reach_h = Vec2::new(flame.size.x * 0.6 / H_WORLD_UNITS, 0.0);
        light.offset_h.x -= light.reach_h.x / 2.0;
        commands.entity(entity).insert(light);
    }
    for entity in &shining.portals {
        let mut light = Light::from(&presets.portal);
        light.intensity = 0.0;
        commands.entity(entity).insert(light);
    }
    for entity in &shining.shots {
        commands.entity(entity).insert(Light::from(&presets.bolt));
    }

    let telegraph = &data.gameplay.effects.telegraph;
    let warmest = Color::from(telegraph.color).to_srgba().red * telegraph.brightness - 1.0;
    let (entrance_color, telegraph_color) = (
        LinearRgba::from(Color::from(presets.entrance.color)),
        LinearRgba::from(Color::from(presets.telegraph.color)),
    );
    for (entity, mut light, base, glowing, flame, opening, enemy, portal) in &mut lit {
        if let (Some(glowing), Some(base)) = (glowing, base) {
            // Brighter within reach of Interact, and burning up as the
            // bonus item is taken.
            let reach = if in_reach.0 == Some(entity) {
                data.gameplay.effects.glow.reach_boost.sqrt()
            } else {
                1.0
            };
            let boost = opening.map_or(1.0, |opening| {
                1.0 + (presets.bonus_opening_boost - 1.0) * opening.progress(&data)
            });
            light.intensity = base.0 * glowing.brightness * reach * boost;
        } else if let Some(flame) = flame {
            light.intensity = presets.hazard.intensity
                * if flame.burning {
                    1.0
                } else {
                    0.35 * flame.heat
                };
        } else if let Some((sprite, _, entrance)) = enemy {
            if let Some(entrance) = entrance.filter(|entrance| entrance.begun) {
                // A body coming in lights the room round it, most as it forms.
                light.color = entrance_color;
                light.radius_h = presets.entrance.radius_h;
                light.intensity = presets.entrance.intensity
                    * (entrance.appear * std::f32::consts::PI).sin().max(0.0);
            } else {
                // Warms with the body, at its brightest as it strikes.
                let warmth = (sprite.color.to_srgba().red - 1.0) / warmest.max(f32::EPSILON);
                light.color = telegraph_color;
                light.radius_h = presets.telegraph.radius_h;
                light.intensity = presets.telegraph.intensity * warmth.clamp(0.0, 1.0);
            }
        } else if let Some((clip, _)) = portal {
            // A portal lights up as it opens and dies as it closes.
            let through = clip.frame as f32 / clip.frames.max(1) as f32;
            light.intensity = presets.portal.intensity * (through * std::f32::consts::PI).sin();
        }
    }
}

/// How bright a glowing thing's light is before what it is doing changes it.
#[derive(Component)]
pub(super) struct Shine(f32);

/// Every device that gives light keeps one, as bright as its cycle has it.
pub(super) fn light_the_devices(
    mut commands: Commands,
    data: Res<GameData>,
    session: Res<RunSession>,
    mut devices: Query<(Entity, &Device, Option<&mut Light>)>,
) {
    let config = &data.gameplay.lighting;
    // A won fight powers the devices down: a turret's charge goes out with
    // it, and a laser's beam and a trap's fire with their own frames.
    let powered_down = session.fight_won(&data);
    for (entity, device, light) in &mut devices {
        let tag = device.config.kind.tag();
        let Some(preset) = config
            .devices
            .get(&tag)
            .and_then(|looks| looks.get(Device::look(&device.config)))
        else {
            continue;
        };
        let size_h = device.config.kind.size_h(&data.devices);
        let along = |orientation: &Orientation, length_h: f32| match orientation {
            Orientation::Vertical => Vec2::new(0.0, length_h),
            Orientation::Horizontal => Vec2::new(length_h, 0.0),
        };
        let (reach_h, intensity) = match &device.config.kind {
            // Off, warning, then on.
            DeviceKind::Laser(laser) => (
                along(&laser.orientation, laser.length_h),
                match device.frame {
                    0 => 0.0,
                    1 => 0.3,
                    _ => 1.0,
                },
            ),
            // Lighting up, burning, then dying out.
            DeviceKind::FireTrap(_) => (
                Vec2::new(size_h.x * 0.8, 0.0),
                match device.frame {
                    0..=2 => 0.15 + 0.15 * device.frame as f32,
                    3..=7 => 1.0,
                    frame => 0.6 * (11 - frame.min(11)) as f32 / 4.0,
                },
            ),
            DeviceKind::Turret(_) if powered_down => (Vec2::ZERO, 0.0),
            DeviceKind::Turret(_) => (Vec2::ZERO, 0.25 + 0.75 * device.frame as f32 / 8.0),
            DeviceKind::LightStrip(strip) => (along(&strip.orientation, strip.length_h * 0.8), 1.0),
            _ => (Vec2::ZERO, 1.0),
        };
        let mut lit = Light::from(preset);
        lit.intensity *= intensity;
        lit.reach_h = reach_h;
        lit.offset_h = -reach_h / 2.0;
        match light {
            Some(mut light) => *light = lit,
            None => {
                commands.entity(entity).insert(lit);
            }
        }
    }
}
