//! The moves of the run's weapon (`config/weapons.yaml`): Attack's combo on
//! the ground and in mid-air, Heavy, and Slam. Each fills them its own way;
//! the blows land through `blows.rs` like any other.

use super::{
    blows::{Blow, BlowSource, LandingResources, MeleeEnemiesQuery, land_the_blow},
    dust,
    flecks::{FLECK_Z, FleckLook, FleckMotion, fleck, scatter},
    hitboxes::reaching,
    infusions::{self, Carried},
    kind_effects::{self, KindForm},
    *,
};
use crate::{
    data::{BladeSweep, BlowStep, WeaponConfig},
    game::player::Thrown,
};

#[derive(SystemParam)]
pub(in crate::game) struct WeaponResources<'w> {
    time: Res<'w, Time>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    controls: Res<'w, ControlBindings>,
    data: Res<'w, GameData>,
    session: ResMut<'w, RunSession>,
    random: ResMut<'w, RandomState>,
    sheets: Res<'w, SpriteSheets>,
    sounds: ResMut<'w, SoundQueue>,
}

/// The blow `thrown` names, of `weapon`.
pub(in crate::game) fn blow_of(weapon: &WeaponConfig, thrown: Thrown) -> Option<&BlowStep> {
    let blows = match thrown {
        Thrown::Attack { air: false, .. } => &weapon.attack.steps,
        Thrown::Attack { air: true, .. } => &weapon.air_attack.steps,
        Thrown::Heavy(_) => &weapon.heavy.blows,
    };
    let index = match thrown {
        Thrown::Attack { step, .. } => step,
        Thrown::Heavy(index) => index,
    };
    blows.get(index)
}

/// Throws `blow` as `thrown`: its clip plays, and it connects partway
/// through.
fn throw(player: &mut PlayerBody, data: &GameData, thrown: Thrown, blow: &BlowStep) {
    player.strike = Some(Strike {
        thrown,
        contact_in_s: blow.contact_in_s(),
    });
    player.start_action(
        PlayerAction::Strike {
            strike: blow.strike,
            speed: blow.speed,
        },
        blow.duration_s(&data.player_animations.clips),
    );
}

/// What a blade looks like: the sheet drawn over a blow's area, and whether
/// it is turned upside down.
fn blade_sheet(sweep: BladeSweep) -> (&'static str, bool) {
    match sweep {
        BladeSweep::Down => ("effect_blade_sweep", false),
        BladeSweep::Up => ("effect_blade_sweep", true),
        BladeSweep::Thrust => ("effect_blade_thrust", false),
    }
}

/// Draws the weapon's blade over `area` as a blow connects there: stretched
/// to it, so a blade grown with the dust is seen as long as it reaches.
pub(in crate::game) fn draw_the_blade(
    commands: &mut Commands,
    sheets: &SpriteSheets,
    sweep: BladeSweep,
    area: Rect,
    facing: f32,
) {
    let (key, flip_y) = blade_sheet(sweep);
    let Some(played) = play_effect(
        commands,
        sheets,
        key,
        area.center().extend(6.4),
        area.height() / H_WORLD_UNITS,
        facing < 0.0,
    ) else {
        return;
    };
    commands
        .entity(played)
        .entry::<Sprite>()
        .and_modify(move |mut sprite| {
            sprite.custom_size = Some(area.size());
            sprite.flip_y = flip_y;
        });
}

