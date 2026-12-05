//! What an engaged enemy goes after: the player.

use super::*;

#[derive(Clone, Copy)]
pub(super) struct Mark {
    /// Where a strike or a shot has to land to hurt it.
    pub(super) hurtbox: Rect,
    pub(super) feet: Vec2,
    /// Whether it stands on a floor, and so sets a level to climb to.
    pub(super) grounded: bool,
}

impl Mark {
    /// Hurts the player with a blow `attacker` threw, and says what became
    /// of it.
    pub(super) fn strike(
        &self,
        resources: PlayerDamageResources<'_, '_, '_>,
        target: PlayerDamageTarget<'_>,
        damage: f32,
        (attacker, enemy): (Entity, &EnemyBody),
    ) -> Hurt {
        apply_player_damage(
            resources,
            target,
            damage,
            (Some(attacker), Cause::enemy(&enemy.type_id)),
        )
    }
}
