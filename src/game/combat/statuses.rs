//! What the four powers leave on an enemy (`statuses:` of
//! `config/gameplay.yaml`):
//! - Fire burns, a tick of damage every `tick_s` while the burn lasts;
//! - Shock is instant: an arc leaping from body to body, or a bolt;
//! - Poison stacks, each stack a small tick, and passes on when its body dies;
//! - Frost chills, every stack slowing the body, and enough of them freeze it.
//!
//! A blow carries an `Infliction` (`blows.rs` puts it on the bodies it
//! reaches); what goes off beyond the body hit is a `Power` (`powers.rs`);
//! the statuses tick and are seen on the body in `status_ticks.rs`. Burn and
//! poison never touch armor: while a layer is up, their ticks wait.

use super::*;

/// One of the four powers, which is what a power's damage number and its
/// effects are drawn in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PowerKind {
    Fire,
    Shock,
    Poison,
    Frost,
}

impl PowerKind {
    /// What the stats count its damage under.
    pub(crate) fn stat_key(self) -> &'static str {
        match self {
            Self::Fire => "fire",
            Self::Shock => "shock",
            Self::Poison => "poison",
            Self::Frost => "frost",
        }
    }

    /// The colour of its path in `config/bonuses.yaml`.
    pub(crate) fn color(self, data: &GameData) -> Color {
        let path = match self {
            Self::Fire => BonusPath::Fire,
            Self::Shock => BonusPath::Shock,
            Self::Poison => BonusPath::Poison,
            Self::Frost => BonusPath::Frost,
        };
        Color::from(data.bonuses.paths[path].color)
    }

    /// The burst it goes off in, from `effects/vfx/`.
    pub(super) fn burst(self) -> &'static str {
        match self {
            Self::Fire => "vfx_lava_burst",
            Self::Shock => "vfx_electric_burst",
            Self::Poison => "vfx_toxic_burst",
            Self::Frost => "vfx_ice_shatter",
        }
    }
}

/// What a blow puts on every body it reaches, on top of its damage.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Infliction {
    /// Sets the body burning for this much a second.
    pub(crate) burn_dps: f32,
    pub(crate) poison_stacks: u8,
    pub(crate) chill: u8,
    /// An arc leaping from the body: its damage, and how many more bodies it
    /// jumps to after the first.
    pub(crate) arc: Option<(f32, u8)>,
    /// Lightning called down on the body.
    pub(crate) bolt_damage: f32,
    /// Flames bursting round the body, this far in H, burning every enemy
    /// they reach for `burn_dps` (Rising Flame).
    pub(crate) blast_radius_h: f32,
}

impl Infliction {
    /// What the blows of `trigger` carry: every owned bonus put on that move,
    /// each at the rarity it was taken at, added together.
    pub(crate) fn of_trigger(session: &RunSession, data: &GameData, trigger: BonusTrigger) -> Self {
        let mut inflicts = Self::default();
        for (bonus, rarity) in session.owned(data) {
            if bonus.trigger != Some(trigger) {
                continue;
            }
            let effect = |key| bonus.effect(rarity, key).unwrap_or_default();
            inflicts.burn_dps = inflicts.burn_dps.max(effect("burn_dps"));
            inflicts.poison_stacks += u8::try_from(effect("poison_stacks") as i64).unwrap_or(0);
            inflicts.chill += u8::try_from(effect("chill") as i64).unwrap_or(0);
            inflicts.bolt_damage += effect("bolt_damage");
            inflicts.blast_radius_h = inflicts.blast_radius_h.max(effect("blast_radius_h"));
            let arc = effect("arc_damage");
            if arc > 0.0 {
                let (damage, jumps) = inflicts.arc.unwrap_or_default();
                inflicts.arc = Some((
                    damage + arc,
                    jumps.max(u8::try_from(effect("arc_jumps") as i64).unwrap_or(0)),
                ));
            }
        }
        inflicts
    }

