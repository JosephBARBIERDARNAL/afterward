//! A wound on the hero as drawn (`player.hurt` of `config/gameplay.yaml`):
//! the body flares and fades back, then blinks while nothing can hurt it.

use super::*;

/// Runs on the game's clock, so the flare holds through the freeze the
/// wound began. The death scene draws the body its own way.
pub(in crate::game) fn show_the_wound(
    time: Res<Time>,
    data: Res<GameData>,
    mut players: Query<(&mut PlayerBody, &mut Sprite)>,
) {
    let hurt = &data.gameplay.player.hurt;
    for (mut player, mut sprite) in &mut players {
        // Only a wound under way is drawn here, and its end once: the room's
        // entrance and the crossing draw the hero their own way.
        if player.dying_s.is_some() || player.wound_s == 0.0 {
            continue;
        }
        player.wound_s = (player.wound_s - time.delta_secs()).max(0.0);
        let since_s = hurt.invulnerability_s - player.wound_s;
        let color = if player.wound_s == 0.0 {
            Color::WHITE
        } else if since_s < hurt.flash_s {
            let glow = 1.0 + (hurt.flash_brightness - 1.0) * (1.0 - since_s / hurt.flash_s);
            Color::srgb(glow, glow, glow)
        } else if (since_s * hurt.blink_hz).fract() < 0.5 {
            Color::WHITE.with_alpha(hurt.blink_alpha)
        } else {
            Color::WHITE
        };
        if sprite.color != color {
            sprite.color = color;
        }
    }
}
