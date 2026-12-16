//! A mark some blows and shots leave on the hero (an attack's `exposes`):
//! lit up in the colour of what struck them, for a while or until it is
//! spent, the next wound they take goes deeper. Worn as a light that rides
//! with them and a pulse of that colour on their body, so it is seen at a
//! glance.

use super::*;
use crate::data::ExposeConfig;

/// How the hero stands exposed: the multiplier their next wound takes, the
/// time left before the mark fades, and its colour.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Exposure {
    pub(crate) damage_multiplier: f32,
    pub(crate) left_s: f32,
    pub(crate) color: Color,
}

/// Carried by a shot that exposes whoever it hits.
#[derive(Component)]
pub(in crate::game) struct Exposes(pub(super) ExposeConfig);

/// The light an exposed hero carries.
#[derive(Component)]
pub(in crate::game) struct ExposureGlow;

/// Exposes the hero, the mark already worn replaced.
pub(super) fn expose(player: &mut PlayerBody, mark: ExposeConfig) {
    player.exposed = Some(Exposure {
        damage_multiplier: mark.damage_multiplier,
        left_s: mark.last_s,
        color: Color::from(mark.color),
    });
}

type Glows<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static mut Transform, &'static mut lighting::Light),
    (With<ExposureGlow>, Without<PlayerBody>),
>;

/// Runs the mark down, and shows it while it lasts: a light over the hero
/// and their body pulsing its colour, but while a wound's flare is shown.
pub(in crate::game) fn show_the_exposure(
    mut commands: Commands,
    time: Res<Time>,
    data: Res<GameData>,
    mut players: Query<(&mut PlayerBody, &Transform, &mut Sprite)>,
    mut glows: Glows,
) {
    let Ok((mut player, at, mut sprite)) = players.single_mut() else {
        return;
    };
    if player.dying_s.is_some() {
        player.exposed = None;
    }
    if let Some(mark) = &mut player.exposed {
        mark.left_s -= time.delta_secs();
    }
    let worn = player.exposed.filter(|mark| mark.left_s > 0.0);
    if worn.is_none() && player.exposed.is_some() {
        player.exposed = None;
    }
    let Some(mark) = worn else {
        for (glow, ..) in &glows {
            commands.entity(glow).despawn();
            if player.wound_s == 0.0 && player.dying_s.is_none() {
                sprite.color = Color::WHITE;
            }
        }
        return;
    };
    let pulse = 0.5 + 0.5 * (time.elapsed_secs() * 8.0).sin();
    let preset = &data.gameplay.lighting.lights.telegraph;
    match glows.single_mut() {
        Ok((_, mut glow_at, mut light)) => {
            glow_at.translation = at.translation.with_z(0.0);
            light.intensity = preset.intensity * (0.7 + 0.5 * pulse);
            light.color = LinearRgba::from(mark.color);
        }
        Err(_) => {
            let mut light = lighting::Light::from(preset);
            light.color = LinearRgba::from(mark.color);
            commands.spawn((
                light,
                ExposureGlow,
                Transform::from_translation(at.translation.with_z(0.0)),
                RoomEntity,
            ));
        }
    }
    if player.wound_s == 0.0 {
        let tint = mark.color.to_srgba();
        let share = 0.25 + 0.35 * pulse;
        sprite.color = Color::srgb(
            1.0 + (tint.red - 1.0) * share,
            1.0 + (tint.green - 1.0) * share,
            1.0 + (tint.blue - 1.0) * share,
        );
    }
}
