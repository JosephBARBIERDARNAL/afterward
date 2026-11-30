//! The techniques a chapter's boss gives (`player.techniques` of
//! `config/gameplay.yaml`), each on its own key once earned: Grab hauls the
//! nearest enemy in sight in, Pounce leaps onto it, and Parry turns a hit
//! aside and answers it. Slam is thrown with Attack (`player_melee.rs`), and
//! Dash Strike rides the dash, with the powers a dash carries
//! (`power_the_dash`).

use super::grab_hook::{GrabHook, HookAim};
use super::{
    blows::{Blow, BlowSource, LandingResources, MeleeEnemiesQuery, land_the_blow},
    powers::{Ground, Power},
    statuses::{Infliction, Powers},
    *,
};
use crate::game::player::PounceLeap;

#[derive(SystemParam)]
pub(in crate::game) struct TechniqueResources<'w> {
    time: Res<'w, Time>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    controls: Res<'w, ControlBindings>,
    data: Res<'w, GameData>,
    session: ResMut<'w, RunSession>,
    random: ResMut<'w, RandomState>,
    sheets: Res<'w, SpriteSheets>,
    sounds: ResMut<'w, SoundQueue>,
}

/// The nearest living enemies in sight of `from` within `range_h`, nearest
/// first, that `may` takes.
fn in_sight(
    enemies: &MeleeEnemiesQuery,
    platforms: &Platforms,
    from: Vec2,
    range_h: f32,
    may: impl Fn(&EnemyBody) -> bool,
) -> Vec<(Entity, Rect)> {
    let mut found = enemies
        .iter()
        .filter(|(_, enemy, ..)| enemy.health > 0.0 && enemy.hauled.is_none() && may(enemy))
        .map(|(entity, enemy, transform, ..)| (entity, enemy.hurtbox(transform)))
        .filter(|(_, body)| {
            body.center().distance(from) <= range_h * H_WORLD_UNITS
                && !platforms.blocks_sight(from, body.center())
        })
        .collect::<Vec<_>>();
    found.sort_by(|a, b| {
        a.1.center()
            .distance(from)
            .total_cmp(&b.1.center().distance(from))
    });
    found
}

/// Where the player's feet land on the floor beside `body`, on the side of
/// it the leap comes from `from`.
fn beside(body: Rect, from: Vec2) -> Vec2 {
    let side = if from.x < body.center().x { -1.0 } else { 1.0 };
    Vec2::new(
        body.center().x + side * (body.width() / 2.0 + HALF_BODY_WIDTH),
        body.min.y,
    )
}

