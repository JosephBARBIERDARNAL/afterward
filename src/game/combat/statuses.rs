//! The four powers a run's bonuses put on its blows, and what they leave on
//! an enemy (`statuses:` of `config/gameplay.yaml`):
//! - Fire burns, a tick of damage every `tick_s` while the burn lasts;
//! - Shock is instant: an arc leaping from body to body, or a bolt;
//! - Poison stacks, each stack a small tick, and passes on when its body dies;
//! - Frost chills, every stack slowing the body, and enough of them freeze it.
//!
//! A blow carries an `Infliction` (`blows.rs` puts it on the bodies it
//! reaches), and what goes off beyond the body hit — an arc, a blast, poison
//! passing on — is a `Power`, released here the frame after. Burn and poison
//! never touch armor: while a layer is up, their ticks wait.

use super::{
    blows::{Blow, BlowSource, LandingResources, MeleeEnemiesQuery, land_the_blow},
    *,
};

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
    fn burst(self) -> &'static str {
        match self {
            Self::Fire => "vfx_fire_burst",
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
            inflicts.poison_stacks += effect("poison_stacks") as u8;
            inflicts.chill += effect("chill") as u8;
            inflicts.bolt_damage += effect("bolt_damage");
            inflicts.blast_radius_h = inflicts.blast_radius_h.max(effect("blast_radius_h"));
            let arc = effect("arc_damage");
            if arc > 0.0 {
                let (damage, jumps) = inflicts.arc.unwrap_or_default();
                inflicts.arc = Some((damage + arc, jumps.max(effect("arc_jumps") as u8)));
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
            max_stacks: statuses
                .poison
                .max_stacks
                .saturating_add(effect("virulence", "extra_stacks") as u8),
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
                .saturating_sub(effect("deep_cold", "fewer_stacks") as u8)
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
            extra_jumps: effect("conductor", "extra_jumps") as u8,
            arc_flinch_s: statuses.shock.flinch_s.max(effect("overload", "stun_s")),
            frozen_shock: if superconductor {
                (
                    effect("superconductor", "frozen_shock_multiplier"),
                    effect("superconductor", "extra_jumps") as u8,
                )
            } else {
                (1.0, 0)
            },
            shock_burns: effect("plasma", "burn_dps"),
            shock_poisons: effect("toxic_current", "poison_stacks") as u8,
            chilled_poison: multiplier("cold_venom", "chilled_poison_multiplier"),
            thermal_damage: effect("thermal_shock", "thermal_damage"),
            volatile: (
                effect("volatile_toxins", "damage_per_stack"),
                effect("volatile_toxins", "blast_radius_h"),
            ),
            spread_count: (effect("contagion", "spread_count") as u8).max(1),
            spread_reach: statuses.poison.spread_radius_h
                * multiplier("contagion", "spread_reach_multiplier"),
            pandemic_reach: owned_then("pandemic", effect("pandemic", "spread_radius_h")),
            cold_reach: owned_then("absolute_zero", effect("absolute_zero", "aura_radius_h")),
        }
    }

    /// What shock adds to a body it hits: Plasma's burn and Toxic
    /// Current's poison.
    fn shock_inflicts(&self) -> Infliction {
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
                // A hit on a burning body stokes it.
                let (stoke, most) = powers.stoke;
                let ceiling = self.burn_dps.max(inflicts.burn_dps) + most;
                self.burn_dps = (self.burn_dps + stoke).min(ceiling);
            }
            self.burn_dps = self.burn_dps.max(inflicts.burn_dps);
            self.burn_s = self.burn_s.max(powers.burn_s);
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

