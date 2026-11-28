//! The body giving under its own weight (`player.feel` of
//! `config/gameplay.yaml`): a landing squashes it and a jump stretches it,
//! each springing back, its feet kept on the floor all the while; and a hard
//! landing, a jump off the floor and a dash along it kick up dust.
//!
//! It is read off `PlayerBody` from one frame to the next rather than told,
//! so the movement code knows nothing of it.

use super::*;
use bevy::sprite::Anchor;

/// What the body was doing last frame, and how far it is squashed.
#[derive(Component)]
pub(in crate::game) struct Weight {
    /// The sprite's scale across and up: 1 is as drawn.
    scale: Vec2,
    /// The anchor the sprite was laid out with, which the squash shifts so
    /// the feet stay where they stand.
    anchor: Vec2,
    grounded: bool,
    dashing: bool,
    fall_speed: f32,
}

/// The player's body, as drawn, with what it weighed last frame.
type WeighedBody = (
    Entity,
    &'static PlayerBody,
    &'static mut Transform,
    &'static Sprite,
    &'static mut Anchor,
    Option<&'static mut Weight>,
);

pub(in crate::game) fn feel_the_weight(
    mut commands: Commands,
    time: Res<Time>,
    data: Res<GameData>,
    sheets: Res<SpriteSheets>,
    mut player: Query<WeighedBody>,
) {
    let Ok((entity, body, mut transform, sprite, mut anchor, weight)) = player.single_mut() else {
        return;
    };
    let Some(mut weight) = weight else {
        commands.entity(entity).insert(Weight {
            scale: Vec2::ONE,
            anchor: anchor.0,
            grounded: body.grounded,
            dashing: body.dash_s.is_some(),
            fall_speed: 0.0,
        });
        return;
    };
    let feel = &data.gameplay.player.feel;
    let feet = transform.translation.truncate() - Vec2::Y * H_WORLD_UNITS / 2.0;
    let alive = body.dying_s.is_none();
    let dust = |commands: &mut Commands, key: &str, size_h: f32, flip: bool| {
        // The clip's bottom row on the floor.
        let middle = feet + Vec2::Y * size_h * H_WORLD_UNITS / 2.0;
        combat::play_effect(commands, &sheets, key, middle.extend(4.5), size_h, flip);
    };

    if alive && body.grounded && !weight.grounded {
        // Squashed by as hard as it came down.
        let hardness = (weight.fall_speed / (feel.land_full_h_s * H_WORLD_UNITS)).clamp(0.0, 1.0);
        let squash = feel.land_squash * hardness;
        weight.scale = Vec2::new(1.0 + squash * 0.8, 1.0 - squash);
        if weight.fall_speed > feel.dust_from_h_s * H_WORLD_UNITS {
            dust(&mut commands, "vfx_dust_land", feel.land_dust_h, false);
        }
    } else if alive && weight.grounded && !body.grounded && body.velocity.y > 0.0 {
        weight.scale = Vec2::new(1.0 - feel.jump_stretch * 0.7, 1.0 + feel.jump_stretch);
        dust(&mut commands, "vfx_dust_jump", feel.jump_dust_h, false);
    }
    if alive && body.dash_s.is_some() && !weight.dashing && body.grounded {
        // Kicked up behind the dash, the way it pushed off.
        dust(
            &mut commands,
            "vfx_dust_dash",
            feel.dash_dust_h,
            body.dash_direction < 0.0,
        );
    }
    weight.grounded = body.grounded;
    weight.dashing = body.dash_s.is_some();
    weight.fall_speed = (-body.velocity.y).max(0.0);

    // Springs back to its own shape.
    let settle = 1.0 - (-feel.spring_per_s * time.delta_secs()).exp();
    weight.scale = weight.scale.lerp(Vec2::ONE, settle);
    if (weight.scale - Vec2::ONE).length() < 1e-3 {
        weight.scale = Vec2::ONE;
    }
    transform.scale = weight.scale.extend(1.0);
    // The body is scaled about its middle, half an H above its feet: the
    // anchor slides so the feet stay on the floor.
    let height = sprite.custom_size.map_or(H_WORLD_UNITS, |size| size.y) * weight.scale.y;
    let shift = H_WORLD_UNITS / 2.0 * (1.0 - weight.scale.y) / height.max(f32::EPSILON);
    anchor.0 = weight.anchor + Vec2::Y * shift;
}
