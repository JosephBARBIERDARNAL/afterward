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
    /// of it. A blow a parry turned aside stuns the one who threw it
    /// (`parry.stun_s`), unless its armor is up or it is a boss, and the
    /// riposte answers it.
    pub(super) fn strike(
        &self,
        resources: PlayerDamageResources<'_, '_, '_>,
        target: PlayerDamageTarget<'_>,
        damage: f32,
        (attacker, enemy): (Entity, &mut EnemyBody),
    ) -> Hurt {
        let stun_s = resources.data.gameplay.player.techniques.parry.stun_s;
        let hurt = apply_player_damage(
            resources,
            target,
            damage,
            (Some(attacker), Cause::enemy(&enemy.type_id)),
        );
        if hurt == Hurt::Parried && enemy.armor == 0 && enemy.behavior != "boss" {
            enemy.hurt_timer = stun_s;
            enemy.windup_remaining = 0.0;
            enemy.combo_hit_pending = None;
            enemy.stance = None;
            enemy.countering = false;
        }
        hurt
    }
}
