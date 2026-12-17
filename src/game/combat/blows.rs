//! Landing a blow on whatever it reaches. The combo, the uppercut, the
//! techniques' blows and the powers' damage all come through here, so a hit
//! costs the same, puts its powers on the same way, and kills the same way
//! however it was thrown.

use super::{
    dust,
    echo::EchoedBlow,
    habits::{BlowKind, HabitRead},
    powers::Power,
    statuses::{Infliction, PowerKind, Powers, Statuses},
    *,
};
use crate::{
    data::{EnemyDeath, EnemySpawnConfig, Facing, SpawnPosition, SpawnedEnemy},
    game::player::{Strike, Thrown},
};

pub(crate) type MeleeEnemiesQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut EnemyBody,
        &'static mut Transform,
        &'static mut Sprite,
        &'static mut AnimatedSprite,
    ),
    (Without<PlayerBody>, Without<DeadEnemy>),
>;

/// What threw a blow: which hit of the combo, the uppercut, a technique,
/// or a power going off on its own. It decides how the blow is felt and
/// heard, and which bonuses put their power on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum BlowSource {
    /// A hit of the Attack combo: its step, whether it is the combo's last
    /// (the 3rd hit), and whether it is the uppercut thrown in its place.
    Attack {
        step: usize,
        last: bool,
        upward: bool,
    },
    Slam,
    Grab,
    Pounce,
    /// A dash passing through the body (Dash Strike).
    DashStrike,
    /// The dust let go at once (Release, `dust.rs`).
    Release,
    /// A power striking at once: an arc, a bolt, a blast.
    Power(PowerKind),
    /// A burn's tick: never on armor, never interrupting.
    Tick(PowerKind),
    /// One of the hero's blows thrown again by their reflection
    /// (`mirror.rs`): felt and heard, but no critical hit, and no dust.
    Echo,
}

impl BlowSource {
    /// The player's own blows, felt and heard landing: not a power's.
    fn felt(self) -> bool {
        !matches!(self, Self::Power(_) | Self::Tick(_))
    }

    /// Thrown by the hero's own hands: not a power's, nor their
    /// reflection's.
    fn own(self) -> bool {
        self.felt() && self != Self::Echo
    }

    /// Shakes the camera harder, and bursts where it lands.
    fn heavy(self) -> bool {
        match self {
            Self::Attack { last, .. } => last,
            other => other.own(),
        }
    }

    /// Fills the dust as it lands: the player's own blows, but the dust
    /// let go.
    fn feeds_dust(self) -> bool {
        self.own() && self != Self::Release
    }

    /// Breaks a guard rather than being turned aside by it: every blow but
    /// a plain hit of the combo, as thrown or thrown again.
    fn breaks_guards(self) -> bool {
        !matches!(self, Self::Attack { .. } | Self::Echo)
    }

    /// Which of `audio.recorded_effects.punch_hits` it lands with: a hit of
    /// the combo its own, any other blow the last.
    fn punch(self) -> usize {
        match self {
            Self::Attack { step, .. } => step,
            Self::Echo => 0,
            _ => usize::MAX,
        }
    }

    /// What the stats count its damage under.
    pub(crate) fn stat_key(self) -> &'static str {
        match self {
            Self::Attack { .. } => "combo",
            Self::Slam => "slam",
            Self::Grab => "grab",
            Self::Pounce => "pounce",
            Self::DashStrike => "dash_strike",
            Self::Release => "release",
            Self::Echo => "reflection",
            Self::Power(kind) | Self::Tick(kind) => kind.stat_key(),
        }
    }

    /// The power a power's own damage is drawn in.
    fn power(self) -> Option<PowerKind> {
        match self {
            Self::Power(kind) | Self::Tick(kind) => Some(kind),
            _ => None,
        }
    }
}

