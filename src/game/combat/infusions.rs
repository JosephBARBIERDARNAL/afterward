//! The kinds of dust a move is infused with (`infusions` of
//! `config/bonuses.yaml`, seen as `dust_kinds` of `config/gameplay.yaml`).
//! A blow thrown as a move carries the kind that move holds, at its level
//! and with the run's upgrades of the kind (`Carried`), and each uses the
//! hero's dust its own way:
//! - Fast spends a little often: the hit jumps on from body to body
//!   (`DustJump`, `jump_the_dust`), each jump paying its own cost.
//! - Heavy spends a lot at once: the blow pays as it lands, then throws the
//!   bodies back, staggers them and breaks more of their armor
//!   (`blows.rs`).
//! - Eating builds it over time: the dust clings to the body (`DustOn`)
//!   and erodes it, feeding the hero as it eats (`erode_the_clinging`).
//!
//! Two kinds meeting on one body make a combo, once the run holds it:
//! Contagion spreads the erosion along Fast's jumps, Crumble makes an
//! eroding body fall apart under Heavy, and Battering throws back every
//! body Fast jumps to.

use super::{
    blows::{Blow, BlowSource, LandingResources, MeleeEnemiesQuery, land_the_blow},
    dust,
    flecks::{FLECK_Z, FleckLook, FleckMotion, fleck, scatter},
    kind_effects, *,
};

/// What a blow carries of the kind its move holds, numbered for the level
/// held and the run's upgrades of the kind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Carried {
    Fast(Jumps),
    Heavy(Shove),
    Eating(Erosion),
}

/// Fast Dust: how many times a hit jumps on, what each jump deals, how far
/// it reaches (in H) and what it costs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Jumps {
    pub(crate) jumps: u8,
    pub(crate) damage: f32,
    pub(crate) reach_h: f32,
    pub(crate) cost: f32,
}

/// Heavy Dust: what it costs a blow, how much faster it throws a body back
/// (H a second), how long it staggers it, and how many more layers of
/// armor it breaks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shove {
    pub(crate) cost: f32,
    pub(crate) knockback_h_s: f32,
    pub(crate) stagger_s: f32,
    pub(crate) armor_break: u8,
}

/// Eating Dust clinging to a body: what it erodes a second, for how much
/// longer, and what it feeds the hero a second.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Erosion {
    pub(crate) dps: f32,
    pub(crate) left_s: f32,
    pub(crate) dust_per_s: f32,
}

impl Erosion {
    /// What it has left to deal.
    pub(crate) fn left(self) -> f32 {
        self.dps * self.left_s.max(0.0)
    }
}

impl Carried {
    /// What the blows thrown as `slot` carry: the kind it holds, at its
    /// level, with the run's upgrades of the kind.
    pub(crate) fn on(session: &RunSession, data: &GameData, slot: MoveSlot) -> Option<Self> {
        let (kind, level) = session.infusion(data, slot)?;
        let numbers = &data.bonuses.infusions.kinds[kind];
        let at = |key: &str| numbers.effect(level, key);
        let times = |id: &str, key: &str| session.bonus_multiplier(data, id, key);
        let count = |value: f32| u8::try_from(value.round() as i64).unwrap_or(0);
        Some(match kind {
            DustKind::Fast => Self::Fast(Jumps {
                jumps: count(at("jumps") + session.bonus_effect(data, "forking", "extra_jumps")),
                damage: at("jump_damage"),
                reach_h: at("reach_h") * times("quicksilver", "reach_multiplier"),
                cost: at("jump_cost") * times("quicksilver", "cost_multiplier"),
            }),
            DustKind::Heavy => Self::Heavy(Shove {
                cost: at("cost") * times("dense", "cost_multiplier"),
                knockback_h_s: at("knockback_h_s") * times("bedrock", "knockback_multiplier"),
                stagger_s: at("stagger_s") * times("bedrock", "stagger_multiplier"),
                armor_break: count(at("armor_break")),
            }),
            DustKind::Eating => Self::Eating(Erosion {
                dps: at("erode_dps") * times("gnawing", "erode_multiplier"),
                left_s: at("erode_s") * times("gnawing", "duration_multiplier"),
                dust_per_s: at("dust_per_s") * times("gorging", "feed_multiplier"),
            }),
        })
    }

