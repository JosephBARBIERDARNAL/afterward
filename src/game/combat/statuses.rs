//! What the two powers leave on an enemy (`statuses:` of
//! `config/gameplay.yaml`):
//! - Fire burns, a tick of damage every `tick_s` while the burn lasts;
//! - Shock is instant: an arc leaping from body to body, or a bolt.
//!
//! A blow carries an `Infliction` (`blows.rs` puts it on the bodies it
//! reaches); what goes off beyond the body hit is a `Power` (`powers.rs`);
//! the burn ticks and is seen on the body in `status_ticks.rs`. A burn
//! never touches armor: while a layer is up, its ticks wait.

use super::*;

/// One of the two powers, which is what a power's damage number and its
/// effects are drawn in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PowerKind {
    Fire,
    Shock,
}

impl PowerKind {
    /// What the stats count its damage under.
    pub(crate) fn stat_key(self) -> &'static str {
        match self {
            Self::Fire => "fire",
            Self::Shock => "shock",
        }
    }

    /// The colour of its path in `config/bonuses.yaml`.
    pub(crate) fn color(self, data: &GameData) -> Color {
        let path = match self {
            Self::Fire => BonusPath::Fire,
            Self::Shock => BonusPath::Shock,
        };
        Color::from(data.bonuses.paths[path].color)
    }

    /// The burst it goes off in, from `effects/vfx/`.
    pub(super) fn burst(self) -> &'static str {
        match self {
            Self::Fire => "vfx_lava_burst",
            Self::Shock => "vfx_electric_burst",
        }
    }
}

/// What a blow puts on every body it reaches, on top of its damage.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Infliction {
    /// Sets the body burning for this much a second.
    pub(crate) burn_dps: f32,
    /// An arc leaping from the body: its damage, and how many more bodies it
    /// jumps to after the first.
    pub(crate) arc: Option<(f32, u8)>,
    /// Lightning called down on the body.
    pub(crate) bolt_damage: f32,
    /// Flames bursting round the body, this far in H, burning every enemy
    /// they reach for `burn_dps` (Fire Fists, brimming).
    pub(crate) blast_radius_h: f32,
}

impl Infliction {
    /// What a blow from `source` carries: the bonuses put on the move it was
    /// thrown as, and on a combo's last hit those put on it too.
    pub(crate) fn of_blow(session: &RunSession, data: &GameData, source: BlowSource) -> Self {
        let Some(slot) = source.slot() else {
            return Self::default();
        };
        let inflicts = Self::of_trigger(session, data, BonusTrigger::Move(slot));
        if matches!(source, BlowSource::Attack { last: true, .. }) {
            inflicts.and(Self::of_trigger(session, data, BonusTrigger::ThirdHit))
        } else {
            inflicts
        }
    }