/// What goes off beyond the body a blow reached, released by
/// `release_the_powers` the frame after.
#[derive(Message, Clone, Debug)]
pub(crate) enum Power {
    /// An arc leaping from `from` to the nearest enemy not in `hit` within
    /// reach, then on from there, `jumps` more times.
    Arc {
        from: Vec2,
        damage: f32,
        jumps: u8,
        hit: Vec<Entity>,
        bonus: Option<String>,
    },
    /// Lightning called down on `target`, or on the enemy nearest `near`.
    Bolt {
        target: Option<Entity>,
        near: Vec2,
        damage: f32,
        bonus: Option<String>,
    },
    /// A burst at `at`, reaching every enemy within `radius_h` but `spare`.
    Blast {
        at: Vec2,
        radius_h: f32,
        damage: f32,
        inflicts: Infliction,
        kind: PowerKind,
        spare: Option<Entity>,
        bonus: Option<String>,
    },
    /// Damage dealt to one body at once, by what went off on it.
    Burst {
        target: Entity,
        damage: f32,
        kind: PowerKind,
        bonus: Option<String>,
    },
    /// A cloud of poison standing on `feet` (Plague Cloud).
    Cloud { feet: Vec2, left_s: f32 },
    /// Poison passed on from a body that died at `from`, to the `count`
    /// nearest enemies within `reach_h`.
    Spread {
        from: Vec2,
        stacks: u8,
        count: u8,
        reach_h: f32,
        spare: Entity,
    },
}

/// Fire or poison lying on the floor (Blazing Dash, Toxic Dash, Plague
/// Cloud): every enemy standing in it is set burning, or takes a stack every
/// `cloud.stack_every_s`.
#[derive(Component)]
pub(crate) struct Ground {
    pub(crate) area: Rect,
    pub(crate) left_s: f32,
    pub(crate) burn_dps: f32,
    pub(crate) next_stack_s: f32,
}

impl Ground {
    /// Fire on the floor, the patch's middle at `at`.
    pub(crate) fn fire(
        commands: &mut Commands,
        data: &GameData,
        at: Vec2,
        burn_dps: f32,
        left_s: f32,
    ) {
        let size = data.gameplay.statuses.fire_trail.size_h;
        let size = Vec2::new(size.width, size.height) * H_WORLD_UNITS;
        let area = Rect::from_center_size(at + Vec2::new(0.0, size.y / 2.0), size);
        commands.spawn((
            Transform::from_translation(area.center().extend(3.6)),
            Visibility::default(),
            Flame {
                size,
                heat: 1.0,
                burning: true,
            },
            Self {
                area,
                left_s,
                burn_dps,
                next_stack_s: 0.0,
            },
            RoomEntity,
        ));
    }

    /// A cloud of poison standing on `feet`.
    pub(crate) fn cloud(
        commands: &mut Commands,
        data: &GameData,
        sheets: &SpriteSheets,
        feet: Vec2,
        left_s: f32,
    ) {
        let radius = data.gameplay.statuses.cloud.radius_h * H_WORLD_UNITS;
        let area = Rect::from_center_size(
            feet + Vec2::new(0.0, radius * 0.6),
            Vec2::new(2.0 * radius, 1.2 * radius),
        );
        let Some(sheet) = sheets.0.get("vfx_toxic_cloud") else {
            return;
        };
        let mut sprite = Sprite::from_atlas_image(
            sheet.image.clone(),
            TextureAtlas {
                layout: sheet.layout.clone(),
                index: 0,
            },
        );
        sprite.custom_size = Some(area.size() * Vec2::new(1.0, 1.4));
        sprite.color = PowerKind::Poison.color(data).with_alpha(0.75);
        commands.spawn((
            sprite,
            Transform::from_translation(area.center().extend(6.2)),
            AnimatedSprite {
                sheet: "vfx_toxic_cloud".to_owned(),
                frame: 0,
                frames: sheet.frames,
                timer: Timer::from_seconds(1.0 / sheet.fps, TimerMode::Repeating),
                looping: true,
            },
            Self {
                area,
                left_s,
                burn_dps: 0.0,
                next_stack_s: 0.0,
            },
            RoomEntity,
        ));
    }
}