    /// The kind the move `slot` holds, if the dust held pays for it to do
    /// anything: what the move is seen thrown with.
    pub(super) fn afforded(
        session: &RunSession,
        data: &GameData,
        slot: MoveSlot,
    ) -> Option<DustKind> {
        let cost = match Self::on(session, data, slot)? {
            Self::Fast(jumps) => jumps.cost,
            Self::Heavy(shove) => shove.cost,
            Self::Eating(_) => 0.0,
        };
        (session.dust + 0.01 >= cost)
            .then(|| session.infusion(data, slot).map(|(kind, _)| kind))
            .flatten()
    }

    /// The dust the kind `slot` holds needs to do all it can, as far as what
    /// is held goes: none if that pays for nothing.
    pub(super) fn set_aside(session: &RunSession, data: &GameData, slot: MoveSlot) -> f32 {
        if Self::afforded(session, data, slot).is_none() {
            return 0.0;
        }
        match Self::on(session, data, slot) {
            Some(Self::Fast(jumps)) => (jumps.cost * f32::from(jumps.jumps)).min(session.dust),
            Some(Self::Heavy(shove)) => shove.cost.min(session.dust),
            Some(Self::Eating(_)) | None => 0.0,
        }
    }

    /// What a blow from `source` carries as it first reaches a body at
    /// `at`. Heavy pays its dust there, all of it at once: without enough,
    /// the blow carries nothing.
    pub(super) fn paid_for(
        commands: &mut Commands,
        data: &GameData,
        session: &mut RunSession,
        slot: Option<MoveSlot>,
        at: Vec2,
    ) -> Option<Self> {
        let carried = Self::on(session, data, slot?)?;
        match carried {
            Self::Heavy(shove) => dust::spend(commands, session, shove.cost, at).then_some(carried),
            _ => Some(carried),
        }
    }
}

/// What dust clings to a body: Eating Dust eroding it, and how that is
/// seen.
#[derive(Clone, Debug, Default)]
pub(crate) struct DustOn {
    pub(crate) erosion: Option<Erosion>,
    /// Until the erosion next deals its damage.
    pub(crate) tick_s: f32,
    /// Grains of the body owed to the air.
    grains_owed: f32,
    /// Whether the erosion's tint was laid over the body last frame.
    pub(crate) tinted: bool,
}

impl DustOn {
    pub(crate) fn eroding(&self) -> bool {
        self.erosion.is_some()
    }

    /// Eating Dust catches the body: a stronger cling replaces a weaker
    /// one, a weaker one only makes it last as long as itself. A fresh one
    /// first deals its damage `tick_s` on.
    pub(crate) fn cling(&mut self, fresh: Erosion, tick_s: f32) {
        self.erosion = Some(match self.erosion {
            None => {
                self.tick_s = tick_s;
                fresh
            }
            Some(held) if fresh.dps > held.dps => Erosion {
                left_s: fresh.left_s.max(held.left_s),
                ..fresh
            },
            Some(held) => Erosion {
                left_s: held.left_s.max(fresh.left_s),
                ..held
            },
        });
    }
}

/// A Fast hit jumping on from the body it landed on.
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct DustJump {
    pub(crate) from: Entity,
    pub(crate) at: Vec2,
    pub(crate) jumps: Jumps,
}

/// The colour a kind is drawn in.
pub(crate) fn kind_color(data: &GameData, kind: DustKind) -> Color {
    Color::from(data.bonuses.infusions.kinds[kind].color)
}

/// Heavy Dust or Battering throwing a body the way `away` points (-1 or 1)
/// and holding it staggered, stars over its head while it reels. A boss
/// stands its ground.
pub(super) fn shove(
    commands: &mut Commands,
    (data, sheets): (&GameData, &SpriteSheets),
    (enemy, sprite, animation): (&mut EnemyBody, &mut Sprite, &mut AnimatedSprite),
    (body, away): (Rect, f32),
    (knockback_h_s, stagger_s): (f32, f32),
) {
    if enemy.health <= 0.0 || enemy.behavior == "boss" {
        return;
    }
    enemy.knockback_velocity = away * (enemy.knockback_velocity.abs() + knockback_h_s);
    enemy.hurt_timer = enemy.hurt_timer.max(stagger_s);
    enemy.windup_remaining = 0.0;
    enemy.combo_hit_pending = None;
    enemy.stance = None;
    set_enemy_animation(sprite, animation, sheets, &enemy.type_id, "hurt");
    play_effect_over(
        commands,
        sheets,
        "vfx_stunned",
        Vec3::new(body.center().x, body.max.y + 0.2 * H_WORLD_UNITS, 8.0),
        data.gameplay.dust_kinds.heavy.stars_h,
        stagger_s,
        false,
    );
}

