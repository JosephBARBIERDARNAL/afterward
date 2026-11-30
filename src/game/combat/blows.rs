//! Landing a blow on whatever it reaches. The combo, the uppercut, the
//! techniques' blows and the powers' damage all come through here, so a hit
//! costs the same, puts its powers on the same way, and kills the same way
//! however it was thrown.

use super::{
    powers::Power,
    statuses::{Infliction, PowerKind, Powers, Reaction, Statuses},
    *,
};
use crate::data::{EnemySpawnConfig, Facing, SpawnPosition};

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
    /// A hit of the Attack combo: its step, and whether it is the combo's
    /// last (the 3rd hit).
    Attack {
        step: usize,
        last: bool,
    },
    Slam,
    Grab,
    Pounce,
    /// The answer to a parry.
    Riposte,
    /// A dash passing through the body (Dash Strike).
    DashStrike,
    /// A power striking at once: an arc, a bolt, a blast.
    Power(PowerKind),
    /// A burn's or poison's tick: never on armor, never interrupting.
    Tick(PowerKind),
}

impl BlowSource {
    /// The player's own blows, felt and heard landing: not a power's.
    fn felt(self) -> bool {
        !matches!(self, Self::Power(_) | Self::Tick(_))
    }

    /// Shakes the camera harder, and bursts where it lands.
    fn heavy(self) -> bool {
        match self {
            Self::Attack { last, .. } => last,
            other => other.felt(),
        }
    }

    /// Breaks a guard rather than being turned aside by it: every blow but
    /// a plain hit of the combo.
    fn breaks_guards(self) -> bool {
        !matches!(self, Self::Attack { .. })
    }