#[derive(SystemParam)]
pub(in crate::game) struct PowerResources<'w> {
    time: Res<'w, Time>,
    data: Res<'w, GameData>,
    session: ResMut<'w, RunSession>,
    random: ResMut<'w, RandomState>,
    sheets: Res<'w, SpriteSheets>,
    sounds: ResMut<'w, SoundQueue>,
}

/// The middle of each living enemy, for the powers that look for the nearest.
fn living(enemies: &MeleeEnemiesQuery) -> Vec<(Entity, Vec2, Rect)> {
    enemies
        .iter()
        .filter(|(_, enemy, ..)| enemy.health > 0.0)
        .map(|(entity, enemy, transform, ..)| {
            let body = enemy.hurtbox(transform);
            (entity, body.center(), body)
        })
        .collect()
}

/// Lands a power's damage on one body, wherever it stands.
fn strike(
    resources: LandingResources<'_, '_, '_>,
    player: &mut PlayerBody,
    (target, body): (Entity, Rect),
    damage: f32,
    (source, inflicts, bonus): (BlowSource, Infliction, Option<String>),
    enemies: &mut MeleeEnemiesQuery,
) {
    let flinch_s = Powers::of(resources.session, resources.data).arc_flinch_s;
    land_the_blow(
        resources,
        player,
        Blow {
            area: body,
            from_x: body.center().x,
            source,
            damage,
            flinch_s,
            target: Some(target),
            inflicts,
            bonus,
            boost: 1.0,
        },
        enemies,
    );
}

