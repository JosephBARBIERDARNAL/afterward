//! Experience and levels: what a run leaves behind (`progression` of
//! `config/gameplay.yaml`).
//!
//! Every enemy killed is worth experience — its type's own `xp`, moved a
//! little either way and worth more the deeper into the run it falls — which
//! `stats.rs` counts through the run. Nothing is paid out until the run ends:
//! a run restarted or left from the pause menu pays nothing, and the Hub's
//! own room counts nothing.
//!
//! The saved game keeps only the experience earned in all; the level is
//! worked out from it here, so the curve may be retuned without stranding a
//! saved game. A level grows max health for every run that follows, and the
//! levels a milestone names pay on top of that.

use super::*;
use crate::data::{MilestoneConfig, ProgressionConfig};

/// What the run that just ended paid, which the screen it ends on plays out
/// (`run_end.rs`). A run that was not counted — a playtest, the test room —
/// leaves it empty.
#[derive(Resource, Default)]
pub(crate) struct RunReward {
    /// Experience the run's kills were worth in all.
    pub(crate) gained: u64,
    /// Where the saved game stood before the run was paid in, and after.
    pub(crate) from: Standing,
    pub(crate) to: Standing,
}

/// Pays the run that just ended into the saved game, and sets out what the
/// screen it ends on has to play. A run the stats did not count pays
/// nothing and writes nothing.
pub(super) fn pay_out_the_run(
    data: Res<GameData>,
    preferences: Res<PreferencesDir>,
    stats: Res<stats::PlayerStats>,
    mut save: ResMut<PlayerSave>,
    mut reward: ResMut<RunReward>,
) {
    let Some(run) = stats.ended.as_ref() else {
        *reward = RunReward::default();
        return;
    };
    let gained = run.fight.experience;
    let progression = &data.gameplay.progression;
    let before = save.slot().experience;
    *reward = RunReward {
        gained,
        from: progression.standing(before),
        to: progression.standing(before.saturating_add(gained)),
    };
    save.slot_mut().experience = before.saturating_add(gained);
    save.write(&preferences);
}

/// Where a saved game stands: its level, and how far into it the experience
/// reaches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Standing {
    /// Counted from 1, up to `max_level`.
    pub(crate) level: u16,
    /// Experience earned since the level was reached.
    pub(crate) into_level: u64,
    /// What this level costs to leave, 0 at the last one.
    pub(crate) level_costs: u64,
}

impl Standing {
    /// How full the bar stands, 0 to 1; full at the last level.
    pub(crate) fn fraction(self) -> f32 {
        if self.level_costs == 0 {
            return 1.0;
        }
        (self.into_level as f32 / self.level_costs as f32).clamp(0.0, 1.0)
    }

    /// The bar's reading: how far into the level, out of what it costs.
    pub(crate) fn reading(self) -> String {
        if self.level_costs == 0 {
            return String::from("MAX");
        }
        format!("{} / {}", self.into_level, self.level_costs)
    }
}

impl ProgressionConfig {
    /// What leaving level `level` costs, from 1; 0 at `max_level`, which is
    /// never left. The curve is nudged off the round numbers, the same way
    /// every time, so no level ever costs a flat 500 or 1000.
    pub(crate) fn level_cost(&self, level: u16) -> u64 {
        if level == 0 || level >= self.max_level {
            return 0;
        }
        let cost = &self.level_cost;
        let curve = cost.base + cost.step * f32::from(level - 1).powf(cost.power);
        let span = i64::from(cost.wobble) * 2 + 1;
        // A wobble drawn from the level itself: no clock, no random state, so
        // a level always costs what it cost yesterday.
        let wobble = i64::from(u32::from(level).wrapping_mul(2_654_435_761) % 1_000) % span
            - i64::from(cost.wobble);
        let mut nudged = (curve as i64 + wobble).max(1);
        while nudged % 10 == 0 {
            nudged += 1;
        }
        u64::try_from(nudged).unwrap_or(1)
    }

    /// Where `experience` earned in all leaves a saved game standing.
    pub(crate) fn standing(&self, experience: u64) -> Standing {
        let mut left = experience;
        let mut level = 1;
        while level < self.max_level {
            let cost = self.level_cost(level);
            if cost == 0 || left < cost {
                break;
            }
            left -= cost;
            level += 1;
        }
        Standing {
            level,
            into_level: if level >= self.max_level { 0 } else { left },
            level_costs: self.level_cost(level),
        }
    }

    /// The experience a saved game must hold in all to stand at `level`.
    #[cfg(test)]
    pub(crate) fn experience_for(&self, level: u16) -> u64 {
        (1..level.clamp(1, self.max_level))
            .map(|reached| self.level_cost(reached))
            .sum()
    }

    /// What one kill of `xp` in chapter `chapter` is worth, rolled.
    pub(crate) fn kill_experience(&self, xp: u32, chapter: u8, random: &mut RandomState) -> u32 {
        let jitter = self.kill_jitter;
        let rolled = if jitter == 0 {
            i64::from(xp)
        } else {
            let span = usize::try_from(jitter * 2 + 1).unwrap_or(1);
            let drawn = i64::try_from(random.index(span)).unwrap_or(0);
            i64::from(xp) + drawn - i64::from(jitter)
        };
        let deeper = 1.0 + self.chapter_step * f32::from(chapter.saturating_sub(1));
        let worth = (rolled.max(1) as f32 * deeper).round() as i64;
        u32::try_from(worth.max(1)).unwrap_or(u32::MAX)
    }