/// The run's weapon in the hero's hands.
///
/// Attack throws the next blow of the weapon's combo, on the ground or in
/// mid-air; the blow connects partway through its clip, and once it ends
/// there is the combo's window to ask for the next before the combo drops
/// back to its first blow.
///
/// Attack held long enough charges the Heavy, thrown as it is let go: the
/// press itself still throws its Attack. The Heavy's blows follow one
/// another until the last, unless something cuts them short; a weapon that
/// pours the dust into it spends all that is held as the last connects, but
/// for what its infusion costs.
///
/// Every blow reaches further the more dust the hero holds, by the weapon's
/// `dust.reach_per_unit_h`, and a weapon with a blade draws it over the blow
/// as long as it reaches.
///
/// Attack in mid-air with Down held drives the hero at the floor.
/// `player/mod.rs` owns that drop and reports the landing, and the floor
/// breaks to both sides of them.
pub(in crate::game) fn throw_weapon_moves(
    mut commands: Commands,
    resources: WeaponResources,
    mut players: Query<(&mut PlayerBody, &Transform), Without<EnemyBody>>,
    mut enemies: MeleeEnemiesQuery,
) {
    let WeaponResources {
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
    let buffer_s = data.gameplay.player.melee.buffer_s;
    let weapon = data.weapon(session.weapon.as_ref());
    if controls.just_pressed(GameAction::Attack, &keys) {
        player.attack_buffer_s = buffer_s;
    } else {
        player.attack_buffer_s = (player.attack_buffer_s - dt).max(0.0);
    }
    player.heavy_buffer_s = (player.heavy_buffer_s - dt).max(0.0);
    // The Heavy charges from the press for as long as Attack is held, and is
    // asked for as it is let go, charged.
    let charge_s = weapon.heavy.charge_s * session.weapon_multiplier(&data, "charge_multiplier");
    if controls.just_pressed(GameAction::Attack, &keys) {
        player.attack_held_s = Some(0.0);
    } else if let Some(held_s) = player.attack_held_s {
        if controls.pressed(GameAction::Attack, &keys) {
            player.attack_held_s = Some(held_s + dt);
            if held_s < charge_s && held_s + dt >= charge_s {
                commands.write_message(BonusTell {
                    at: TellAt::Player,
                    effect: TellEffect::new("charge_flare", 0.9),
                });
            }
        } else {
            player.attack_held_s = None;
            if held_s >= charge_s {
                player.heavy_buffer_s = buffer_s;
            }
        }
    }
    if player.dying_s.is_some() || player.held_still {
        player.attack_buffer_s = 0.0;
        player.heavy_buffer_s = 0.0;
        player.attack_held_s = None;
        player.strike = None;
        player.slamming = false;
        player.slam_landed = false;
        return;
    }
    // A dash or a slam lets the charge go.
    if player.dash_s.is_some() || player.slamming {
        player.attack_held_s = None;
    }
    if player.ledge_climb.is_some() || player.pounce.is_some() {
        return;
    }
    let feet = Vec2::new(
        transform.translation.x,
        transform.translation.y - 0.5 * H_WORLD_UNITS,
    );
    let facing = player.facing;
    let reach_h = weapon.blade_reach_h(session.dust, data.gameplay.dust.unit);
    if player.slam_landed {
        player.slam_landed = false;
        let slam = &weapon.slam;
        let area = blow_area(reaching(slam.hitbox_h, reach_h), feet, facing, true);
        if let Some(sweep) = slam.blade {
            for side in [-1.0, 1.0] {
                let half = if side < 0.0 {
                    Rect::new(area.min.x, area.min.y, feet.x, area.max.y)
                } else {
                    Rect::new(feet.x, area.min.y, area.max.x, area.max.y)
                };
                draw_the_blade(&mut commands, &sheets, sweep, half, side);
            }
        }
        if let Some(kind) = Carried::afforded(&session, &data, MoveSlot::Slam) {
            kind_effects::throw_along(
                &mut commands,
                &sheets,
                kind,
                KindForm::Floor,
                (area, facing),
            );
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
                area,
                from_x: feet.x,
                source: BlowSource::Slam,
                damage: slam.damage,
                flinch_s: slam.flinch_s,
                target: None,
                boost: 1.0,
                armor_break: 1,
            },
            &mut enemies,
        );
    }

    // A blow whose clip is no longer the one playing is over: a Heavy's
    // next blow follows one that played out, and anything else let it go.
    if let Some(strike) = player
        .strike
        .filter(|_| !matches!(player.action, Some(PlayerAction::Strike { .. })))
    {
        let next = match strike.thrown {
            Thrown::Heavy(index) if player.action.is_none() => {
                let next = Thrown::Heavy(index + 1);
                blow_of(weapon, next).map(|blow| (next, blow))
            }
            _ => None,
        };
        if let Some((next, blow)) = next {
            throw(&mut player, &data, next, blow);
            sounds.push(SoundCue::MeleeSwing);
        } else {
            player.strike = None;
            if let Thrown::Attack { air, .. } = strike.thrown {
                player.combo_window_s = if air {
                    weapon.air_attack.combo_window_s
                } else {
                    weapon.attack.combo_window_s
                };
            }
        }
    }
    if let Some(mut strike) = player.strike {
        let pending = strike.contact_in_s > 0.0;
        strike.contact_in_s -= dt;
        player.strike = Some(strike);
        if !pending {
            return;
        }
        let Some(blow) = blow_of(weapon, strike.thrown) else {
            return;
        };
        let area = blow.hitbox_at(feet, player.facing, reach_h);
        if strike.contact_in_s > 0.0 {
            let in_reach = enemies.iter().any(|(_, enemy, enemy_transform, ..)| {
                enemy.health > 0.0
                    && !enemy.untouchable()
                    && !enemy.hurtbox(enemy_transform).intersect(area).is_empty()
            });
            player.velocity.x = if in_reach {
                0.0
            } else {
                player.facing * blow.lunge_h_s * H_WORLD_UNITS
            };
            return;
        }
        let source = match strike.thrown {
            Thrown::Attack { air, step } => BlowSource::Attack {
                step,
                last: step + 1
                    == if air {
                        weapon.air_attack.steps.len()
                    } else {
                        weapon.attack.steps.len()
                    },
            },
            Thrown::Heavy(step) => BlowSource::Heavy {
                step,
                last: step + 1 == weapon.heavy.blows.len(),
            },
        };
        if let Some(sweep) = blow.blade {
            draw_the_blade(&mut commands, &sheets, sweep, area, player.facing);
        }
        // A Heavy that pours the dust into its last blow spends all that is
        // held as it connects, landing harder for every unit of it, but for
        // what the kind it is infused with needs.
        let poured = match (source, &weapon.heavy.spends_dust) {
            (BlowSource::Heavy { last: true, .. }, Some(spend)) if session.dust > 0.0 => {
                let pouring = session.dust - Carried::set_aside(&session, &data, MoveSlot::Heavy);
                if pouring > 0.0 {
                    dust::spend(&mut commands, &mut session, pouring, area.center());
                }
                pouring / data.gameplay.dust.unit
                    * spend.damage_per_unit
                    * session.weapon_multiplier(&data, "pour_multiplier")
            }
            _ => 0.0,
        };
        // The dust the move holds goes along with the weapon.
        if let Some(kind) = source
            .slot()
            .and_then(|slot| Carried::afforded(&session, &data, slot))
        {
            kind_effects::throw_along(
                &mut commands,
                &sheets,
                kind,
                KindForm::Swung(blow.strike.path()),
                (area, player.facing),
            );
        }
        // Flurry: the Attack combo lands harder.
        let damage = if matches!(source, BlowSource::Attack { .. }) {
            blow.damage * session.weapon_multiplier(&data, "attack_damage_multiplier")
        } else {
            blow.damage
        };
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
                area,
                from_x: feet.x,
                source,
                damage: damage + poured,
                flinch_s: blow.flinch_s,
                target: None,
                boost: (damage + poured) / blow.damage,
                armor_break: blow.armor_break,
            },
            &mut enemies,
        );
        return;
    }

    player.combo_window_s = (player.combo_window_s - dt).max(0.0);
    if player.combo_window_s == 0.0 {
        player.combo_step = 0;
    }
    if player.slamming {
        return;
    }
    let free_to_strike = player.wall_cling.is_none() && player.dash_s.is_none();
    if !free_to_strike {
        return;
    }
    if player.heavy_buffer_s > 0.0 {
        player.heavy_buffer_s = 0.0;
        player.attack_buffer_s = 0.0;
        player.combo_step = 0;
        player.combo_window_s = 0.0;
        if let Some(blow) = blow_of(weapon, Thrown::Heavy(0)) {
            throw(&mut player, &data, Thrown::Heavy(0), blow);
            sounds.push(SoundCue::MeleeSwing);
        }
        return;
    }
    if player.attack_buffer_s == 0.0 {
        return;
    }
    player.attack_buffer_s = 0.0;

    if !player.grounded && controls.pressed(GameAction::MoveDown, &keys) {
        player.slamming = true;
        player.velocity = Vec2::new(0.0, -weapon.slam.drop_speed_h_s * H_WORLD_UNITS);
        let strike = weapon.slam.strike;
        player.start_action(
            PlayerAction::Slam { strike },
            strike.clip(&data.player_animations.clips).duration_s(),
        );
        sounds.push(SoundCue::MeleeSwing);
        return;
    }

    // The combo of where the hero is: one thrown on the ground carries on
    // in mid-air from its first blow, and the other way round.
    let air = !player.grounded;
    if player.combo_in_air != air {
        player.combo_in_air = air;
        player.combo_step = 0;
    }
    let combo = if air {
        &weapon.air_attack
    } else {
        &weapon.attack
    };
    let step = player.combo_step.min(combo.steps.len().saturating_sub(1));
    let thrown = Thrown::Attack { air, step };
    let Some(blow) = blow_of(weapon, thrown) else {
        return;
    };
    player.combo_step = (step + 1) % combo.steps.len();
    player.combo_window_s = 0.0;
    throw(&mut player, &data, thrown, blow);
    sounds.push(SoundCue::MeleeSwing);
}