/// Releases what the blows of the frame before set off: the arcs, bolts,
/// blasts and passing poison of `Power`.
pub(in crate::game) fn release_the_powers(
    mut commands: Commands,
    resources: PowerResources,
    mut powers: MessageReader<Power>,
    mut players: Query<&mut PlayerBody, Without<EnemyBody>>,
    mut enemies: MeleeEnemiesQuery,
) {
    let PowerResources {
        data,
        mut session,
        mut random,
        sheets,
        mut sounds,
        ..
    } = resources;
    let Ok(mut player) = players.single_mut() else {
        return;
    };
    let released = powers.read().cloned().collect::<Vec<_>>();
    if released.is_empty() || session.fight_won(&data) || player.dying_s.is_some() {
        return;
    }
    let book = Powers::of(&session, &data);
    for power in released {
        let bodies = living(&enemies);
        let nearest = |from: Vec2, reach: f32, skip: &[Entity]| {
            bodies
                .iter()
                .filter(|(entity, middle, _)| {
                    !skip.contains(entity) && middle.distance(from) <= reach
                })
                .min_by(|a, b| a.1.distance(from).total_cmp(&b.1.distance(from)))
                .copied()
        };
        macro_rules! landing {
            () => {
                LandingResources {
                    commands: &mut commands,
                    data: &data,
                    session: &mut session,
                    random: &mut random,
                    sheets: &sheets,
                    sounds: &mut sounds,
                }
            };
        }
        match power {
            Power::Arc {
                from,
                damage,
                jumps,
                mut hit,
                bonus,
            } => {
                let reach = book.arc_reach * H_WORLD_UNITS;
                let mut at = from;
                let mut left = jumps.saturating_add(book.extra_jumps);
                let mut first = true;
                while let Some((entity, middle, body)) = nearest(at, reach, &hit) {
                    draw_the_arc(&mut commands, &sheets, at, middle);
                    let frozen = enemies
                        .get(entity)
                        .is_ok_and(|(_, enemy, ..)| enemy.statuses.frozen());
                    let (multiplier, more) = if frozen { book.frozen_shock } else { (1.0, 0) };
                    left = left.saturating_add(more);
                    strike(
                        landing!(),
                        &mut player,
                        (entity, body),
                        damage * multiplier,
                        (
                            BlowSource::Power(PowerKind::Shock),
                            book.shock_inflicts(),
                            bonus.clone().filter(|_| first),
                        ),
                        &mut enemies,
                    );
                    first = false;
                    hit.push(entity);
                    at = middle;
                    if left == 0 {
                        break;
                    }
                    left -= 1;
                }
            }
            Power::Bolt {
                target,
                near,
                damage,
                bonus,
            } => {
                let struck = target
                    .and_then(|entity| bodies.iter().find(|(other, ..)| *other == entity))
                    .copied()
                    .or_else(|| nearest(near, f32::INFINITY, &[]));
                let Some((entity, _, body)) = struck else {
                    continue;
                };
                play_effect(
                    &mut commands,
                    &sheets,
                    "vfx_lightning_strike",
                    Vec3::new(body.center().x, body.min.y + 1.3 * H_WORLD_UNITS, 7.0),
                    2.6,
                    false,
                );
                let frozen = enemies
                    .get(entity)
                    .is_ok_and(|(_, enemy, ..)| enemy.statuses.frozen());
                let multiplier = if frozen { book.frozen_shock.0 } else { 1.0 };
                strike(
                    landing!(),
                    &mut player,
                    (entity, body),
                    damage * multiplier,
                    (
                        BlowSource::Power(PowerKind::Shock),
                        book.shock_inflicts(),
                        bonus,
                    ),
                    &mut enemies,
                );
            }
            Power::Blast {
                at,
                radius_h,
                damage,
                inflicts,
                kind,
                spare,
                bonus,
            } => {
                play_effect(
                    &mut commands,
                    &sheets,
                    kind.burst(),
                    at.extend(7.0),
                    2.0 * radius_h,
                    false,
                );
                if let Some(bonus) = bonus {
                    commands.write_message(BonusTell::new(bonus, TellAt::Spot(at.extend(0.0))));
                }
                for (entity, middle, body) in bodies.iter().copied() {
                    if Some(entity) == spare || middle.distance(at) > radius_h * H_WORLD_UNITS {
                        continue;
                    }
                    if damage > 0.0 {
                        strike(
                            landing!(),
                            &mut player,
                            (entity, body),
                            damage,
                            (BlowSource::Power(kind), inflicts, None),
                            &mut enemies,
                        );
                    } else if let Ok((_, mut enemy, ..)) = enemies.get_mut(entity) {
                        // Nothing to hurt with: what it carries goes on as
                        // it is, armor or not.
                        let armored = enemy.armor > 0;
                        enemy.statuses.inflict(inflicts, &book, armored);
                        enemy.engaged = true;
                    }
                }
            }
            Power::Burst {
                target,
                damage,
                kind,
                bonus,
            } => {
                let Some((entity, middle, body)) = bodies
                    .iter()
                    .find(|(entity, ..)| *entity == target)
                    .copied()
                else {
                    continue;
                };
                play_effect(
                    &mut commands,
                    &sheets,
                    kind.burst(),
                    middle.extend(7.0),
                    1.6,
                    false,
                );
                strike(
                    landing!(),
                    &mut player,
                    (entity, body),
                    damage,
                    (BlowSource::Power(kind), Infliction::default(), bonus),
                    &mut enemies,
                );
            }
            Power::Cloud { feet, left_s } => {
                Ground::cloud(&mut commands, &data, &sheets, feet, left_s);
                commands.write_message(BonusTell::new(
                    "plague_cloud",
                    TellAt::Spot(feet.extend(0.0)),
                ));
            }
            Power::Spread {
                from,
                stacks,
                count,
                reach_h,
                spare,
            } => {
                let mut skip = vec![spare];
                for _ in 0..count {
                    let Some((entity, middle, _)) = nearest(from, reach_h * H_WORLD_UNITS, &skip)
                    else {
                        break;
                    };
                    skip.push(entity);
                    play_effect(
                        &mut commands,
                        &sheets,
                        "vfx_poison_splash",
                        middle.extend(7.0),
                        1.2,
                        false,
                    );
                    if let Ok((_, mut enemy, ..)) = enemies.get_mut(entity) {
                        let armored = enemy.armor > 0;
                        enemy.statuses.inflict(
                            Infliction {
                                poison_stacks: stacks,
                                ..default()
                            },
                            &book,
                            armored,
                        );
                    }
                }
            }
        }
    }
}