/// The dust of the dash put on a body it passes through, `away` the way
/// it went: Fast jumps on from it, Heavy (paid for here) throws it back,
/// staggers it and breaks its armor, Eating clings to it.
pub(super) fn touch(
    commands: &mut Commands,
    (data, sheets): (&GameData, &SpriteSheets),
    (session, sounds): (&mut RunSession, &mut SoundQueue),
    enemies: &mut MeleeEnemiesQuery,
    (entity, body, away): (Entity, Rect, f32),
) {
    let middle = body.center();
    let Ok((_, mut enemy, _, mut sprite, mut animation)) = enemies.get_mut(entity) else {
        return;
    };
    match Carried::paid_for(commands, data, session, Some(MoveSlot::Dash), middle) {
        Some(Carried::Fast(jumps)) => {
            kind_effects::land_on(commands, (data, sheets), DustKind::Fast, middle, 1.0);
            commands.write_message(DustJump {
                from: entity,
                at: middle,
                jumps,
            });
        }
        Some(Carried::Heavy(shoved)) => {
            kind_effects::slam_on(commands, (data, sheets), body);
            sounds.push_at(SoundCue::DustReleaseBoom, middle.x);
            enemy.armor = enemy.armor.saturating_sub(shoved.armor_break);
            enemy.engaged = true;
            shove(
                commands,
                (data, sheets),
                (&mut enemy, &mut sprite, &mut animation),
                (body, away),
                (shoved.knockback_h_s, shoved.stagger_s),
            );
        }
        Some(Carried::Eating(erosion)) => {
            enemy
                .dust_on
                .cling(erosion, data.gameplay.dust_kinds.eating.tick_s);
            enemy.engaged = true;
            kind_effects::land_on(commands, (data, sheets), DustKind::Eating, middle, 1.0);
        }
        None => {}
    }
}

/// The bodies still standing, each with its middle and its hurtbox.
fn living(enemies: &MeleeEnemiesQuery) -> Vec<(Entity, Vec2, Rect)> {
    enemies
        .iter()
        .filter(|(_, enemy, ..)| enemy.health > 0.0 && !enemy.untouchable())
        .map(|(entity, enemy, transform, ..)| {
            let body = enemy.hurtbox(transform);
            (entity, body.center(), body)
        })
        .collect()
}

#[derive(SystemParam)]
pub(in crate::game) struct InfusionResources<'w> {
    time: Res<'w, Time>,
    data: Res<'w, GameData>,
    session: ResMut<'w, RunSession>,
    random: ResMut<'w, RandomState>,
    sheets: Res<'w, SpriteSheets>,
    sounds: ResMut<'w, SoundQueue>,
}

