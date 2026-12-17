//! What an enemy keeps in mind beside its body: whether it is its turn to
//! strike or where it waits for one (`enemies.tactics`), what it is doing
//! before it notices anyone (`idle_life.rs`), and how it reacts to what the
//! player does (`reactions.rs`).

use super::*;

#[derive(Component)]
pub(crate) struct EnemyMind {
    /// Its turn to strike: only `tactics.max_attackers` of those that fight
    /// up close have one at once, and the others wait theirs.
    pub(crate) turn: bool,
    /// The side of the player it waits its turn on: -1 left, 1 right.
    pub(crate) side: f32,
    /// How many wait nearer than it on that side.
    pub(crate) rank: u8,
    /// Where it stood as the room opened: the middle of its patrol.
    pub(crate) post_x: f32,
    pub(crate) idle: Idle,
    pub(crate) dodge_cooldown_s: f32,
    /// The player was in the middle of a blow last frame, so a blow seen now
    /// is not a new one.
    pub(crate) saw_a_blow: bool,
    pub(crate) berserk: bool,
    /// The take-off of the way to the player it set out on (`routes.rs`),
    /// which it keeps to while it is about as quick as any other.
    pub(crate) route: Option<f32>,
    /// An ambusher's wait (its type's `ambush`): how long it has hung with
    /// the player out from under it, and once it gave up, how long it still
    /// hunts on the floor before it goes up again; a lurker's, how long it
    /// still fights in the open before it hides again (its type's `lurk`).
    pub(crate) ambush_waited_s: f32,
    pub(crate) hunting_s: f32,
    /// How long the player has stood at the back of a guarded front
    /// (its type's `front_guard`) without it turning round.
    pub(crate) behind_s: f32,
    /// How far a burrower's mound has gone since it last threw up sand.
    pub(crate) sand_h: f32,
    /// How long before it next turns edge-on (its type's `fold`), drawn once
    /// it is in the fight and again after each.
    pub(crate) fold_wait_s: Option<f32>,
    /// How long before it may redraw another of the fallen (its type's
    /// `redraw`).
    pub(crate) redraw_wait_s: f32,
    /// Where one that hunts by sound last heard the player (its type's
    /// `hearing`).
    pub(crate) heard: Option<hearing::Heard>,
    /// It was winding an attack up last frame.
    pub(crate) was_winding: bool,
    /// Where it is with its herd (its type's `herd`), and the post it runs
    /// to meanwhile (`herd.rs`).
    pub(crate) herding: Option<herd::Herding>,
    pub(crate) herd_post: Option<f32>,
    /// How long it has stood in the room, for a type that ages (`aging.rs`).
    pub(crate) age_s: f32,
    /// Its hold on the hero's path, for a type that retraces it
    /// (`retrace.rs`).
    pub(crate) retracing: Option<retrace::Retracing>,
}

impl EnemyMind {
    pub(crate) fn new(post_x: f32, facing: f32) -> Self {
        Self {
            turn: true,
            side: facing,
            rank: 0,
            post_x,
            idle: Idle::Standing { left_s: 0.0 },
            dodge_cooldown_s: 0.0,
            saw_a_blow: false,
            berserk: false,
            route: None,
            ambush_waited_s: 0.0,
            hunting_s: 0.0,
            behind_s: 0.0,
            sand_h: 0.0,
            fold_wait_s: None,
            redraw_wait_s: 0.0,
            heard: None,
            was_winding: false,
            herding: None,
            herd_post: None,
            age_s: 0.0,
            retracing: None,
        }
    }

    /// Where it waits its turn, with its mark's feet at `mark_x`.
    pub(super) fn waiting_post(
        &self,
        mark_x: f32,
        tactics: &crate::data::EnemyTacticsConfig,
    ) -> f32 {
        mark_x
            + self.side
                * (tactics.wait_distance_h + f32::from(self.rank) * tactics.wait_spacing_h)
                * H_WORLD_UNITS
    }
}

/// What an enemy that has not noticed anyone is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Idle {
    Standing { left_s: f32 },
    Walking { direction: f32, left_s: f32 },
}

impl EnemyBody {
    /// Whether it strikes up close, and so takes turns with the others that
    /// do: a ranged one keeps its distance and fires whenever it is ready,
    /// and a boss never waits.
    pub(super) fn takes_turns(&self) -> bool {
        self.behavior == "melee_pursuit"
    }

    /// In the middle of something it must finish: a wind-up, a combo, a
    /// leap, a stance.
    pub(super) fn busy(&self) -> bool {
        self.windup_remaining > 0.0
            || self.combo_hit_pending.is_some()
            || self.jump.is_some()
            || self.stance.is_some()
    }
}

/// Deals the turns to strike out among the engaged enemies that fight up
/// close: the nearest have them, one busy striking keeps its own, and the
/// others are spread to both sides of the player to wait theirs.
pub(in crate::game) fn deal_the_turns(
    data: Res<GameData>,
    players: Query<&Transform, With<PlayerBody>>,
    mut enemies: Query<(Entity, &EnemyBody, &Transform, &mut EnemyMind), Without<DeadEnemy>>,
) {
    let Ok(player) = players.single() else {
        return;
    };
    let tactics = &data.enemies.tactics;
    let player_at = player.translation.truncate();
    let mut contenders = Vec::new();
    for (entity, enemy, transform, mut mind) in &mut enemies {
        if !(enemy.takes_turns() && enemy.engaged && enemy.health > 0.0) {
            mind.turn = true;
            continue;
        }
        let at = transform.translation.truncate();
        let natural_side = if at.x < player_at.x { -1.0 } else { 1.0 };
        // Nearer for keeping a turn it has, and nearest of all when it is in
        // the middle of using it.
        let score = if enemy.busy() && mind.turn {
            f32::NEG_INFINITY
        } else {
            at.distance(player_at) / H_WORLD_UNITS
                - if mind.turn { tactics.keep_turn_h } else { 0.0 }
        };
        let side = if mind.turn { natural_side } else { mind.side };
        contenders.push((entity, score, natural_side, side));
    }
    contenders.sort_by(|a, b| a.1.total_cmp(&b.1));
    let (striking, waiting) = contenders.split_at(contenders.len().min(tactics.max_attackers));
    // Those striking stand on their own side; the ones waiting fill in
    // whichever side has fewer, keeping their own unless it is the heavier
    // by more than one.
    let on_side = |side: f32, [left, right]: &mut [u8; 2]| -> u8 {
        let count = if side > 0.0 { right } else { left };
        *count += 1;
        *count - 1
    };
    let mut counts = [0u8; 2];
    for &(entity, _, natural_side, _) in striking {
        on_side(natural_side, &mut counts);
        if let Ok((_, _, _, mut mind)) = enemies.get_mut(entity) {
            mind.turn = true;
            mind.side = natural_side;
            mind.rank = 0;
        }
    }
    let mut waiting_counts = [0u8; 2];
    for &(entity, _, _, side) in waiting {
        let [left, right] = counts;
        let (own, other) = if side > 0.0 {
            (right, left)
        } else {
            (left, right)
        };
        let side = if own > other + 1 { -side } else { side };
        on_side(side, &mut counts);
        let rank = on_side(side, &mut waiting_counts);
        if let Ok((_, _, _, mut mind)) = enemies.get_mut(entity) {
            mind.turn = false;
            mind.side = side;
            mind.rank = rank;
        }
    }
}