    /// How much max health a saved game at `level` carries into a run, over
    /// the player's own.
    pub(crate) fn max_health_bonus(&self, level: u16) -> f32 {
        self.per_level.max_health * f32::from(level.saturating_sub(1))
    }

    /// How many rerolls over the usual a saved game at `level` carries in.
    pub(crate) fn reroll_bonus(&self, level: u16) -> u8 {
        self.milestones
            .iter()
            .map(|milestone| milestone.reached_by(level) * u16::from(milestone.rerolls))
            .sum::<u16>()
            .try_into()
            .unwrap_or(u8::MAX)
    }

    /// What reaching `level` pays, as the screen a run ends on says it: the
    /// usual reward, and a milestone's on top where one falls here.
    pub(crate) fn rewards_of(&self, level: u16) -> Vec<String> {
        [self.per_level.label.clone()]
            .into_iter()
            .chain(
                self.milestones
                    .iter()
                    .filter(|milestone| milestone.falls_on(level))
                    .map(|milestone| milestone.label.clone()),
            )
            .collect()
    }
}

impl MilestoneConfig {
    /// Whether `level` is one of the levels this milestone pays at.
    fn falls_on(&self, level: u16) -> bool {
        self.every > 0 && level > 0 && level.is_multiple_of(self.every)
    }

    /// How many times this milestone has paid by `level`.
    fn reached_by(&self, level: u16) -> u16 {
        if self.every == 0 {
            return 0;
        }
        level / self.every
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn progression() -> ProgressionConfig {
        GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"))
            .expect("the game data should be valid")
            .gameplay
            .progression
    }

    #[test]
    fn the_climb_rises_level_by_level_and_never_costs_a_round_number() {
        let progression = progression();
        let costs = (1..progression.max_level)
            .map(|level| progression.level_cost(level))
            .collect::<Vec<_>>();
        assert!(
            costs.windows(2).all(|pair| pair.last() > pair.first()),
            "every level costs more than the one before it"
        );
        assert!(
            costs.iter().all(|cost| !cost.is_multiple_of(10)),
            "no level costs a round number: {costs:?}"
        );
        assert_eq!(
            progression.level_cost(progression.max_level),
            0,
            "the last level is never left"
        );
        // The shape asked for: a few hundred early, a couple of thousand late.
        let cost = |level| progression.level_cost(level);
        assert!((380..=420).contains(&cost(1)), "level 1 to 2: {}", cost(1));
        assert!(
            (1_450..=1_650).contains(&cost(44)),
            "level 44 to 45: {}",
            cost(44)
        );
    }

    #[test]
    fn experience_earned_in_all_says_where_a_game_stands() {
        let progression = progression();
        assert_eq!(
            progression.standing(0),
            Standing {
                level: 1,
                into_level: 0,
                level_costs: progression.level_cost(1),
            },
            "a game opens at level 1 with an empty bar"
        );
        let first = progression.level_cost(1);
        let standing = progression.standing(first - 1);
        assert_eq!(standing.level, 1);
        assert!(standing.fraction() > 0.99);
        assert_eq!(progression.standing(first).level, 2);
        assert_eq!(progression.standing(first).into_level, 0);
        assert_eq!(progression.standing(first + 7).into_level, 7);
        // Every level is reachable, and the last one holds whatever is over.
        for level in [2, 17, 45, progression.max_level] {
            let at = progression.experience_for(level);
            assert_eq!(progression.standing(at).level, level, "level {level}");
        }
        let maxed = progression.standing(progression.experience_for(progression.max_level) * 2);
        assert_eq!(maxed.level, progression.max_level);
        assert_eq!(maxed.fraction(), 1.0);
        assert_eq!(maxed.reading(), "MAX");
    }

    #[test]
    fn a_level_pays_max_health_and_a_milestone_pays_on_top() {
        let progression = progression();
        assert_eq!(progression.max_health_bonus(1), 0.0, "level 1 pays nothing");
        assert_eq!(
            progression.max_health_bonus(2),
            progression.per_level.max_health
        );
        let milestone = progression
            .milestones
            .first()
            .expect("a milestone is configured");
        assert_eq!(progression.reroll_bonus(milestone.every - 1), 0);
        assert_eq!(progression.reroll_bonus(milestone.every), milestone.rerolls);
        assert_eq!(
            progression.rewards_of(milestone.every).len(),
            2,
            "a milestone level says both of what it paid"
        );
        assert_eq!(progression.rewards_of(milestone.every - 1).len(), 1);
    }

    #[test]
    fn a_kill_is_worth_more_the_deeper_the_run_goes() {
        let progression = progression();
        let mut random = RandomState(7);
        let rolled = (0..200)
            .map(|_| progression.kill_experience(5, 1, &mut random))
            .collect::<Vec<_>>();
        assert!(
            rolled.iter().any(|xp| *xp != 5),
            "the exact amount is rolled: {rolled:?}"
        );
        assert!(
            rolled
                .iter()
                .all(|xp| (5 - progression.kill_jitter..=5 + progression.kill_jitter).contains(xp)),
            "and stays within the jitter: {rolled:?}"
        );
        let mut steady = RandomState(7);
        let shallow = progression.kill_experience(100, 1, &mut steady);
        let mut steady = RandomState(7);
        let deep = progression.kill_experience(100, 10, &mut steady);
        assert!(
            deep > shallow,
            "chapter 10: {deep} over chapter 1: {shallow}"
        );
    }
}