    /// Both together: the hotter burn, the stacks and the arcs added up.
    pub(crate) fn and(self, other: Self) -> Self {
        let arc = match (self.arc, other.arc) {
            (Some((a, x)), Some((b, y))) => Some((a + b, x.max(y))),
            (one, other) => one.or(other),
        };
        Self {
            burn_dps: self.burn_dps.max(other.burn_dps),
            poison_stacks: self.poison_stacks + other.poison_stacks,
            chill: self.chill + other.chill,
            arc,
            bolt_damage: self.bolt_damage + other.bolt_damage,
            blast_radius_h: self.blast_radius_h.max(other.blast_radius_h),
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// What touches the body itself, without what leaps or bursts off it.
    pub(super) fn on_the_body(self) -> Self {
        Self {
            arc: None,
            bolt_damage: 0.0,
            blast_radius_h: 0.0,
            ..self
        }
    }
}

/// What the run's bonuses make of the four powers, read once from them where
/// they are needed: the shared numbers of `statuses:` raised by the bonuses
/// that raise them.
pub(crate) struct Powers {
    pub(crate) burn_s: f32,
    pub(crate) stack_dps: f32,
    pub(crate) max_stacks: u8,
    pub(crate) poison_s: f32,
    pub(crate) slow_per_stack: f32,
    pub(crate) max_slow: f32,
    pub(crate) freeze_at: u8,
    pub(crate) freeze_s: f32,
    pub(crate) melt_s: f32,
    pub(crate) tick_s: f32,
    /// Inferno: burn never goes out, growing this much hotter a second.
    pub(crate) inferno_dps_per_s: Option<f32>,
    /// Stoke: how much hotter a hit makes a burn, and up to how much.
    pub(crate) stoke: (f32, f32),
    pub(crate) burning_damage: f32,
    pub(crate) frozen_damage: f32,
    pub(crate) damage_per_stack: f32,
    pub(crate) arc_reach: f32,
    pub(crate) extra_jumps: u8,
    pub(crate) arc_flinch_s: f32,
    /// Superconductor: shock on a frozen body, and the jumps it adds there.
    pub(crate) frozen_shock: (f32, u8),
    /// Plasma's burn and Toxic Current's stacks on whatever shock hits.
    pub(crate) shock_burns: f32,
    pub(crate) shock_poisons: u8,
    pub(crate) chilled_poison: f32,
    pub(crate) thermal_damage: f32,
    /// Volatile Toxins: damage a stack, and how far.
    pub(crate) volatile: (f32, f32),
    pub(crate) spread_count: u8,
    pub(crate) spread_reach: f32,
    pub(crate) pandemic_reach: Option<f32>,
    pub(crate) cold_reach: Option<f32>,
}

impl Powers {
    pub(crate) fn of(session: &RunSession, data: &GameData) -> Self {
        let statuses = &data.gameplay.statuses;
        let effect = |id: &str, key: &str| session.bonus_effect(data, id, key);
        let multiplier = |id: &str, key: &str| session.bonus_multiplier(data, id, key);
        let owned_then = |id: &str, value: f32| session.has_bonus(id).then_some(value);
        let superconductor = session.has_bonus("superconductor");
        Self {
            burn_s: statuses.burn.duration_s,
            stack_dps: statuses
                .poison
                .stack_dps
                .max(effect("venom_fists", "stack_dps")),
            max_stacks: statuses.poison.max_stacks.saturating_add(
                u8::try_from(effect("virulence", "extra_stacks") as i64).unwrap_or(0),
            ),
            poison_s: statuses.poison.duration_s
                * multiplier("virulence", "poison_duration_multiplier"),
            slow_per_stack: statuses
                .chill
                .slow_per_stack
                .max(effect("frost_fists", "slow_per_stack")),
            max_slow: statuses.chill.max_slow,
            freeze_at: statuses
                .chill
                .freeze_at
                .saturating_sub(
                    u8::try_from(effect("deep_cold", "fewer_stacks") as i64).unwrap_or(0),
                )
                .max(1),
            freeze_s: statuses.chill.freeze_s
                * multiplier("deep_cold", "freeze_duration_multiplier"),
            melt_s: statuses.chill.melt_s,
            tick_s: statuses.tick_s,
            inferno_dps_per_s: owned_then("inferno", effect("inferno", "inferno_dps_per_s")),
            stoke: (
                effect("stoke", "stoke_dps"),
                effect("stoke", "stoke_max_dps"),
            ),
            burning_damage: multiplier("kindling", "burning_damage_multiplier"),
            frozen_damage: multiplier("brittle", "frozen_damage_multiplier"),
            damage_per_stack: effect("necrosis", "damage_per_stack"),
            arc_reach: statuses.shock.reach_h * multiplier("conductor", "arc_reach_multiplier"),
            extra_jumps: u8::try_from(effect("conductor", "extra_jumps") as i64).unwrap_or(0),
            arc_flinch_s: statuses.shock.flinch_s.max(effect("overload", "stun_s")),
            frozen_shock: if superconductor {
                (
                    effect("superconductor", "frozen_shock_multiplier"),
                    u8::try_from(effect("superconductor", "extra_jumps") as i64).unwrap_or(0),
                )
            } else {
                (1.0, 0)
            },
            shock_burns: effect("plasma", "burn_dps"),
            shock_poisons: u8::try_from(effect("toxic_current", "poison_stacks") as i64)
                .unwrap_or(0),
            chilled_poison: multiplier("cold_venom", "chilled_poison_multiplier"),
            thermal_damage: effect("thermal_shock", "thermal_damage"),
            volatile: (
                effect("volatile_toxins", "damage_per_stack"),
                effect("volatile_toxins", "blast_radius_h"),
            ),
            spread_count: (u8::try_from(effect("contagion", "spread_count") as i64).unwrap_or(0))
                .max(1),
            spread_reach: statuses.poison.spread_radius_h
                * multiplier("contagion", "spread_reach_multiplier"),
            pandemic_reach: owned_then("pandemic", effect("pandemic", "spread_radius_h")),
            cold_reach: owned_then("absolute_zero", effect("absolute_zero", "aura_radius_h")),
        }
    }

    /// What shock adds to a body it hits: Plasma's burn and Toxic
    /// Current's poison.
    pub(super) fn shock_inflicts(&self) -> Infliction {
        Infliction {
            burn_dps: self.shock_burns,
            poison_stacks: self.shock_poisons,
            ..default()
        }
    }

    /// How much harder an ordinary hit lands on a body carrying `statuses`.
    pub(crate) fn hit_multiplier(&self, statuses: &Statuses) -> f32 {
        let burning = if statuses.burning() {
            self.burning_damage
        } else {
            1.0
        };
        let frozen = if statuses.frozen() {
            self.frozen_damage
        } else {
            1.0
        };
        burning * frozen * (1.0 + self.damage_per_stack * f32::from(statuses.poison))
    }
}

/// What a body carries of the four powers. Shock leaves nothing: it is
/// spent the moment it lands.
#[derive(Clone, Debug, Default)]
pub(crate) struct Statuses {
    pub(crate) burn_dps: f32,
    pub(crate) burn_s: f32,
    /// The strongest burn put on the body since it caught fire: what Stoke
    /// heats it above, never more than `stoke_max_dps` over it.
    pub(crate) burn_base: f32,
    pub(crate) poison: u8,
    pub(crate) poison_s: f32,
    pub(crate) chill: u8,
    /// Until the next stack of chill melts away.
    pub(crate) melt_s: f32,
    pub(crate) frozen_s: f32,
    /// Until the next tick of burn and poison.
    pub(crate) tick_s: f32,
    /// Until Pandemic and Absolute Zero next pass something on.
    pub(crate) spread_s: f32,
    /// The status colour laid over the body last frame, if any.
    pub(crate) tinted: bool,
}

/// What putting statuses on a body set off, which the blow that put them
/// on releases.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Reaction {
    Froze,
    /// Thermal Shock: fire and frost met on the body.
    Thermal,
    /// Volatile Toxins: fire met poison, and the stacks went up with it.
    Volatile(u8),
}

impl Statuses {
    pub(crate) fn burning(&self) -> bool {
        self.burn_s > 0.0
    }