/// A Heavy charging is seen: the dust drawn in to the hero's hands, more of
/// it as the charge fills, in the colour of the kind the Heavy holds.
pub(in crate::game) fn gather_the_charge(
    mut commands: Commands,
    (time, data, session): (Res<Time>, Res<GameData>, Res<RunSession>),
    players: Query<(&PlayerBody, &Transform)>,
    (mut owed, mut seed): (Local<f32>, Local<u32>),
) {
    let config = &data.gameplay.dust.charge;
    let held = players.single().ok().and_then(|(player, transform)| {
        let held_s = player.attack_held_s.filter(|held| *held > config.after_s)?;
        Some((held_s, player.facing, transform.translation.truncate()))
    });
    let Some((held_s, facing, middle)) = held else {
        *owed = 0.0;
        return;
    };
    let charge_s = data.weapon(session.weapon.as_ref()).heavy.charge_s
        * session.weapon_multiplier(&data, "charge_multiplier");
    let charged = (held_s / charge_s.max(f32::EPSILON)).min(1.0);
    let color = Carried::afforded(&session, &data, MoveSlot::Heavy).map_or_else(
        || Color::from(data.gameplay.dust.bright),
        |kind| infusions::kind_color(&data, kind),
    );
    let seed = &mut *seed;
    let hands = middle + Vec2::new(facing * 0.12, -0.02) * H_WORLD_UNITS;
    *owed += time.delta_secs().min(0.05) * config.flecks_per_s * charged;
    while *owed >= 1.0 {
        *owed -= 1.0;
        let way = Vec2::from_angle(scatter(seed) * std::f32::consts::TAU);
        let from = hands + way * (0.5 + 0.5 * scatter(seed)) * config.reach_h * H_WORLD_UNITS;
        fleck(
            &mut commands,
            from.extend(FLECK_Z),
            FleckLook {
                length: 2.0 + 2.0 * scatter(seed),
                height: if scatter(seed) < 0.5 { 2.0 } else { 1.0 },
                color,
                alpha: 0.9,
                life_s: config.gather_s * (0.7 + 0.6 * scatter(seed)),
            },
            FleckMotion::Gather { from, to: hands },
        );
    }
}