/// Stretches the arc's sheet from `from` to `to`.
fn draw_the_arc(commands: &mut Commands, sheets: &SpriteSheets, from: Vec2, to: Vec2) {
    let span = to - from;
    let Some(arc) = play_effect(
        commands,
        sheets,
        "vfx_lightning_arc",
        ((from + to) / 2.0).extend(7.5),
        0.7,
        span.x < 0.0,
    ) else {
        return;
    };
    let length = span.length().max(H_WORLD_UNITS * 0.5);
    let angle = if span.x < 0.0 {
        (-span).to_angle()
    } else {
        span.to_angle()
    };
    commands
        .entity(arc)
        .entry::<Sprite>()
        .and_modify(move |mut sprite| {
            sprite.custom_size = Some(Vec2::new(length, 0.7 * H_WORLD_UNITS));
        });
    commands
        .entity(arc)
        .entry::<Transform>()
        .and_modify(move |mut transform| {
            transform.rotation = Quat::from_rotation_z(angle);
        });
}

/// Burn and poison tick, chill melts and a freeze thaws; Inferno, Pandemic,
/// Absolute Zero and Storm do what they do over time; and what lies on the
/// floor burns or poisons whoever stands in it.
pub(in crate::game) fn run_the_statuses(
    mut commands: Commands,
    resources: PowerResources,
    mut players: Query<(&mut PlayerBody, &Transform), Without<EnemyBody>>,
    mut enemies: MeleeEnemiesQuery,
    mut ground: Query<(Entity, &mut Ground)>,
) {
    let PowerResources {
        time,
        data,
        mut session,
        mut random,
        sheets,
        mut sounds,
    } = resources;
    let Ok((mut player, player_transform)) = players.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    if session.fight_won(&data) || player.dying_s.is_some() {
        for (entity, ..) in &ground {
            commands.entity(entity).despawn();
        }
        for (_, mut enemy, ..) in enemies.iter_mut() {
            enemy.statuses = Statuses {
                tinted: enemy.statuses.tinted,
                ..default()
            };
        }
        return;
    }
    let book = Powers::of(&session, &data);
    // What lies on the floor.
    for (entity, mut lying) in &mut ground {
        lying.left_s -= dt;
        if lying.left_s <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        lying.next_stack_s -= dt;
        let poisons = lying.burn_dps == 0.0 && lying.next_stack_s <= 0.0;
        if poisons {
            lying.next_stack_s = data.gameplay.statuses.cloud.stack_every_s;
        }
        for (_, mut enemy, transform, ..) in enemies.iter_mut() {
            if enemy.health <= 0.0 || enemy.hurtbox(&transform).intersect(lying.area).is_empty() {
                continue;
            }
            let armored = enemy.armor > 0;
            let inflicts = if lying.burn_dps > 0.0 {
                Infliction {
                    burn_dps: lying.burn_dps,
                    ..default()
                }
            } else if poisons {
                Infliction {
                    poison_stacks: 1,
                    ..default()
                }
            } else {
                continue;
            };
            enemy.statuses.inflict(inflicts, &book, armored);
        }
    }

    let bodies = living(&enemies);
    let mut ticks = Vec::new();
    let mut passed = Vec::new();
    for (entity, mut enemy, transform, ..) in enemies.iter_mut() {
        if enemy.health <= 0.0 {
            continue;
        }
        let statuses = &mut enemy.statuses;
        if statuses.burning() {
            match book.inferno_dps_per_s {
                Some(growth) => statuses.burn_dps += growth * dt,
                None => statuses.burn_s = (statuses.burn_s - dt).max(0.0),
            }
            if !statuses.burning() {
                statuses.burn_dps = 0.0;
            }
        }
        if statuses.poison > 0 {
            statuses.poison_s -= dt;
            if statuses.poison_s <= 0.0 {
                statuses.poison = 0;
            }
        }
        if statuses.frozen() {
            statuses.frozen_s = (statuses.frozen_s - dt).max(0.0);
        } else if statuses.chill > 0 {
            statuses.melt_s -= dt;
            if statuses.melt_s <= 0.0 {
                statuses.chill -= 1;
                statuses.melt_s = book.melt_s;
            }
        }
        // Burn and poison deal their damage together, every tick, never to
        // armor.
        statuses.tick_s -= dt;
        if statuses.tick_s <= 0.0 {
            statuses.tick_s += book.tick_s;
            let chilled = if statuses.chill > 0 || statuses.frozen() {
                book.chilled_poison
            } else {
                1.0
            };
            let burn = statuses.burn_dps * book.tick_s;
            let poison = f32::from(statuses.poison) * book.stack_dps * book.tick_s * chilled;
            if enemy.armor == 0 {
                let body = enemy.hurtbox(&transform);
                if burn > 0.0 {
                    ticks.push((entity, body, burn, PowerKind::Fire));
                }
                if poison > 0.0 {
                    ticks.push((entity, body, poison, PowerKind::Poison));
                }
            }
            // Cold Venom: each tick of poison chills the body.
            if poison > 0.0 && chilled > 1.0 {
                passed.push((
                    entity,
                    Infliction {
                        chill: 1,
                        ..default()
                    },
                ));
            }
        }
        // Pandemic passes a stack on, Absolute Zero a stack of chill, every
        // second.
        let statuses = &mut enemy.statuses;
        statuses.spread_s -= dt;
        if statuses.spread_s <= 0.0 {
            statuses.spread_s = 1.0;
            let middle = enemy.hurtbox(&transform).center();
            let near = |reach_h: f32| {
                bodies
                    .iter()
                    .filter(|(other, at, _)| {
                        *other != entity && at.distance(middle) <= reach_h * H_WORLD_UNITS
                    })
                    .map(|(other, ..)| *other)
                    .collect::<Vec<_>>()
            };
            if let Some(reach) = book.pandemic_reach.filter(|_| enemy.statuses.poison > 0)
                && let Some(other) = near(reach).into_iter().next()
            {
                passed.push((
                    other,
                    Infliction {
                        poison_stacks: 1,
                        ..default()
                    },
                ));
            }
            if let Some(reach) = book.cold_reach.filter(|_| enemy.statuses.frozen()) {
                for other in near(reach) {
                    passed.push((
                        other,
                        Infliction {
                            chill: 1,
                            ..default()
                        },
                    ));
                }
            }
        }
    }
    for (entity, inflicts) in passed {
        if let Ok((_, mut enemy, ..)) = enemies.get_mut(entity) {
            let armored = enemy.armor > 0;
            enemy.statuses.inflict(inflicts, &book, armored);
        }
    }
    for (entity, body, damage, kind) in ticks {
        strike(
            LandingResources {
                commands: &mut commands,
                data: &data,
                session: &mut session,
                random: &mut random,
                sheets: &sheets,
                sounds: &mut sounds,
            },
            &mut player,
            (entity, body),
            damage,
            (BlowSource::Tick(kind), Infliction::default(), None),
            &mut enemies,
        );
    }
    // Storm: lightning on the nearest enemy, while there is one to fight.
    if session.has_bonus("storm") && !bodies.is_empty() {
        player.storm_s -= dt;
        if player.storm_s <= 0.0 {
            player.storm_s = session.bonus_effect(&data, "storm", "storm_interval_s");
            commands.write_message(Power::Bolt {
                target: None,
                near: player_transform.translation.truncate(),
                damage: session.bonus_effect(&data, "storm", "bolt_damage"),
                bonus: Some("storm".to_owned()),
            });
        }
    }
}