    /// What the blows of `trigger` carry: every owned bonus put on it, each
    /// at the rarity it was taken at, added together.
    fn of_trigger(session: &RunSession, data: &GameData, trigger: BonusTrigger) -> Self {
        let mut inflicts = Self::default();
        for (bonus, rarity) in session.owned(data) {
            if bonus.trigger != Some(trigger) {
                continue;
            }
            let effect = |key| bonus.effect(rarity, key).unwrap_or_default();
            inflicts.burn_dps = inflicts.burn_dps.max(effect("burn_dps"));
            inflicts.bolt_damage += effect("bolt_damage");
            // Fire Fists at its rarest: brimming, its fire catches the
            // bodies round the one hit.
            if session.brimming(data) {
                inflicts.blast_radius_h = inflicts.blast_radius_h.max(effect("spread_h"));
            }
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

    /// Both together: the hotter burn, and the arcs added up.
    pub(crate) fn and(self, other: Self) -> Self {
        let arc = match (self.arc, other.arc) {
            (Some((a, x)), Some((b, y))) => Some((a + b, x.max(y))),
            (one, other) => one.or(other),
        };
        Self {
            burn_dps: self.burn_dps.max(other.burn_dps),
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

/// What the run's bonuses make of the two powers, read once from them where
/// they are needed: the shared numbers of `statuses:` raised by the bonuses
/// that raise them.
pub(crate) struct Powers {
    pub(crate) burn_s: f32,
    pub(crate) tick_s: f32,
    /// Inferno, brimming: burn never goes out, growing this much hotter a
    /// second.
    pub(crate) inferno_dps_per_s: Option<f32>,
    /// Banked Coals, while enough dust is held: how much harder a hit lands
    /// on a burning body.
    pub(crate) burning_damage: f32,
    pub(crate) arc_reach: f32,
    pub(crate) extra_jumps: u8,
    pub(crate) arc_flinch_s: f32,
    /// Plasma's burn on whatever shock hits.
    pub(crate) shock_burns: f32,
}

impl Powers {
    pub(crate) fn of(session: &RunSession, data: &GameData) -> Self {
        let statuses = &data.gameplay.statuses;
        let effect = |id: &str, key: &str| session.bonus_effect(data, id, key);
        let multiplier = |id: &str, key: &str| session.bonus_multiplier(data, id, key);
        let banked =
            session.dust >= effect("banked_coals", "threshold") * session.dust_capacity(data);
        Self {
            burn_s: statuses.burn.duration_s,
            tick_s: statuses.tick_s,
            inferno_dps_per_s: (session.has_bonus("inferno") && session.brimming(data))
                .then(|| effect("inferno", "inferno_dps_per_s")),
            burning_damage: if banked {
                multiplier("banked_coals", "burning_damage_multiplier")
            } else {
                1.0
            },
            arc_reach: statuses.shock.reach_h * multiplier("conductor", "arc_reach_multiplier"),
            extra_jumps: u8::try_from(effect("conductor", "extra_jumps") as i64).unwrap_or(0),
            arc_flinch_s: statuses.shock.flinch_s,
            shock_burns: effect("plasma", "burn_dps"),
        }
    }

    /// What shock adds to a body it hits: Plasma's burn.
    pub(super) fn shock_inflicts(&self) -> Infliction {
        Infliction {
            burn_dps: self.shock_burns,
            ..default()
        }
    }

    /// How much harder an ordinary hit lands on a body carrying `statuses`.
    pub(crate) fn hit_multiplier(&self, statuses: &Statuses) -> f32 {
        if statuses.burning() {
            self.burning_damage
        } else {
            1.0
        }
    }
}

/// What a body carries of the two powers. Shock leaves nothing: it is
/// spent the moment it lands.
#[derive(Clone, Debug, Default)]
pub(crate) struct Statuses {
    pub(crate) burn_dps: f32,
    pub(crate) burn_s: f32,
    /// The strongest burn put on the body since it caught fire: what Pyre
    /// heats it above, never more than `stoke_max_dps` over it.
    pub(crate) burn_base: f32,
    /// Until the next tick of burn.
    pub(crate) tick_s: f32,
    /// The status colour laid over the body last frame, if any.
    pub(crate) tinted: bool,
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

    /// Puts `inflicts` on the body; what it is set burning with waits for
    /// its armor.
    pub(super) fn inflict(&mut self, inflicts: Infliction, powers: &Powers) {
        if inflicts.burn_dps > 0.0 {
            self.kindle(inflicts.burn_dps, powers);
        }
    }

    /// Pyre: makes a burn `stoke` hotter, up to `most` over the strongest
    /// burn put on the body (a burn already hotter, Inferno's, is left as it
    /// is), and lights it again for its whole time.
    pub(super) fn stoke(&mut self, stoke: f32, most: f32, powers: &Powers) {
        let ceiling = self.burn_base + most;
        self.burn_dps = self.burn_dps.max((self.burn_dps + stoke).min(ceiling));
        self.burn_s = self.burn_s.max(powers.burn_s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::BonusRarity;
    use std::path::Path;

    #[test]
    fn pyre_stokes_a_burn_up_to_its_most_and_fire_on_the_floor_only_keeps_it_lit() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid");
        let session = RunSession {
            owned_bonuses: vec![BonusPick::new("pyre", BonusRarity::Rare)],
            ..default()
        };
        let powers = Powers::of(&session, &data);
        let burn = Infliction {
            burn_dps: 5.0,
            ..default()
        };
        let stoke = session.bonus_effect(&data, "pyre", "stoke_dps");
        let most = session.bonus_effect(&data, "pyre", "stoke_max_dps");

        // A hit only lights a burn again; Pyre makes it hotter, up to its
        // most over the burn put on it, however often it stokes.
        let mut body = Statuses::default();
        body.inflict(burn, &powers);
        body.inflict(burn, &powers);
        assert_eq!(body.burn_dps, burn.burn_dps);
        body.stoke(stoke, most, &powers);
        assert!(body.burn_dps > burn.burn_dps);
        for _ in 0..100 {
            body.stoke(stoke, most, &powers);
        }
        assert_eq!(body.burn_dps, burn.burn_dps + most);
        // Fire on the floor keeps a body burning without stoking it.
        let mut standing = Statuses::default();
        for _ in 0..100 {
            standing.kindle(burn.burn_dps, &powers);
        }
        assert_eq!(standing.burn_dps, burn.burn_dps);
    }
}
