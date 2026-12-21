//! The techniques bought at the Hub (`player.techniques` of
//! `config/gameplay.yaml`), each on its own key once held: Grab hauls the
//! nearest enemy in sight in, and Pounce leaps onto it. Dash Strike rides
//! the dash, as does the dust the dash is infused with (`power_the_dash`).

use super::grab_hook::{GrabHook, HookAim};
use super::{
    blows::{Blow, BlowSource, LandingResources, MeleeEnemiesQuery, land_the_blow},
    dust, infusions, *,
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
        .filter(|(_, enemy, ..)| {
            enemy.health > 0.0 && enemy.hauled.is_none() && !enemy.untouchable() && may(enemy)
        })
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
/// haul, and a Pounce's landing (and Pounce+'s next leap).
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
                boost: 1.0,
                armor_break: 1,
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
            0.28,
            techniques.grab.stun_s,
            false,
        );
    }

    // A Pounce reached its enemy: the player lands on the floor beside it,
    // the blow lands on it, and Pounce+ carries the leap on to the next.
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
                    flinch_s: techniques.pounce.blow.flinch_s,
                    target: leap.target,
                    boost: 1.0,
                    armor_break: 1,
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
            // Pounce+: the floor pushed off as the leap carries on.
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

    // The keys: each technique only once it is earned, and only with the
    // player free to use it.
    let free = player.dying_s.is_none()
        && !player.held_still
        && player.dash_s.is_none()
        && player.ledge_climb.is_none()
        && player.pounce.is_none()
        && !player.slamming;
    if !free {
        return;
    }
    let pressed = |action| controls.just_pressed(action, &keys);
    let costs = &data.gameplay.dust.costs;
    let (grab_cost, pounce_cost) = (costs.grab, costs.pounce);
    if pressed(GameAction::Grab)
        && session.has_bonus("grab")
        && player.grab_cooldown_s == 0.0
        && dust::spend(&mut commands, &mut session, grab_cost, middle)
    {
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
            // A training target is fixed where it stands: the hook strikes
            // it there.
            |enemy| enemy.behavior != "boss" && enemy.armor == 0 && !enemy.training(),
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
    if pressed(GameAction::Pounce)
        && session.has_bonus("pounce")
        && player.pounce_cooldown_s == 0.0
        && dust::spend(&mut commands, &mut session, pounce_cost, middle)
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

/// What a dash carries to every enemy it passes through: Dash Strike's
/// blow, and the dust the dash is infused with.
pub(in crate::game) fn power_the_dash(
    mut commands: Commands,
    resources: TechniqueResources,
    mut players: Query<(&mut PlayerBody, &Transform), Without<EnemyBody>>,
    mut enemies: MeleeEnemiesQuery,
) {
    let TechniqueResources {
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
    let feet = transform.translation.truncate() - Vec2::new(0.0, 0.5 * H_WORLD_UNITS);
    if player.dash_s.is_some() {
        // Every enemy the dash passes through, once a dash.
        let striking = session.has_bonus("dash_strike");
        let infused = session.infusion(&data, MoveSlot::Dash).is_some();
        let strike_damage = data.gameplay.player.techniques.dash_strike.damage
            * session.bonus_multiplier(&data, "relentless", "dash_strike_damage_multiplier");
        let body = player_hurtbox(transform.translation, &data);
        let passed = enemies
            .iter()
            .filter(|(entity, enemy, enemy_transform, ..)| {
                (striking || infused)
                    && enemy.health > 0.0
                    && !player.dashed_through.contains(entity)
                    && !enemy.hurtbox(enemy_transform).intersect(body).is_empty()
            })
            .map(|(entity, enemy, enemy_transform, ..)| (entity, enemy.hurtbox(enemy_transform)))
            .collect::<Vec<_>>();
        for (entity, enemy_body) in passed {
            player.dashed_through.push(entity);
            if infused {
                infusions::touch(
                    &mut commands,
                    (&data, &sheets),
                    (&mut session, &mut sounds),
                    &mut enemies,
                    (entity, enemy_body, player.facing),
                );
            }
            if !striking {
                continue;
            }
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
                    boost: 1.0,
                    armor_break: 1,
                },
                &mut enemies,
            );
        }
    }
}