/// What a body carries is seen on it: a status's tint over the sprite while
/// it is not winding up or flaring from a wound (which say more urgent
/// things), and the flames, bubbles or frost of `effects/vfx/` worn on it.
/// A frozen body's clip stands still.
pub(in crate::game) fn dress_the_statuses(
    mut commands: Commands,
    data: Res<GameData>,
    sheets: Res<SpriteSheets>,
    mut enemies: Query<(
        Entity,
        &mut EnemyBody,
        &Transform,
        &mut Sprite,
        &mut AnimatedSprite,
    )>,
    mut worn: Query<(Entity, &StatusWorn, &mut Transform), Without<EnemyBody>>,
) {
    let colors = &data.gameplay.statuses.colors;
    let mut standing = worn
        .iter()
        .map(|(entity, status, _)| ((status.enemy, status.sheet), entity))
        .collect::<BTreeMap<_, _>>();
    for (entity, mut enemy, transform, mut sprite, mut animation) in &mut enemies {
        let alive = enemy.health > 0.0;
        let statuses = enemy.statuses.clone();
        // The clip stands still while the body is frozen.
        if statuses.frozen() && alive {
            animation.timer.pause();
        } else if animation.timer.is_paused() {
            animation.timer.unpause();
        }
        let tint = if !alive {
            None
        } else if statuses.frozen() {
            Some(colors.frozen)
        } else if statuses.chill > 0 {
            Some(colors.chill)
        } else if statuses.burning() {
            Some(colors.burn)
        } else if statuses.poison > 0 {
            Some(colors.poison)
        } else {
            None
        };
        if enemy.windup_remaining <= 0.0 && enemy.flash_s <= 0.0 && alive {
            match tint {
                Some(color) => {
                    sprite.color = Color::from(color);
                    enemy.statuses.tinted = true;
                }
                None if enemy.statuses.tinted => {
                    sprite.color = Color::WHITE;
                    enemy.statuses.tinted = false;
                }
                None => {}
            }
        }
        let body = enemy.hurtbox(transform);
        let mut wear = |sheet: &'static str, size_h: f32, at: Vec2| {
            let place = at.extend(transform.translation.z + 0.2);
            if let Some(worn_entity) = standing.remove(&(entity, sheet)) {
                if let Ok((_, _, mut worn_transform)) = worn.get_mut(worn_entity) {
                    worn_transform.translation = place;
                }
                return;
            }
            if let Some(played) = play_effect(&mut commands, &sheets, sheet, place, size_h, false) {
                commands
                    .entity(played)
                    .remove::<HitEffect>()
                    .insert(StatusWorn {
                        enemy: entity,
                        sheet,
                    });
                commands
                    .entity(played)
                    .entry::<AnimatedSprite>()
                    .and_modify(|mut animation| animation.looping = true);
            }
        };
        if !alive {
            continue;
        }
        if statuses.burning() {
            wear("vfx_burning", 1.1, body.center());
        }
        if statuses.poison > 0 {
            wear("vfx_poisoned", 1.0, body.center());
        }
        if statuses.frozen() {
            wear("vfx_frozen", 1.1, body.center());
        }
    }
    for entity in standing.into_values() {
        commands.entity(entity).despawn();
    }
}

/// An effect a body wears while it carries a status, looping until it no
/// longer does.
#[derive(Component)]
pub(in crate::game) struct StatusWorn {
    enemy: Entity,
    sheet: &'static str,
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

        // Stoke: a hit on a burning body makes it hotter.
        let before = body.burn_dps;
        body.inflict(burn, &powers, false);
        assert!(body.burn_dps > before);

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