/// Fast Dust jumps on from the body a hit landed on the frame before: each
/// time to the nearest body in sight within reach it has not reached yet,
/// paying its cost, until its jumps or the dust run out. A jump is seen as
/// a streak snapping from body to body. Contagion carries the
/// erosion of the body it leaves on to the one it reaches; Battering throws
/// that one back.
pub(in crate::game) fn jump_the_dust(
    mut commands: Commands,
    resources: InfusionResources,
    mut jumps: MessageReader<DustJump>,
    mut players: Query<&mut PlayerBody, Without<EnemyBody>>,
    mut enemies: MeleeEnemiesQuery,
    platforms: Query<&PlatformSurface>,
    mut seed: Local<u32>,
) {
    let InfusionResources {
        data,
        mut session,
        mut random,
        sheets,
        mut sounds,
        ..
    } = resources;
    let Ok(mut player) = players.single_mut() else {
        jumps.clear();
        return;
    };
    let set_off = jumps.read().copied().collect::<Vec<_>>();
    if set_off.is_empty() || session.fight_won(&data) || player.dying_s.is_some() {
        return;
    }
    let platforms = Platforms(platforms.iter().collect());
    let look = &data.gameplay.dust_kinds;
    let spread = session.bonus_effect(&data, "contagion", "spread_share");
    let battering = session.has_bonus("battering").then(|| {
        (
            session.bonus_effect(&data, "battering", "knockback_h_s"),
            session.bonus_effect(&data, "battering", "stagger_s"),
        )
    });
    for DustJump { from, at, jumps } in set_off {
        let reach = jumps.reach_h * H_WORLD_UNITS;
        let mut reached = vec![from];
        let (mut leaving, mut at) = (from, at);
        for _ in 0..jumps.jumps {
            let next = living(&enemies)
                .into_iter()
                .filter(|(entity, middle, _)| {
                    !reached.contains(entity)
                        && middle.distance(at) <= reach
                        && !platforms.blocks_sight(at, *middle)
                })
                .min_by(|a, b| a.1.distance(at).total_cmp(&b.1.distance(at)));
            let Some((entity, middle, body)) = next else {
                break;
            };
            if !dust::spend(&mut commands, &mut session, jumps.cost, at) {
                break;
            }
            sounds.push_at(SoundCue::Electricity, middle.x);
            let erosion = enemies
                .get(leaving)
                .ok()
                .and_then(|(_, enemy, ..)| enemy.dust_on.erosion)
                .filter(|_| spread > 0.0);
            // Seen: the dust snapping from one body to the next, the
            // erosion it carries riding it, and bursting where it lands.
            kind_effects::snap(
                &mut commands,
                (&data, &sheets),
                (at, middle),
                erosion.is_some(),
                &mut seed,
            );
            kind_effects::land_on(&mut commands, (&data, &sheets), DustKind::Fast, middle, 1.0);
            land_the_blow(
                LandingResources {
                    commands: &mut commands,
                    data: &data,
                    session: &mut session,
                    random: &mut random,
                    sheets: &sheets,
                    sounds: &mut sounds,
                },
                &mut player,
                Blow {
                    area: body,
                    from_x: at.x,
                    source: BlowSource::Jump,
                    damage: jumps.damage,
                    flinch_s: look.fast.flinch_s,
                    target: Some(entity),
                    boost: 1.0,
                    armor_break: 1,
                },
                &mut enemies,
            );
            if let Ok((_, mut enemy, _, mut sprite, mut animation)) = enemies.get_mut(entity) {
                if let Some(erosion) = erosion
                    && enemy.health > 0.0
                {
                    enemy.dust_on.cling(
                        Erosion {
                            dps: erosion.dps * spread,
                            dust_per_s: erosion.dust_per_s * spread,
                            ..erosion
                        },
                        look.eating.tick_s,
                    );
                    kind_effects::land_on(
                        &mut commands,
                        (&data, &sheets),
                        DustKind::Eating,
                        middle,
                        1.0,
                    );
                }
                if let Some(shoved) = battering {
                    let away = if middle.x < at.x { -1.0 } else { 1.0 };
                    shove(
                        &mut commands,
                        (&data, &sheets),
                        (&mut enemy, &mut sprite, &mut animation),
                        (body, away),
                        shoved,
                    );
                    kind_effects::weigh_on(&mut commands, (&data, &sheets), body, 0.8);
                }
            }
            reached.push(entity);
            (leaving, at) = (entity, middle);
        }
    }
}

/// Eating Dust erodes the bodies it clings to: every `tick_s` it deals its
/// damage (never to armor) and feeds the hero, the dust drawn in from the
/// body; and it lets go once its time is up. A won fight or a dying hero
/// shakes it all off.
pub(in crate::game) fn erode_the_clinging(
    mut commands: Commands,
    resources: InfusionResources,
    mut players: Query<&mut PlayerBody, Without<EnemyBody>>,
    mut enemies: MeleeEnemiesQuery,
) {
    let InfusionResources {
        time,
        data,
        mut session,
        mut random,
        sheets,
        mut sounds,
    } = resources;
    let Ok(mut player) = players.single_mut() else {
        return;
    };
    if session.fight_won(&data) || player.dying_s.is_some() {
        for (_, mut enemy, ..) in enemies.iter_mut() {
            enemy.dust_on.erosion = None;
        }
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let tick_s = data.gameplay.dust_kinds.eating.tick_s;
    let mut ticks = Vec::new();
    for (entity, mut enemy, transform, ..) in enemies.iter_mut() {
        let Some(mut erosion) = enemy.dust_on.erosion.filter(|_| enemy.health > 0.0) else {
            continue;
        };
        erosion.left_s -= dt;
        enemy.dust_on.tick_s -= dt;
        if enemy.dust_on.tick_s <= 0.0 {
            enemy.dust_on.tick_s += tick_s;
            if enemy.armor == 0 {
                ticks.push((
                    entity,
                    enemy.hurtbox(&transform),
                    erosion.dps * tick_s,
                    erosion.dust_per_s * tick_s,
                ));
            }
        }
        enemy.dust_on.erosion = (erosion.left_s > 0.0).then_some(erosion);
    }
    for (entity, body, damage, fed) in ticks {
        dust::gain(&mut commands, &data, &mut session, fed, body.center());
        land_the_blow(
            LandingResources {
                commands: &mut commands,
                data: &data,
                session: &mut session,
                random: &mut random,
                sheets: &sheets,
                sounds: &mut sounds,
            },
            &mut player,
            Blow {
                area: body,
                from_x: body.center().x,
                source: BlowSource::Erosion,
                damage,
                flinch_s: 0.0,
                target: Some(entity),
                boost: 1.0,
                armor_break: 1,
            },
            &mut enemies,
        );
    }
}

/// A body dressed in what clings to it, and the mind that may have turned
/// it berserk.
type DressedBody<'a> = (
    Entity,
    &'a mut EnemyBody,
    &'a Transform,
    &'a mut Sprite,
    Option<&'a EnemyMind>,
);