    /// Sets the body burning at `burn_dps` at least, for the burn's whole
    /// time: what fire on the floor does to whoever stands in it, every
    /// frame, without being a hit (it stokes nothing and sets nothing off).
    pub(super) fn kindle(&mut self, burn_dps: f32, powers: &Powers) {
        self.burn_base = self.burn_base.max(burn_dps);
        self.burn_dps = self.burn_dps.max(burn_dps);
        self.burn_s = self.burn_s.max(powers.burn_s);
    }

    pub(crate) fn frozen(&self) -> bool {
        self.frozen_s > 0.0
    }

    /// How fast the body does everything, chilled: walking, winding up and
    /// recovering alike. A frozen body does nothing at all.
    pub(crate) fn pace(&self, powers: &Powers) -> f32 {
        if self.frozen() {
            return 0.0;
        }
        1.0 - (powers.slow_per_stack * f32::from(self.chill)).min(powers.max_slow)
    }

    /// Puts `inflicts` on the body. A body with armor up is slowed but never
    /// frozen; what it is set burning or poisoned with waits for its armor.
    pub(super) fn inflict(
        &mut self,
        inflicts: Infliction,
        powers: &Powers,
        armored: bool,
    ) -> Vec<Reaction> {
        let mut reactions = Vec::new();
        if inflicts.burn_dps > 0.0 {
            if self.frozen() && powers.thermal_damage > 0.0 {
                reactions.push(Reaction::Thermal);
            }
            if self.poison > 0 && powers.volatile.0 > 0.0 {
                reactions.push(Reaction::Volatile(self.poison));
                self.poison = 0;
            }
            if self.burning() {
                // A hit on a burning body stokes it, up to `most` over the
                // strongest burn put on it; a burn already hotter (Inferno)
                // is left as it is.
                let (stoke, most) = powers.stoke;
                let ceiling = self.burn_base.max(inflicts.burn_dps) + most;
                self.burn_dps = self.burn_dps.max((self.burn_dps + stoke).min(ceiling));
            }
            self.kindle(inflicts.burn_dps, powers);
        }
        if inflicts.poison_stacks > 0 {
            self.poison = (self.poison + inflicts.poison_stacks).min(powers.max_stacks);
            self.poison_s = powers.poison_s;
        }
        if inflicts.chill > 0 && !self.frozen() {
            self.chill = self.chill.saturating_add(inflicts.chill);
            self.melt_s = powers.melt_s;
            if self.chill >= powers.freeze_at && !armored {
                self.chill = 0;
                self.frozen_s = powers.freeze_s;
                reactions.push(Reaction::Froze);
                if self.burning() && powers.thermal_damage > 0.0 {
                    reactions.push(Reaction::Thermal);
                }
            }
        }
        reactions
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::BonusRarity;
    use std::path::Path;

    #[test]
    fn chill_freezes_a_body_with_no_armor_up_and_powers_meet_on_it() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let session = RunSession {
            owned_bonuses: vec![
                BonusPick::new("thermal_shock", BonusRarity::Epic),
                BonusPick::new("volatile_toxins", BonusRarity::Epic),
                BonusPick::new("stoke", BonusRarity::Rare),
            ],
            ..default()
        };
        let powers = Powers::of(&session, &data);
        let chill = |stacks| Infliction {
            chill: stacks,
            ..default()
        };
        let burn = Infliction {
            burn_dps: 5.0,
            ..default()
        };

        let mut armored = Statuses::default();
        armored.inflict(chill(powers.freeze_at), &powers, true);
        assert!(!armored.frozen(), "a body with armor up is only slowed");
        assert!(armored.pace(&powers) < 1.0);

        let mut body = Statuses::default();
        let reactions = body.inflict(chill(powers.freeze_at), &powers, false);
        assert_eq!(reactions, [Reaction::Froze]);
        assert!(body.frozen() && body.chill == 0, "the chill is spent");
        assert_eq!(body.pace(&powers), 0.0, "a frozen body does nothing");
        assert_eq!(
            body.inflict(burn, &powers, false),
            [Reaction::Thermal],
            "fire on a frozen body is Thermal Shock"
        );

        // Stoke: a hit on a burning body makes it hotter, up to its most
        // over the burn put on it, however many hits land.
        let before = body.burn_dps;
        body.inflict(burn, &powers, false);
        assert!(body.burn_dps > before);
        for _ in 0..100 {
            body.inflict(burn, &powers, false);
        }
        assert_eq!(body.burn_dps, burn.burn_dps + powers.stoke.1);
        // Fire on the floor keeps a body burning without stoking it.
        let mut standing = Statuses::default();
        for _ in 0..100 {
            standing.kindle(burn.burn_dps, &powers);
        }
        assert_eq!(standing.burn_dps, burn.burn_dps);

        let mut poisoned = Statuses {
            poison: 3,
            ..default()
        };
        assert_eq!(
            poisoned.inflict(burn, &powers, false),
            [Reaction::Volatile(3)],
            "fire on poison sets it off"
        );
        assert_eq!(poisoned.poison, 0, "and the stacks go up with it");
    }
}