/// A blow arriving: where it reaches, what threw it, and what it costs.
pub(crate) struct Blow {
    pub(crate) area: Rect,
    /// Where the player stands, which is what a body it hits is shoved away
    /// from.
    pub(crate) from_x: f32,
    pub(crate) source: BlowSource,
    pub(crate) damage: f32,
    /// How long the bodies it hits are held in their flinch.
    pub(crate) flinch_s: f32,
    /// The one body it lands on, wherever its area falls: a power's, which
    /// was aimed at that body.
    pub(crate) target: Option<Entity>,
    /// What it puts on every body it reaches.
    pub(crate) inflicts: Infliction,
    /// How many times heavier the bonuses that threw it already made
    /// `damage`, so its damage number is drawn as boosted as it is.
    pub(crate) boost: f32,
}

/// How fast a shoved body slows down, in H a second each second.
pub(super) const KNOCKBACK_DRAG_H_S2: f32 = 14.0;

pub(crate) struct LandingResources<'a, 'w, 's> {
    pub(crate) commands: &'a mut Commands<'w, 's>,
    pub(crate) data: &'a GameData,
    pub(crate) session: &'a mut RunSession,
    pub(crate) random: &'a mut RandomState,
    pub(crate) sheets: &'a SpriteSheets,
    pub(crate) sounds: &'a mut SoundQueue,
}