/// Reads the techniques' keys and carries out what they started: a Grab's
/// haul, a Pounce's landing (and Ricochet's next leap), a Parry's guard and
/// the riposte it answers with.
pub(in crate::game) fn use_the_techniques(
    mut commands: Commands,
    resources: TechniqueResources,
    mut players: Query<(&mut PlayerBody, &Transform), Without<EnemyBody>>,
    mut enemies: MeleeEnemiesQuery,
    platforms: Query<&PlatformSurface>,
    mut hooks: Query<&mut GrabHook>,
) {
    let TechniqueResources {
        time,
        keys,
        controls,
        data,
        mut session,
        mut random,
        sheets,
        mut sounds,
    } = resources;
    let Ok((mut player, transform)) = players.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let techniques = &data.gameplay.player.techniques;
    let platforms = Platforms(platforms.iter().collect());
    let clips = &data.player_animations.clips;
    let middle = transform.translation.truncate();
    let feet = middle - Vec2::new(0.0, 0.5 * H_WORLD_UNITS);
    player.grab_cooldown_s = (player.grab_cooldown_s - dt).max(0.0);
    player.pounce_cooldown_s = (player.pounce_cooldown_s - dt).max(0.0);
    player.parry_cooldown_s = (player.parry_cooldown_s - dt).max(0.0);
    if let Some(elapsed_s) = player.parry_s {
        let elapsed_s = elapsed_s + dt;
        player.parry_s = (elapsed_s < techniques.parry.window_s).then_some(elapsed_s);
        if player.parry_s.is_none() {
            player.parry_cooldown_s = techniques.parry.cooldown_s;
        }
    }
    let technique_inflicts = Infliction::of_trigger(&session, &data, BonusTrigger::Technique);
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

    // A haul under way carries its body in front of the player; once there,
    // the body takes the Grab's blow and stands stunned.
    let mut arrived = Vec::new();
    for (entity, mut enemy, mut enemy_transform, ..) in enemies.iter_mut() {
        let Some(mut haul) = enemy.hauled else {
            continue;
        };
        // It starts below zero: the body is held while the hook flies to it.
        haul.elapsed_s += dt;
        let progress = (haul.elapsed_s / techniques.grab.haul_s).clamp(0.0, 1.0);
        let at = haul.from.lerp(haul.to, progress * (2.0 - progress));
        enemy_transform.translation.x = at.x;
        enemy.home_y = at.y + enemy.feet_offset;
        enemy_transform.translation.y = enemy.home_y;
        enemy.vertical_velocity = 0.0;
        enemy.knockback_velocity = 0.0;
        enemy.hauled = (progress < 1.0 && enemy.health > 0.0).then_some(haul);
        if enemy.hauled.is_none() {
            enemy.grounded = false;
            arrived.push((entity, enemy.hurtbox(&enemy_transform), true));
        }
    }
    // A hook thrown at a body too heavy to haul strikes it where it stands
    // once it gets there, and is reeled back from the spot it bit.
    for mut hook in &mut hooks {
        let HookAim::Strike(target) = hook.aim else {
            continue;
        };
        if hook.bit_at.is_some() || hook.elapsed_s < techniques.grab.throw_s + techniques.grab.fly_s
        {
            continue;
        }
        let body = enemies
            .get(target)
            .ok()
            .filter(|(_, enemy, ..)| enemy.health > 0.0)
            .map(|(_, enemy, enemy_transform, ..)| enemy.hurtbox(enemy_transform));
        hook.bit_at = Some(body.map_or(middle, |body| body.center()));
        if let Some(body) = body {
            arrived.push((target, body, false));
        }
    }
    for (entity, body, hauled) in arrived {
        land_the_blow(
            landing!(),
            &mut player,
            Blow {
                area: body,
                from_x: feet.x,
                source: BlowSource::Grab,
                damage: techniques.grab.damage,
                flinch_s: techniques.grab.stun_s,
                target: Some(entity),
                inflicts: technique_inflicts,
                boost: 1.0,
            },
            &mut enemies,
        );
        if !hauled {
            continue;
        }
        play_effect_over(
            &mut commands,
            &sheets,
            "vfx_stunned",
            Vec3::new(body.center().x, body.max.y + 0.2 * H_WORLD_UNITS, 8.0),
            0.4,
            techniques.grab.stun_s,
            false,
        );
    }

    // A Pounce reached its enemy: the player lands on the floor beside it,
    // the blow lands on it, and Ricochet carries the leap on to the next.
    if let Some(leap) = player.pounce_landed.take() {
        let landed_on = leap
            .target
            .and_then(|target| enemies.get(target).ok())
            .filter(|(_, enemy, ..)| enemy.health > 0.0)
            .map(|(_, enemy, enemy_transform, ..)| enemy.hurtbox(enemy_transform));
        if let Some(body) = landed_on {
            land_the_blow(
                landing!(),
                &mut player,
                Blow {
                    area: body,
                    from_x: feet.x,
                    source: BlowSource::Pounce,
                    damage: techniques.pounce.blow.damage,
                    flinch_s: 0.4,
                    target: leap.target,
                    inflicts: technique_inflicts,
                    boost: 1.0,
                },
                &mut enemies,
            );
        }
        let next = (leap.bounces_left > 0 && leap.target.is_some())
            .then(|| {
                in_sight(
                    &enemies,
                    &platforms,
                    middle,
                    techniques.pounce.range_h,
                    |_| true,
                )
                .into_iter()
                .find(|(entity, _)| Some(*entity) != leap.target)
            })
            .flatten();
        if let Some((target, body)) = next {
            // Ricochet: the floor pushed off as the leap carries on.
            commands.write_message(BonusTell {
                at: TellAt::Player,
                effect: TellEffect::new("air_burst", 0.8).at_the_feet(),
            });
            leap_at(
                &mut player,
                (feet, Some(target), beside(body, feet)),
                leap.bounces_left - 1,
                &data,
            );
        }
    }

    // A parry that turned a hit aside answers whoever threw it.
    if let Some(target) = player.riposte.take() {
        let answered = enemies
            .get(target)
            .ok()
            .filter(|(_, enemy, ..)| enemy.health > 0.0)
            .map(|(_, enemy, enemy_transform, ..)| enemy.hurtbox(enemy_transform));
        let riposte = &techniques.parry.riposte;
        let riposte_damage = riposte.damage
            * session.bonus_multiplier(&data, "parry_wave", "riposte_damage_multiplier");
        if let Some(body) = answered {
            player.facing = if body.center().x < middle.x {
                -1.0
            } else {
                1.0
            };
            player.start_action(
                PlayerAction::Strike {
                    strike: riposte.strike,
                    speed: 1.0,
                },
                riposte.strike.clip(clips).duration_s(),
            );
            land_the_blow(
                landing!(),
                &mut player,
                Blow {
                    area: body,
                    from_x: feet.x,
                    source: BlowSource::Riposte,
                    damage: riposte_damage,
                    flinch_s: techniques.parry.stun_s,
                    target: Some(target),
                    inflicts: technique_inflicts,
                    boost: 1.0,
                },
                &mut enemies,
            );
        }
        // Parry Wave: the parry stuns everything around the player.
        if session.has_bonus("parry_wave") {
            let reach = session.bonus_effect(&data, "parry_wave", "wave_radius_h") * H_WORLD_UNITS;
            commands.write_message(BonusTell {
                at: TellAt::Player,
                effect: TellEffect::new("air_burst", 1.2).at_the_feet(),
            });
            for (_, mut enemy, enemy_transform, ..) in enemies.iter_mut() {
                let body = enemy.hurtbox(&enemy_transform);
                if enemy.health <= 0.0
                    || enemy.armor > 0
                    || enemy.behavior == "boss"
                    || body.center().distance(middle) > reach
                {
                    continue;
                }
                enemy.hurt_timer = enemy.hurt_timer.max(techniques.parry.stun_s);
                enemy.windup_remaining = 0.0;
                enemy.combo_hit_pending = None;
                enemy.stance = None;
                enemy.countering = false;
            }
        }
    }

    // The keys: each technique only once it is earned, and only with the
    // player free to use it.
    let free = player.dying_s.is_none()
        && !player.held_still
        && player.dash_s.is_none()
        && player.climbing.is_none()
        && player.ledge_climb.is_none()
        && player.pounce.is_none()
        && !player.slamming;
    if !free {
        return;
    }
    let pressed = |action| controls.just_pressed(action, &keys);
    if pressed(GameAction::Parry)
        && session.has_bonus("parry")
        && player.parry_s.is_none()
        && player.parry_cooldown_s == 0.0
    {
        player.parry_s = Some(0.0);
        player.strike = None;
        player.start_action(PlayerAction::Parry, techniques.parry.window_s);
        sounds.push(SoundCue::MeleeSwing);
    }
    if pressed(GameAction::Grab) && session.has_bonus("grab") && player.grab_cooldown_s == 0.0 {
        let count = usize::try_from(session.bonus_effect(&data, "double_grab", "grabbed") as i64)
            .unwrap_or(0)
            .max(1);
        // Only the way the player faces: the hook is never thrown backwards.
        let facing = player.facing;
        let grabbed = in_sight(
            &enemies,
            &platforms,
            middle,
            techniques.grab.range_h,
            |enemy| enemy.behavior != "boss" && enemy.armor == 0,
        )
        .into_iter()
        .filter(|(_, body)| facing * (body.center().x - middle.x) > 0.0)
        .collect::<Vec<_>>();
        if !grabbed.is_empty() {
            for (place, (entity, body)) in grabbed.into_iter().take(count).enumerate() {
                let Ok((_, mut enemy, ..)) = enemies.get_mut(entity) else {
                    continue;
                };
                let ahead = (0.9 + 0.7 * place as f32) * H_WORLD_UNITS;
                enemy.hauled = Some(Haul {
                    from: Vec2::new(body.center().x, body.min.y),
                    to: feet + Vec2::new(player.facing * ahead, 0.0),
                    elapsed_s: -(techniques.grab.throw_s + techniques.grab.fly_s),
                });
                GrabHook::throw(&mut commands, HookAim::Body(entity));
                enemy.engaged = true;
                enemy.jump = None;
                enemy.windup_remaining = 0.0;
                enemy.combo_hit_pending = None;
                enemy.stance = None;
                enemy.countering = false;
            }
            player.strike = None;
            player.start_action(
                PlayerAction::Strike {
                    strike: crate::data::MeleeStrike::Grab,
                    speed: 1.0,
                },
                clips.grab.duration_s(),
            );
            player.grab_cooldown_s = techniques.grab.cooldown_s
                * session.bonus_multiplier(&data, "double_grab", "grab_cooldown_multiplier");
            sounds.push(SoundCue::MeleeSwing);
        } else {
            // No one to haul: the hook is thrown ahead all the same, as far as
            // it reaches or up to the platform in the way, and reeled in.
            let reach = techniques.grab.range_h * H_WORLD_UNITS;
            let direction = Vec2::new(player.facing, 0.0);
            let (mut free, mut blocked) = (0.0, reach);
            if !platforms.blocks_sight(middle, middle + direction * reach) {
                free = reach;
            }
            while blocked - free > 2.0 {
                let mid = (free + blocked) / 2.0;
                if platforms.blocks_sight(middle, middle + direction * mid) {
                    blocked = mid;
                } else {
                    free = mid;
                }
            }
            // The first body on the way stops it, and is struck.
            let line = middle.y + 0.15 * H_WORLD_UNITS;
            let struck = enemies
                .iter()
                .filter(|(_, enemy, ..)| enemy.health > 0.0 && enemy.hauled.is_none())
                .map(|(entity, enemy, enemy_transform, ..)| {
                    (entity, enemy.hurtbox(enemy_transform))
                })
                .filter(|(_, body)| {
                    body.min.y <= line + 0.15 * H_WORLD_UNITS
                        && body.max.y >= line - 0.15 * H_WORLD_UNITS
                })
                .map(|(entity, body)| {
                    let near_edge = if player.facing > 0.0 {
                        body.min.x - middle.x
                    } else {
                        middle.x - body.max.x
                    };
                    (entity, near_edge.max(0.0), body)
                })
                .filter(|(_, near, body)| {
                    *near <= free && player.facing * (body.center().x - middle.x) > 0.0
                })
                .min_by(|a, b| a.1.total_cmp(&b.1));
            // A strike costs the whole cooldown, as a haul does, so the hook
            // cannot be thrown again and again at armor.
            let (aim, cooldown_s, sound) = match struck {
                Some((entity, ..)) => (
                    HookAim::Strike(entity),
                    techniques.grab.cooldown_s,
                    SoundCue::MeleeSwing,
                ),
                None => (
                    HookAim::Air(middle + direction * free),
                    techniques.grab.whiff_cooldown_s,
                    SoundCue::MeleeMiss,
                ),
            };
            GrabHook::throw(&mut commands, aim);
            player.strike = None;
            player.start_action(
                PlayerAction::Strike {
                    strike: crate::data::MeleeStrike::GrabWhiff,
                    speed: 1.0,
                },
                clips.grab_whiff.duration_s(),
            );
            player.grab_cooldown_s = cooldown_s;
            sounds.push(sound);
        }
    }
    if pressed(GameAction::Pounce) && session.has_bonus("pounce") && player.pounce_cooldown_s == 0.0
    {
        let target = in_sight(
            &enemies,
            &platforms,
            middle,
            techniques.pounce.range_h,
            |_| true,
        )
        .into_iter()
        .next();
        if let Some((entity, body)) = target {
            let bounces = u8::try_from(session.bonus_effect(&data, "ricochet", "bounces") as i64)
                .unwrap_or(0);
            leap_at(
                &mut player,
                (feet, Some(entity), beside(body, feet)),
                bounces,
                &data,
            );
            player.pounce_cooldown_s = techniques.pounce.cooldown_s;
        } else {
            // No one in sight: the leap is made all the same, ahead, and
            // stops short of a wall.
            let room_width = data
                .rooms
                .get(&session.room_id)
                .map_or(f32::MAX, |room| room.size.width_h * H_WORLD_UNITS);
            let wanted = (feet.x + player.facing * techniques.pounce.whiff_h * H_WORLD_UNITS)
                .clamp(HALF_BODY_WIDTH, room_width - HALF_BODY_WIDTH);
            let to = Vec2::new(platforms.blocked_x(feet.x, wanted, feet.y), feet.y);
            leap_at(&mut player, (feet, None, to), 0, &data);
            player.pounce_cooldown_s = techniques.pounce.whiff_cooldown_s;
        }
        sounds.push(SoundCue::Jump);
    }
}