/// What clings to a body is seen on it: an eroding body wears the
/// erosion's tint while it is not winding up or flaring from a wound
/// (which say more urgent things), or a berserk one its rage; the grains
/// crawl over it, biting as they go, and what they ate falls away.
pub(in crate::game) fn dress_the_clinging(
    mut commands: Commands,
    time: Res<Time>,
    data: Res<GameData>,
    mut enemies: Query<DressedBody>,
    mut seed: Local<u32>,
) {
    let dt = time.delta_secs().min(0.05);
    let look = &data.gameplay.dust_kinds.eating;
    for (entity, mut enemy, transform, mut sprite, mind) in &mut enemies {
        let alive = enemy.health > 0.0;
        let eroding = alive && enemy.dust_on.eroding();
        let tint = if !alive {
            None
        } else if eroding {
            Some(look.tint)
        } else {
            // A berserk body wears its rage when nothing clings to it.
            data.enemies
                .types
                .get(&enemy.type_id)
                .and_then(|profile| profile.berserk.as_ref())
                .filter(|_| mind.is_some_and(|mind| mind.berserk))
                .map(|berserk| berserk.tint)
        };
        if enemy.windup_remaining <= 0.0 && enemy.flash_s <= 0.0 && alive {
            match tint {
                Some(color) => {
                    sprite.color = Color::from(color);
                    enemy.dust_on.tinted = true;
                }
                None if enemy.dust_on.tinted => {
                    sprite.color = Color::WHITE;
                    enemy.dust_on.tinted = false;
                }
                None => {}
            }
        }
        if !eroding {
            enemy.dust_on.grains_owed = 0.0;
            continue;
        }
        // Grains crawl over it, and a crumb of it falls for each.
        let body = enemy.hurtbox(transform);
        enemy.dust_on.grains_owed += dt * look.grains_per_s;
        while enemy.dust_on.grains_owed >= 1.0 {
            enemy.dust_on.grains_owed -= 1.0;
            kind_effects::set_a_grain_on(
                &mut commands,
                &data,
                (entity, transform.translation.truncate(), body),
                &mut seed,
            );
            let from = body.min + body.size() * Vec2::new(scatter(&mut seed), scatter(&mut seed));
            fleck(
                &mut commands,
                from.extend(FLECK_Z),
                FleckLook {
                    length: 1.0 + scatter(&mut seed),
                    height: if scatter(&mut seed) < 0.5 { 2.0 } else { 1.0 },
                    color: Color::from(look.shade),
                    alpha: 0.9,
                    life_s: 0.6 + 0.4 * scatter(&mut seed),
                },
                FleckMotion::Drift {
                    velocity: Vec2::new(scatter(&mut seed) - 0.5, 0.3 * scatter(&mut seed))
                        * H_WORLD_UNITS,
                    drag: 1.5,
                    wind: Vec2::NEG_Y * 4.0 * H_WORLD_UNITS,
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stronger_cling_replaces_a_weaker_one_and_a_weaker_one_only_lasts_it_out() {
        let mut dust_on = DustOn::default();
        let weak = Erosion {
            dps: 2.0,
            left_s: 6.0,
            dust_per_s: 1.0,
        };
        dust_on.cling(weak, 0.5);
        assert_eq!(dust_on.tick_s, 0.5, "a fresh cling first ticks a tick on");
        let strong = Erosion {
            dps: 5.0,
            left_s: 3.0,
            dust_per_s: 2.0,
        };
        dust_on.tick_s = 0.1;
        dust_on.cling(strong, 0.5);
        assert_eq!(
            dust_on.erosion,
            Some(Erosion {
                left_s: 6.0,
                ..strong
            })
        );
        assert_eq!(dust_on.tick_s, 0.1, "and keeps the beat it was on");
        dust_on.cling(weak, 0.5);
        assert_eq!(dust_on.erosion.map(|erosion| erosion.dps), Some(5.0));
    }
}