/// Hurts every enemy the blow reaches — so one swing can catch two bodies
/// standing together — puts its powers on them, and pays out everything a
/// landed hit and a kill owe the run.
pub(crate) fn land_the_blow(
    resources: LandingResources<'_, '_, '_>,
    player: &mut PlayerBody,
    blow: Blow,
    enemies: &mut MeleeEnemiesQuery,
) {
    let LandingResources {
        commands,
        data,
        session,
        random,
        sheets,
        sounds,
    } = resources;
    let melee = &data.gameplay.player.melee;
    // In the Mirror, the hero's reflection throws it again.
    if data.chapter(session.chapter_id).mirror.is_some()
        && session.room_id != RoomConfig::HUB_ID
        && let Some(echoed) = EchoedBlow::of(&blow)
    {
        commands.write_message(echoed);
    }
    // What the bodies reading the hero's habits turn aside is what they
    // had thrown most before this blow; this one is counted after.
    let kind = BlowKind::of(blow.source);
    let read = kind.filter(|kind| session.habits.most == Some(*kind));
    if let Some(kind) = kind {
        session.habits.note(kind);
    }
    let powers = Powers::of(session, data);
    let tick = matches!(blow.source, BlowSource::Tick(_));
    let mut connected = false;
    // Whether it landed on anything but a training target, which the stats
    // never count.
    let mut counted = false;
    let mut killed = false;
    // Where the blow landed, for the idle enemies standing near enough to hear it.
    let mut struck = Vec::new();
    // Any of the player's own blows may land as a critical hit: Precision
    // makes it likelier.
    let critical = &melee.critical;
    // None at all until critical hits are bought at the merchant.
    let crit_chance = if session.critical_hits {
        critical.chance + session.bonus_effect(data, "precision", "crit_chance")
    } else {
        0.0
    };
    let crit_multiplier = critical.damage_multiplier;
    let mut crit_landed = false;
    // What the bodies killed pay into the dust, Combustion's included.
    let mut kill_dust = 0.0;
    // Every body it lands on, and the way it went: they give along it.
    let mut landed = Vec::new();
    let uppercut = matches!(
        player.strike,
        Some(Strike {
            thrown: Thrown::Uppercut,
            ..
        })
    );

    for (entity, mut enemy, enemy_transform, mut sprite, mut animation) in enemies.iter_mut() {
        if enemy.health <= 0.0
            || blow.target.is_some_and(|target| target != entity)
            || enemy
                .hurtbox(&enemy_transform)
                .intersect(blow.area)
                .is_empty()
            // A tick never touches armor: it waits for the layers to go.
            || (tick && enemy.armor > 0)
        {
            continue;
        }
        // Nothing reaches a body through the middle of its roll.
        if let Some((Stance::Roll { .. }, left_s)) = enemy.stance
            && let Some(roll) = data
                .enemies
                .types
                .get(&enemy.type_id)
                .and_then(|profile| profile.roll.as_ref())
            && (roll.invulnerable_from_s..=roll.invulnerable_to_s)
                .contains(&(roll.duration_s - left_s))
        {
            continue;
        }
        // Nor while it turns into its second phase: the fight stands still.
        // Nor through one that is only solid while it attacks.
        if enemy.phase_shift_s.is_some() || enemy.untouchable() {
            continue;
        }
        // A boss whose phase is glass (the Sovereign's second): the hero's
        // own blows glance off it, and only what a reflection throws again
        // reaches it, the harder for it.
        let glass = data.enemies.types.get(&enemy.type_id).and_then(|profile| {
            enemy
                .phase()
                .index()
                .checked_sub(1)
                .and_then(|turned| profile.phases.get(turned))
        });
        let reflected = blow.source == BlowSource::Echo;
        // And a shell shut: it opens only to attack. And a guarded front, to
        // a blow from the side it faces that does not come from above.
        let x = enemy_transform.translation.x;
        let guarded = enemy.front_guard.is_some_and(|guard| {
            let feet_y = enemy.home_y - enemy.feet_offset - enemy.hover;
            let from_above = blow.source == BlowSource::Slam
                || guard
                    .above_h
                    .is_some_and(|above_h| blow.area.center().y > feet_y + above_h * H_WORLD_UNITS);
            (blow.from_x - x).abs() > 1.0 && (blow.from_x - x) * enemy.facing > 0.0 && !from_above
        });
        // And one that reads the hero's habits, to the blow they throw most.
        let habit_read = read.is_some()
            && data
                .enemies
                .types
                .get(&enemy.type_id)
                .is_some_and(|profile| profile.habit_guard.is_some());
        if habit_read {
            commands.write_message(HabitRead(entity));
            // Between two attacks it is seen raising its frame to it.
            if !enemy.busy() && enemy.grounded && enemy.hurt_timer == 0.0 {
                enemy.play_out("guard", &mut sprite, &mut animation, sheets);
            }
        }
        if (glass.is_some_and(|phase| phase.only_reflections_hurt) && !reflected)
            || enemy.shut()
            || guarded
            || habit_read
        {
            enemy.engaged |= data.enemies.damage_triggers_combat;
            if !tick {
                sounds.push_at(
                    SoundCue::Damage(DamageSound::of(enemy.material, true)),
                    enemy_transform.translation.x,
                );
                play_effect(
                    commands,
                    sheets,
                    "effect_hit_spark",
                    enemy
                        .hurtbox(&enemy_transform)
                        .intersect(blow.area)
                        .center()
                        .extend(6.5),
                    0.8,
                    false,
                );
            }
            continue;
        }
        let glass_boost = glass
            .filter(|_| reflected)
            .map_or(1.0, |phase| phase.reflection_damage_multiplier);
        connected = true;
        counted |= !enemy.training();
        let along = match blow.source {
            BlowSource::Slam => Vec2::NEG_Y,
            BlowSource::Attack { .. } if uppercut => Vec2::Y,
            _ => {
                let from_the_blow = enemy_transform.translation.x - blow.from_x;
                Vec2::X
                    * if from_the_blow.abs() < f32::EPSILON {
                        player.facing
                    } else {
                        from_the_blow.signum()
                    }
            }
        };
        landed.push((entity, along));
        if data.enemies.damage_triggers_combat {
            enemy.engaged = true;
            struck.push(enemy.hurtbox(&enemy_transform).center());
        }
        // A guard turns a plain hit of the combo aside, at no cost in health
        // or armor, and answers it; the answer is not stopped by a second
        // hit either. Any other blow, and a power, breaks the guard and
        // lands as it would on a body that never raised one.
        let guarding = matches!(enemy.stance, Some((Stance::Guard, _)));
        if guarding || enemy.countering {
            if !blow.source.breaks_guards() {
                sounds.push_at(
                    SoundCue::Damage(DamageSound::of(enemy.material, true)),
                    enemy_transform.translation.x,
                );
                if guarding
                    && let Some(guard) = enemy
                        .attacks
                        .get(enemy.active_attack)
                        .and_then(|attack| attack.guard.clone())
                {
                    enemy.stance = None;
                    enemy.countering = true;
                    enemy.windup_remaining = guard.counter_windup_s;
                    set_enemy_animation(
                        &mut sprite,
                        &mut animation,
                        sheets,
                        &enemy.type_id,
                        &guard.counter_clip,
                    );
                }
                continue;
            }
            enemy.stance = None;
        }
        let middle = enemy.hurtbox(&enemy_transform).center();
        let blooming = data.chapter(session.chapter_id).bloom.is_some()
            && session.room_id != RoomConfig::HUB_ID;
        if blooming && !tick {
            commands.write_message(bloom::BloomImpact {
                at: enemy
                    .hurtbox(&enemy_transform)
                    .intersect(blow.area)
                    .center(),
                kind: bloom::BloomImpactKind::Hit,
            });
        }
        // The blow's powers go on whether or not armor soaks it: armor stops
        // damage, not a burn waiting for it to go.
        let armored = enemy.armor > 0;
        let on_the_body = blow.inflicts.on_the_body();
        if !on_the_body.is_empty() {
            enemy.statuses.inflict(on_the_body, &powers);
        }
        // What leaps or bursts off the body goes from where it stands.
        if let Some((damage, jumps)) = blow.inflicts.arc {
            commands.write_message(Power::Arc {
                from: middle,
                damage,
                jumps,
                hit: Vec::new(),
            });
        }
        if blow.inflicts.bolt_damage > 0.0 {
            commands.write_message(Power::Bolt {
                target: Some(entity),
                near: middle,
                reach_h: data.gameplay.statuses.shock.reach_h,
                damage: blow.inflicts.bolt_damage,
            });
        }
        if blow.inflicts.blast_radius_h > 0.0 {
            commands.write_message(Power::Blast {
                at: middle,
                radius_h: blow.inflicts.blast_radius_h,
                damage: 0.0,
                inflicts: Infliction {
                    burn_dps: blow.inflicts.burn_dps,
                    ..default()
                },
                kind: PowerKind::Fire,
                spare: Some(entity),
            });
        }
        // Armor that is up when the blow lands costs it a layer and soaks the
        // blow whole, and keeps the enemy at what it was doing: no flinch, no
        // knockback, and a wind-up carries on. `shield.rs` picks the break up
        // from `armor` going down.
        if armored {
            sounds.push_at(
                SoundCue::Damage(DamageSound::of(enemy.material, true)),
                enemy_transform.translation.x,
            );
            enemy.armor -= 1;
            continue;
        }
        // A power's own damage is what it is; the player's blows land harder
        // on a body carrying what the bonuses pay for.
        let boost = match blow.source {
            BlowSource::Tick(_) => 1.0,
            BlowSource::Power(_) => 1.0,
            _ => powers.hit_multiplier(&enemy.statuses),
        };
        let crit = blow.source.own() && random.roll() < crit_chance;
        crit_landed |= crit;
        let damage = blow.damage * boost * glass_boost * if crit { crit_multiplier } else { 1.0 };
        let health_before = enemy.health;
        enemy.health = (enemy.health - damage).max(0.0);
        if !enemy.training() {
            commands.write_message(Tally::Dealt {
                damage: health_before - enemy.health,
                source: blow.source.stat_key(),
                critical: crit,
            });
        }
        enemy.last_blow = Some(LandedBlow {
            source: blow.source,
            critical: crit,
            damage,
            along,
        });
        spawn_damage_number(
            commands,
            &data.gameplay.effects.tells,
            enemy_transform.translation,
            Number::Dealt {
                damage,
                boost: boost * blow.boost,
                power: blow.source.power().map(|kind| kind.color(data)),
                critical: crit,
            },
        );
        // A boss is never interrupted, nor by a tick: like a body with armor
        // up, it takes the wound and carries on with what it was doing.
        let interrupted = enemy.behavior != "boss" && !tick;
        if interrupted {
            if blow.source.felt() {
                // Shoved away from the player, whichever side of them it
                // stood.
                let from_the_blow = enemy_transform.translation.x - blow.from_x;
                let away = if from_the_blow.abs() < f32::EPSILON {
                    player.facing
                } else {
                    from_the_blow.signum()
                };
                enemy.knockback_velocity = away * melee.knockback_h_s;
            }
            enemy.windup_remaining = 0.0;
            enemy.combo_hit_pending = None;
            enemy.stance = None;
            enemy.countering = false;
        }
        if !tick {
            enemy.wounds = enemy.wounds.saturating_add(1);
        }
        let style = audio::EnemySoundStyle::from(&enemy.type_id);
        if enemy.health > 0.0 {
            if !tick {
                sounds.push_at(
                    SoundCue::Damage(DamageSound::of(enemy.material, false)),
                    enemy_transform.translation.x,
                );
                // Stone wears cracks where the blow went in.
                if data
                    .enemies
                    .types
                    .get(&enemy.type_id)
                    .is_some_and(|profile| profile.death == EnemyDeath::Shatter)
                {
                    commands.entity(entity).insert(Chipped { along });
                }
                // A wound flares on the body that survives it;
                // `update_enemy_ai` puts the flare out.
                enemy.flash_s = melee.impact.flash_s;
                // `update_enemy_ai` fades it back from here.
                sprite.color = Color::srgb(
                    melee.impact.flash_brightness,
                    melee.impact.flash_brightness,
                    melee.impact.flash_brightness,
                );
            }
            if interrupted {
                enemy.hurt_timer = enemy.hurt_timer.max(blow.flinch_s);
                set_enemy_animation(&mut sprite, &mut animation, sheets, &enemy.type_id, "hurt");
            }
        } else {
            killed = true;
            if blooming {
                commands.write_message(bloom::BloomImpact {
                    at: middle,
                    kind: bloom::BloomImpactKind::Kill,
                });
            }
            commands.write_message(Tally::kill(&enemy.type_id));
            // A boss goes off rather than falling quiet.
            sounds.push_at(
                if enemy.behavior == "boss" {
                    SoundCue::BossDeath
                } else {
                    SoundCue::EnemyDeath(style)
                },
                enemy_transform.translation.x,
            );
            let profile = data.enemies.types.get(&enemy.type_id);
            let death = profile.map(|profile| profile.death);
            if death == Some(EnemyDeath::Shatter) {
                // Stone seizes in the pose the blow caught it in, and the
                // blow lands on it as on any other.
                animation.timer.pause();
                sounds.push_at(
                    SoundCue::Damage(DamageSound::of(enemy.material, false)),
                    enemy_transform.translation.x,
                );
            } else if matches!(death, Some(EnemyDeath::Drain | EnemyDeath::Erode)) {
                // Its core drinks the light out of the pose it was caught
                // in, or the wind strips it away in it.
                animation.timer.pause();
            } else {
                set_enemy_animation(
                    &mut sprite,
                    &mut animation,
                    sheets,
                    &enemy.type_id,
                    if death == Some(EnemyDeath::Paper) {
                        "fold"
                    } else {
                        "dead"
                    },
                );
            }
            // A body the wind strips lasts as long as the stripping does.
            let erode = &data.gameplay.moments.enemy_exit.erode;
            let corpse_s = if death == Some(EnemyDeath::Erode) {
                erode.hold_s + erode.sweep_s
            } else {
                0.9
            };
            commands.entity(entity).insert(DeadEnemy {
                timer: Timer::from_seconds(corpse_s, TimerMode::Once),
            });
            // A body that is eaten away rather than left lying is eaten from
            // the side this blow came in on.
            match death {
                Some(EnemyDeath::Dissolve) => {
                    commands.entity(entity).insert(Dissolving::from_the_blow(
                        along,
                        data.gameplay.moments.enemy_exit.dissolve.wound_offset,
                    ));
                }
                // A body of stone cracks along the blow, and breaks a beat
                // later.
                Some(EnemyDeath::Shatter) => {
                    commands
                        .entity(entity)
                        .insert(Shattering::new(along, enemy_transform.translation.x));
                }
                Some(EnemyDeath::Drain) => {
                    commands.entity(entity).insert(Draining::new());
                }
                // Stripped by a wind blowing the way the blow went.
                Some(EnemyDeath::Erode) => {
                    commands.entity(entity).insert(Eroding::new(along));
                }
                Some(EnemyDeath::Lie | EnemyDeath::Paper) | None => {}
            }
            let middle = enemy.hurtbox(&enemy_transform).center();
            // A type that comes apart stands its pieces up where it fell,
            // to either side of it, rising as a wave does.
            if enemy.splits
                && let Some(split) = profile.and_then(|profile| profile.split.as_ref())
            {
                let feet_h = (enemy.home_y - enemy.feet_offset) / H_WORLD_UNITS;
                let x_h = enemy_transform.translation.x / H_WORLD_UNITS;
                let chapter = data.chapter(session.chapter_id);
                for piece in 0..split.count {
                    let side = if piece % 2 == 0 { -1.0 } else { 1.0 };
                    let spread_h = split.spread_h * f32::from(piece / 2 + 1);
                    world::spawn_enemy(
                        commands,
                        &EnemySpawnConfig {
                            enemy: SpawnedEnemy::TypeId(enemy.type_id.clone()),
                            position_h: SpawnPosition {
                                x_h: x_h + side * spread_h,
                                y_h: feet_h,
                            },
                            facing: if side < 0.0 {
                                Facing::Right
                            } else {
                                Facing::Left
                            },
                            wave: session.wave,
                        },
                        world::Rolled {
                            type_id: &enemy.type_id,
                            stronger: enemy.stronger,
                            chapter_id: session.chapter_id,
                            armor: 0,
                            dark: chapter.blackout.as_ref(),
                        },
                        data,
                        sheets,
                        entrances::Arrival {
                            arriving: true,
                            delay_s: 0.0,
                            style: chapter.enemy_entrance,
                        },
                        Some(split.health_fraction),
                    );
                }
            }
            if let Some(effect) = profile.and_then(|profile| profile.death_effect.as_ref()) {
                play_effect(
                    commands,
                    sheets,
                    &effect.sheet,
                    middle.extend(7.0),
                    effect.size_h,
                    false,
                );
            }
            // What a kill sets off: the powers that go off as a body dies.
            let statuses = enemy.statuses.clone();
            kill_dust += data.gameplay.dust.gain.kill;
            if statuses.burning() {
                kill_dust += session.bonus_effect(data, "combustion", "kill_dust");
            }
            release_the_dying(commands, data, session, (entity, middle), &statuses);
            // Dash Strike+: a kill with Dash Strike gives the dash back.
            if blow.source == BlowSource::DashStrike && session.has_bonus("relentless") {
                player.dash_cooldown_s = 0.0;
                player.air_dashes_used = 0;
                commands.write_message(BonusTell {
                    at: TellAt::Player,
                    effect: TellEffect::new("electric_burst", 0.9),
                });
            }
        }
    }
    if blow.source.own() && (counted || !connected) {
        commands.write_message(Tally::Blow {
            landed: connected,
            combo: matches!(blow.source, BlowSource::Attack { .. }),
        });
    }
    // A blow of the player's own that lands fills the dust, once however
    // many it reaches: Hungry fills it more, Static Fists' 3rd hit and
    // Precision's critical hits more still.
    let mut paid = kill_dust;
    if connected && blow.source.feeds_dust() {
        let mut hit = data.gameplay.dust.gain.hit
            * session.bonus_multiplier(data, "hungry", "hit_dust_multiplier");
        if matches!(blow.source, BlowSource::Attack { last: true, .. }) {
            hit *= session.bonus_multiplier(data, "static_fists", "third_hit_dust_multiplier");
        }
        if crit_landed {
            hit *= session.bonus_multiplier(data, "precision", "crit_dust_multiplier");
        }
        paid += hit;
    }
    dust::gain(commands, data, session, paid, blow.area.center());
    if !connected {
        if matches!(blow.source, BlowSource::Attack { .. }) {
            sounds.push(SoundCue::MeleeMiss);
        }
        return;
    }
    // A blow is heard: every idle enemy near one it landed on turns on the
    // player, whether or not it could see them, but not through a platform:
    // walls keep a fight from waking the rooms behind them. Worked out once
    // the blow's commands have run, with the room's platforms to hand.
    let hearing_range = data.enemies.detection.hearing_range_h * H_WORLD_UNITS;
    if !struck.is_empty() {
        commands.queue(move |world: &mut World| {
            let walls = world
                .query::<&PlatformSurface>()
                .iter(world)
                .copied()
                .collect::<Vec<_>>();
            let surfaces = Platforms(walls.iter().collect());
            let mut enemies = world.query::<(&mut EnemyBody, &Transform)>();
            for (mut enemy, transform) in enemies.iter_mut(world) {
                let ears = enemy.hurtbox(transform).center();
                if !enemy.engaged
                    && enemy.health > 0.0
                    && struck.iter().any(|spot| {
                        spot.distance(ears) <= hearing_range && !surfaces.blocks_sight(*spot, ears)
                    })
                {
                    enemy.engaged = true;
                }
            }
        });
    }
    // A power is seen going off where it went, and a tick on the body's
    // tint: neither holds the moment nor throws the camera.
    if !blow.source.felt() {
        return;
    }
    // The moment holds and the camera is thrown: longer for a kill, harder
    // for a heavy blow or a kill. A blow soaked by armor is felt too.
    // A critical hit holds it longer and throws it harder still.
    let freeze_s = if killed {
        melee.impact.kill_freeze_s
    } else {
        melee.impact.freeze_s
    }
    .max(if crit_landed { critical.freeze_s } else { 0.0 });
    // Each body it landed on gives along it and trembles while the moment
    // holds, and it and the player stay still a beat after the room moves
    // on.
    for &(entity, along) in &landed {
        commands.entity(entity).insert((
            impact::Struck {
                along,
                tremble_s: freeze_s,
            },
            impact::Held {
                left_s: melee.impact.hold_s,
            },
        ));
    }
    commands.spawn(impact::Impact {
        freeze_s,
        shake_h: if killed || blow.source.heavy() {
            melee.impact.heavy_shake_h
        } else {
            melee.impact.shake_h
        }
        .max(if crit_landed { critical.shake_h } else { 0.0 }),
        along: landed.first().map_or(Vec2::ZERO, |&(_, along)| along),
        hold_s: melee.impact.hold_s,
    });
    if crit_landed {
        play_effect(
            commands,
            sheets,
            "vfx_charge_flare",
            blow.area.center().extend(6.1),
            critical.flare_size_h,
            player.facing < 0.0,
        );
    }
    // And the room is lit by it for a moment: a kill, and a critical hit
    // above all, light up more of it.
    let lights = &data.gameplay.lighting.lights;
    let flash = if crit_landed {
        &lights.critical
    } else if killed {
        &lights.kill
    } else {
        &lights.hit
    };
    lighting::flare(commands, blow.area.center(), flash, None);
    // A critical hit lands with the heaviest punch.
    let punches = data.gameplay.audio.recorded_effects.punch_hits.len();
    let punch = if crit_landed {
        usize::MAX
    } else {
        blow.source.punch()
    };
    // A killing blow lands with a pitch of its own.
    sounds.push_placed(
        SoundCue::MeleeHit(punch.min(punches.saturating_sub(1))),
        Some(blow.area.center().x),
        if killed {
            data.gameplay.audio.variety.kill_pitch
        } else {
            0.0
        },
    );
}

/// What goes off as a body dies, by what it carried and what the run holds:
/// Combustion.
fn release_the_dying(
    commands: &mut Commands,
    data: &GameData,
    session: &RunSession,
    (entity, middle): (Entity, Vec2),
    statuses: &Statuses,
) {
    let effect = |id: &str, key: &str| session.bonus_effect(data, id, key);
    if statuses.burning() && session.has_bonus("combustion") {
        commands.write_message(Power::Blast {
            at: middle,
            radius_h: effect("combustion", "blast_radius_h"),
            damage: effect("combustion", "blast_damage"),
            inflicts: Infliction {
                burn_dps: effect("combustion", "burn_dps"),
                ..default()
            },
            kind: PowerKind::Fire,
            spare: Some(entity),
        });
    }
}