/// Sets the player leaping from `from` to `to`, at `target` when there is
/// one.
fn leap_at(
    player: &mut PlayerBody,
    (from, target, to): (Vec2, Option<Entity>, Vec2),
    bounces_left: u8,
    data: &GameData,
) {
    let pounce = &data.gameplay.player.techniques.pounce;
    player.facing = if to.x < from.x { -1.0 } else { 1.0 };
    player.pounce = Some(PounceLeap {
        from,
        to,
        target,
        elapsed_s: 0.0,
        bounces_left,
    });
    player.strike = None;
    player.combo_step = 0;
    let clip = pounce.blow.strike.clip(&data.player_animations.clips);
    player.start_action(
        PlayerAction::Strike {
            strike: pounce.blow.strike,
            speed: clip.duration_s() / (pounce.leap_s + 0.15),
        },
        pounce.leap_s + 0.15,
    );
}

/// What a dash carries: Toxic Dash's cloud where it set off, Blazing Dash's
/// fire along the floor it crossed, Dash Strike's blow and Frost Dash's chill
/// on every enemy it passes through, and Spark Dash's arc where it ends.
pub(in crate::game) fn power_the_dash(
    mut commands: Commands,
    resources: TechniqueResources,
    mut players: Query<(&mut PlayerBody, &Transform), Without<EnemyBody>>,
    mut enemies: MeleeEnemiesQuery,
) {
    let TechniqueResources {
        time,
        data,
        mut session,
        mut random,
        sheets,
        mut sounds,
        ..
    } = resources;
    let Ok((mut player, transform)) = players.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let feet = transform.translation.truncate() - Vec2::new(0.0, 0.5 * H_WORLD_UNITS);
    let effect = |session: &RunSession, id: &str, key: &str| session.bonus_effect(&data, id, key);
    if let Some(origin) = player.dash_origin.take()
        && session.has_bonus("toxic_dash")
    {
        let at = origin.truncate() - Vec2::new(0.0, 0.5 * H_WORLD_UNITS);
        Ground::cloud(
            &mut commands,
            &data,
            &sheets,
            (at, data.gameplay.statuses.cloud.dash_radius_h),
            effect(&session, "toxic_dash", "cloud_s"),
        );
    }
    if player.dash_s.is_some() {
        // Blazing Dash: fire every `spacing_h` along the floor crossed.
        let spacing = data.gameplay.statuses.fire_trail.spacing_h * H_WORLD_UNITS;
        player.trail_run += player.velocity.x.abs() * dt;
        while player.trail_run >= spacing {
            player.trail_run -= spacing;
            if player.grounded && session.has_bonus("blazing_dash") {
                let direction = if player.velocity.x < 0.0 { -1.0 } else { 1.0 };
                if !player.trail_lit {
                    player.trail_lit = true;
                    sounds.push(SoundCue::FireTrailLit);
                }
                Ground::fire(
                    &mut commands,
                    &data,
                    &sheets,
                    (feet, direction),
                    effect(&session, "blazing_dash", "burn_dps"),
                    effect(&session, "blazing_dash", "trail_s"),
                );
            }
        }
        // Every enemy the dash passes through, once a dash.
        let striking = session.has_bonus("dash_strike");
        let chill = u8::try_from(effect(&session, "frost_dash", "chill") as i64).unwrap_or(0);
        let strike_damage = data.gameplay.player.techniques.dash_strike.damage
            * session.bonus_multiplier(&data, "relentless", "dash_strike_damage_multiplier");
        let body = player_hurtbox(transform.translation, &data);
        let passed = enemies
            .iter()
            .filter(|(entity, enemy, enemy_transform, ..)| {
                enemy.health > 0.0
                    && !player.dashed_through.contains(entity)
                    && !enemy.hurtbox(enemy_transform).intersect(body).is_empty()
            })
            .map(|(entity, enemy, enemy_transform, ..)| (entity, enemy.hurtbox(enemy_transform)))
            .collect::<Vec<_>>();
        let powers = Powers::of(&session, &data);
        for (entity, enemy_body) in passed {
            player.dashed_through.push(entity);
            let frost = Infliction { chill, ..default() };
            if striking {
                let inflicts =
                    Infliction::of_trigger(&session, &data, BonusTrigger::Technique).and(frost);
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
                        area: enemy_body,
                        from_x: feet.x,
                        source: BlowSource::DashStrike,
                        damage: strike_damage,
                        flinch_s: 0.24,
                        target: Some(entity),
                        inflicts,
                        boost: 1.0,
                    },
                    &mut enemies,
                );
            } else if chill > 0
                && let Ok((_, mut enemy, ..)) = enemies.get_mut(entity)
            {
                let armored = enemy.armor > 0;
                enemy.statuses.inflict(frost, &powers, armored);
                enemy.engaged = true;
            }
        }
    }
    if player.dash_ended && session.has_bonus("spark_dash") {
        commands.write_message(Power::Arc {
            from: feet + Vec2::new(0.0, 0.5 * H_WORLD_UNITS),
            damage: effect(&session, "spark_dash", "arc_damage"),
            jumps: u8::try_from(effect(&session, "spark_dash", "arc_jumps") as i64).unwrap_or(0),
            hit: Vec::new(),
        });
        play_effect(
            &mut commands,
            &sheets,
            "vfx_electric_burst",
            transform.translation.with_z(6.5),
            0.8,
            false,
        );
        sounds.push(SoundCue::Electricity);
    }
}