    /// Which of `audio.recorded_effects.punch_hits` it lands with: a hit of
    /// the combo its own, any other blow the last.
    fn punch(self) -> usize {
        match self {
            Self::Attack { step, .. } => step,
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
            Self::Riposte => "riposte",
            Self::DashStrike => "dash_strike",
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
    let powers = Powers::of(session, data);
    let tick = matches!(blow.source, BlowSource::Tick(_));
    let mut connected = false;
    let mut killed = false;
    // Where the blow landed, for the idle enemies standing near enough to hear it.
    let mut struck = Vec::new();
    let heavy_hands = session.bonus_multiplier(data, "heavy_hands", "hit_damage_multiplier");
    // Any of the player's own blows may land as a critical hit: Precision
    // makes it likelier, Brutality heavier, and Opportunist certain on a
    // frozen body.
    let critical = &melee.critical;
    let crit_chance = critical.chance + session.bonus_effect(data, "precision", "crit_chance");
    let crit_multiplier = critical.damage_multiplier
        * session.bonus_multiplier(data, "brutality", "crit_damage_multiplier");
    let opportunist = session.has_bonus("opportunist");
    let mut crit_landed = false;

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
        if enemy.phase_shift_s.is_some() {
            continue;
        }
        connected = true;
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
                sounds.push(SoundCue::Damage(DamageSound::of(enemy.material, true)));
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
        // The blow's powers go on whether or not armor soaks it: armor stops
        // damage, not a burn waiting for it to go.
        let armored = enemy.armor > 0;
        let on_the_body = blow.inflicts.on_the_body();
        if !on_the_body.is_empty() {
            for reaction in enemy.statuses.inflict(on_the_body, &powers, armored) {
                match reaction {
                    Reaction::Froze => {
                        play_effect(
                            commands,
                            sheets,
                            "vfx_freeze_snap",
                            middle.extend(7.0),
                            0.8,
                            false,
                        );
                        enemy.windup_remaining = 0.0;
                        enemy.combo_hit_pending = None;
                    }
                    Reaction::Thermal => {
                        commands.write_message(Power::Burst {
                            target: entity,
                            damage: powers.thermal_damage,
                            kind: PowerKind::Frost,
                        });
                    }
                    Reaction::Volatile(stacks) => {
                        commands.write_message(Power::Blast {
                            at: middle,
                            radius_h: powers.volatile.1,
                            damage: powers.volatile.0 * f32::from(stacks),
                            inflicts: Infliction::default(),
                            kind: PowerKind::Poison,
                            spare: None,
                        });
                    }
                }
            }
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
            sounds.push(SoundCue::Damage(DamageSound::of(enemy.material, true)));
            enemy.armor -= 1;
            continue;
        }
        // A power's own damage is what it is; the player's blows land harder
        // on a body carrying what the bonuses pay for, and shock harder
        // still on a frozen one.
        let boost = match blow.source {
            BlowSource::Tick(_) => 1.0,
            BlowSource::Power(_) => 1.0,
            _ => heavy_hands * powers.hit_multiplier(&enemy.statuses),
        };
        let crit = blow.source.felt()
            && ((opportunist && enemy.statuses.frozen()) || random.roll() < crit_chance);
        crit_landed |= crit;
        let damage = blow.damage * boost * if crit { crit_multiplier } else { 1.0 };
        let health_before = enemy.health;
        enemy.health = (enemy.health - damage).max(0.0);
        commands.write_message(Tally::Dealt {
            damage: health_before - enemy.health,
            source: blow.source.stat_key(),
            critical: crit,
        });
        spawn_damage_number(
            commands,
            &data.gameplay.effects.tells,
            enemy_transform.translation,
            match blow.source.power() {
                Some(kind) => Number::Power {
                    damage,
                    color: kind.color(data),
                },
                None if crit => Number::Critical(damage),
                None => Number::Dealt {
                    damage,
                    boost: boost * blow.boost,
                },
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
                sounds.push(SoundCue::Damage(DamageSound::of(enemy.material, false)));
                // A wound flares on the body that survives it;
                // `update_enemy_ai` puts the flare out.
                enemy.flash_s = melee.impact.flash_s;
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
            commands.write_message(Tally::Kill((*enemy.type_id).to_owned()));
            sounds.push(SoundCue::EnemyDeath(style));
            set_enemy_animation(&mut sprite, &mut animation, sheets, &enemy.type_id, "dead");
            commands.entity(entity).insert(DeadEnemy {
                timer: Timer::from_seconds(0.9, TimerMode::Once),
            });
            // A type that goes off as it dies warns where it fell, then
            // burns everything near it.
            let profile = data.enemies.types.get(&enemy.type_id);
            let middle = enemy.hurtbox(&enemy_transform).center();
            if let Some(blast) = profile.and_then(|profile| profile.death_blast.as_ref()) {
                Hazard::death_blast(blast, middle, Cause::enemy(&enemy.type_id)).lay_as(
                    commands,
                    sheets,
                    blast.art.as_ref(),
                );
            }
            // A type that comes apart stands its pieces up where it fell,
            // to either side of it, rising as a wave does.
            if enemy.splits
                && let Some(split) = profile.and_then(|profile| profile.split.as_ref())
            {
                let feet_h = (enemy.home_y - enemy.feet_offset) / H_WORLD_UNITS;
                let x_h = enemy_transform.translation.x / H_WORLD_UNITS;
                for piece in 0..split.count {
                    let side = if piece % 2 == 0 { -1.0 } else { 1.0 };
                    let spread_h = split.spread_h * f32::from(piece / 2 + 1);
                    world::spawn_enemy(
                        commands,
                        &EnemySpawnConfig {
                            label: None,
                            type_id: enemy.type_id.clone(),
                            position_h: SpawnPosition {
                                x_h: x_h + side * spread_h,
                                y_h: feet_h,
                            },
                            facing: if side < 0.0 {
                                Facing::Right
                            } else {
                                Facing::Left
                            },
                            armor_layers: 0,
                            wave: session.wave,
                        },
                        data,
                        sheets,
                        entrances::Arrival {
                            arriving: true,
                            delay_s: 0.0,
                            style: data.gameplay.moments.enemy_entrance.style_of(
                                data.rooms
                                    .get(&session.room_id)
                                    .map_or(0, |room| room.chapter_id),
                            ),
                        },
                        Some(split),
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
            let item = &data.gameplay.health_pickup;
            if random.roll() < item.base_drop_chance {
                let mut pickup = Sprite::from_image(
                    sheets
                        .0
                        .get(HealthPickup::SHEET)
                        .map(|sheet| sheet.image.clone())
                        .unwrap_or_default(),
                );
                pickup.custom_size = Some(Vec2::splat(item.size_h * H_WORLD_UNITS));
                let lying = commands
                    .spawn((
                        pickup,
                        Transform::from_translation(
                            enemy_transform.translation + Vec3::new(0.0, 0.0, 0.8),
                        ),
                        HealthPickup {
                            healing: item.healing,
                            fall_speed: 0.0,
                        },
                        Glowing {
                            color: Color::from(data.gameplay.effects.glow.health_color),
                            radius_h: data.gameplay.effects.glow.health_radius_h,
                            brightness: data.gameplay.effects.glow.health_brightness,
                        },
                        RoomEntity,
                    ))
                    .id();
                // The plusses drift off it for as long as it lies there, and
                // go with it when it is taken.
                if let Some(sheet) = sheets.0.get(HealEffect::SHEET) {
                    let mut plusses = Sprite::from_atlas_image(
                        sheet.image.clone(),
                        TextureAtlas {
                            layout: sheet.layout.clone(),
                            index: 0,
                        },
                    );
                    plusses.custom_size = Some(
                        sheet.frame_size * HealEffect::HEIGHT_H * H_WORLD_UNITS
                            / sheet.frame_size.y,
                    );
                    commands.entity(lying).with_child((
                        plusses,
                        Transform::from_xyz(0.0, 0.3 * H_WORLD_UNITS, 0.1),
                        AnimatedSprite {
                            sheet: HealEffect::SHEET.to_string(),
                            frame: 0,
                            frames: sheet.frames,
                            timer: Timer::from_seconds(1.0 / sheet.fps, TimerMode::Repeating),
                            looping: true,
                        },
                        HealEffect { timer: None },
                    ));
                }
            }
            // What a kill sets off: the powers that go off as a body dies.
            let statuses = enemy.statuses.clone();
            release_the_dying(
                commands,
                data,
                session,
                (entity, middle),
                &statuses,
                &powers,
            );
            // Relentless: a kill with Dash Strike gives the dash back.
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
    if blow.source.felt() {
        commands.write_message(Tally::Blow {
            landed: connected,
            combo: matches!(blow.source, BlowSource::Attack { .. }),
        });
    }
    if !connected {
        if matches!(blow.source, BlowSource::Attack { .. } | BlowSource::Riposte) {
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
    commands.spawn(impact::Impact {
        freeze_s: if killed {
            melee.impact.kill_freeze_s
        } else {
            melee.impact.freeze_s
        }
        .max(if crit_landed { critical.freeze_s } else { 0.0 }),
        shake_h: if killed || blow.source.heavy() {
            melee.impact.heavy_shake_h
        } else {
            melee.impact.shake_h
        }
        .max(if crit_landed { critical.shake_h } else { 0.0 }),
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
        // Deadeye: a critical hit slows time.
        if session.has_bonus("deadeye") {
            commands.write_message(SlowDown(session.bonus_effect(data, "deadeye", "slow_s")));
        }
    }
    // What is seen where it landed: sparks thrown the way the blow went.
    play_effect(
        commands,
        sheets,
        "effect_hit_spark",
        blow.area.center().extend(6.0),
        melee.hit_effect.spark_size_h,
        player.facing < 0.0,
    );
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
    sounds.push(SoundCue::MeleeHit(punch.min(punches.saturating_sub(1))));
}

/// What goes off as a body dies, by what it carried and what the run holds:
/// its poison passed on, and Combustion, Shatter, Static Release and Plague
/// Cloud.
fn release_the_dying(
    commands: &mut Commands,
    data: &GameData,
    session: &RunSession,
    (entity, middle): (Entity, Vec2),
    statuses: &Statuses,
    powers: &Powers,
) {
    let effect = |id: &str, key: &str| session.bonus_effect(data, id, key);
    if statuses.poison > 0 {
        commands.write_message(Power::Spread {
            from: middle,
            stacks: statuses.poison,
            count: powers.spread_count,
            reach_h: powers.spread_reach,
            spare: entity,
        });
    }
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
    if statuses.frozen() && session.has_bonus("shatter") {
        commands.write_message(Power::Blast {
            at: middle,
            radius_h: effect("shatter", "blast_radius_h"),
            damage: effect("shatter", "blast_damage"),
            inflicts: Infliction {
                chill: u8::try_from(effect("shatter", "chill") as i64).unwrap_or(0),
                ..default()
            },
            kind: PowerKind::Frost,
            spare: Some(entity),
        });
    }
    if session.has_bonus("static_release") {
        commands.write_message(Power::Arc {
            from: middle,
            damage: effect("static_release", "arc_damage"),
            jumps: u8::try_from(effect("static_release", "arc_jumps") as i64).unwrap_or(0),
            hit: vec![entity],
        });
    }
    if session.has_bonus("plague_cloud") {
        commands.write_message(Power::Cloud {
            feet: middle - Vec2::new(0.0, 0.5 * H_WORLD_UNITS),
            left_s: effect("plague_cloud", "cloud_s"),
        });
    }
}
