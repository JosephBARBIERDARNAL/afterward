//! What goes off beyond the body a blow reached — an arc, a bolt, a blast —
//! released the frame after it was set off, and the fire the powers leave on
//! the floor.

use super::{
    blows::{Blow, BlowSource, LandingResources, MeleeEnemiesQuery, land_the_blow},
    dust,
    statuses::{Infliction, PowerKind, Powers},
    *,
};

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
    },
    /// Lightning called down on `target`, or on the enemy nearest `near`
    /// in sight within `reach_h`.
    Bolt {
        target: Option<Entity>,
        near: Vec2,
        reach_h: f32,
        damage: f32,
    },
    /// A burst at `at`, reaching every enemy within `radius_h` but `spare`.
    Blast {
        at: Vec2,
        radius_h: f32,
        damage: f32,
        inflicts: Infliction,
        kind: PowerKind,
        spare: Option<Entity>,
    },
}

/// Fire lying on the floor (Slow Fuse): every enemy standing in it is set
/// burning.
#[derive(Component)]
pub(crate) struct Ground {
    pub(crate) area: Rect,
    pub(crate) left_s: f32,
    pub(crate) burn_dps: f32,
}

impl Ground {
    /// Fire on the floor, the patch's middle at `at`: a jet of fire blowing
    /// the way `direction` (1 or -1) points from its back edge, looping.
    pub(crate) fn fire(
        commands: &mut Commands,
        data: &GameData,
        sheets: &SpriteSheets,
        (at, direction): (Vec2, f32),
        burn_dps: f32,
        left_s: f32,
    ) {
        let trail = &data.gameplay.statuses.fire_trail;
        let size = Vec2::new(trail.size_h.width, trail.size_h.height) * H_WORLD_UNITS;
        let area = Rect::from_center_size(at + Vec2::new(0.0, size.y / 2.0), size);
        let mut light = lighting::Light::from(&data.gameplay.lighting.lights.hazard);
        light.reach_h = Vec2::new(trail.size_h.width * 0.6, 0.0);
        light.offset_h = Vec2::new(-light.reach_h.x / 2.0, trail.size_h.height * 0.3);
        let mut ground = commands.spawn((
            Transform::from_translation(area.center().extend(3.6)),
            Visibility::default(),
            light,
            Self {
                area,
                left_s,
                burn_dps,
            },
            RoomEntity,
        ));
        let Some(sheet) = sheets.0.get("vfx_flamethrower") else {
            return;
        };
        // The jet's nozzle is 6 px in from the end of its 128 by 48 frame,
        // and it licks the floor 42 px down.
        let jet =
            Vec2::new(sheet.frame_size.x / sheet.frame_size.y, 1.0) * trail.jet_h * H_WORLD_UNITS;
        let offset = Vec2::new(
            direction * (jet.x * (0.5 - 6.0 / 128.0) - size.x / 2.0),
            jet.y * (42.0 / 48.0 - 0.5) - size.y / 2.0,
        );
        // Each patch starts on its own frame, so the trail does not pulse
        // as one.
        let frame =
            usize::try_from((at.x / size.x).rem_euclid(sheet.frames as f32) as i64).unwrap_or(0);
        let mut sprite = Sprite::from_atlas_image(
            sheet.image.clone(),
            TextureAtlas {
                layout: sheet.layout.clone(),
                index: frame,
            },
        );
        sprite.custom_size = Some(jet);
        sprite.flip_x = direction < 0.0;
        ground.with_child((
            sprite,
            Transform::from_translation(offset.extend(0.0)),
            AnimatedSprite {
                sheet: "vfx_flamethrower".to_owned(),
                frame,
                frames: sheet.frames,
                timer: Timer::from_seconds(1.0 / sheet.fps, TimerMode::Repeating),
                looping: true,
            },
        ));
    }
}

#[derive(SystemParam)]
pub(in crate::game) struct PowerResources<'w> {
    pub(super) time: Res<'w, Time>,
    pub(super) data: Res<'w, GameData>,
    pub(super) session: ResMut<'w, RunSession>,
    pub(super) random: ResMut<'w, RandomState>,
    pub(super) sheets: Res<'w, SpriteSheets>,
    pub(super) sounds: ResMut<'w, SoundQueue>,
}

/// The middle of each living enemy, for the powers that look for the nearest.
pub(super) fn living(enemies: &MeleeEnemiesQuery) -> Vec<(Entity, Vec2, Rect)> {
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
pub(super) fn strike(
    resources: LandingResources<'_, '_, '_>,
    player: &mut PlayerBody,
    (target, body): (Entity, Rect),
    damage: f32,
    (source, inflicts): (BlowSource, Infliction),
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
            boost: 1.0,
            armor_break: 1,
        },
        enemies,
    );
}

/// Releases what the blows of the frame before set off: the arcs, bolts,
/// and blasts of `Power`.
pub(in crate::game) fn release_the_powers(
    mut commands: Commands,
    resources: PowerResources,
    mut powers: MessageReader<Power>,
    mut players: Query<&mut PlayerBody, Without<EnemyBody>>,
    mut enemies: MeleeEnemiesQuery,
    platforms: Query<&PlatformSurface>,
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
    let platforms = Platforms(platforms.iter().collect());
    for power in released {
        let bodies = living(&enemies);
        // What leaps from body to body never passes through a platform.
        let nearest = |from: Vec2, reach: f32, skip: &[Entity]| {
            bodies
                .iter()
                .filter(|(entity, middle, _)| {
                    !skip.contains(entity)
                        && middle.distance(from) <= reach
                        && !platforms.blocks_sight(from, *middle)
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
            } => {
                let reach = book.arc_reach * H_WORLD_UNITS;
                let mut at = from;
                let mut left = jumps.saturating_add(book.extra_jumps);
                let per_arc = session.bonus_effect(&data, "plasma", "dust_per_arc");
                while let Some((entity, middle, body)) = nearest(at, reach, &hit) {
                    draw_the_arc(&mut commands, &sheets, at, middle);
                    sounds.push(SoundCue::Electricity);
                    // Plasma: an arc hitting a burning body feeds the dust.
                    if enemies
                        .get(entity)
                        .is_ok_and(|(_, enemy, ..)| enemy.statuses.burning())
                    {
                        dust::gain(&mut commands, &data, &mut session, per_arc, middle);
                    }
                    strike(
                        landing!(),
                        &mut player,
                        (entity, body),
                        damage,
                        (BlowSource::Power(PowerKind::Shock), book.shock_inflicts()),
                        &mut enemies,
                    );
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
                reach_h,
                damage,
            } => {
                let struck = target
                    .and_then(|entity| bodies.iter().find(|(other, ..)| *other == entity))
                    .copied()
                    .or_else(|| nearest(near, reach_h * H_WORLD_UNITS, &[]));
                let Some((entity, _, body)) = struck else {
                    continue;
                };
                play_effect(
                    &mut commands,
                    &sheets,
                    "vfx_lightning_strike",
                    Vec3::new(body.center().x, body.min.y + 0.9 * H_WORLD_UNITS, 7.0),
                    1.8,
                    false,
                );
                sounds.push(SoundCue::Electricity);
                lighting::flare(
                    &mut commands,
                    body.center(),
                    &data.gameplay.lighting.lights.power,
                    Some(PowerKind::Shock.color(&data)),
                );
                strike(
                    landing!(),
                    &mut player,
                    (entity, body),
                    damage,
                    (BlowSource::Power(PowerKind::Shock), book.shock_inflicts()),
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
            } => {
                // Fire bursts out of the floor under the body (half an H
                // below its middle): a burning enemy killed blows apart
                // (Combustion, the one fire blast that deals damage), and
                // any other flames burst out round it. The others are small,
                // whatever they reach: they can go off often.
                let burn = &data.gameplay.statuses.burn;
                let (sheet, size_h, middle) = match kind {
                    PowerKind::Fire => {
                        let (sheet, size_h) = if damage > 0.0 {
                            ("vfx_mech_explosion", burn.explosion_h)
                        } else {
                            (kind.burst(), burn.burst_h)
                        };
                        (
                            sheet,
                            size_h,
                            at + Vec2::Y * (size_h - 1.0) / 2.0 * H_WORLD_UNITS,
                        )
                    }
                    PowerKind::Shock => (kind.burst(), radius_h.min(1.2), at),
                };
                play_effect(
                    &mut commands,
                    &sheets,
                    sheet,
                    middle.extend(7.0),
                    size_h,
                    false,
                );
                sounds.push(match kind {
                    PowerKind::Shock => SoundCue::Electricity,
                    PowerKind::Fire => SoundCue::FireBurst,
                });
                lighting::flare(
                    &mut commands,
                    at,
                    &data.gameplay.lighting.lights.power,
                    Some(kind.color(&data)),
                );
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
                            (BlowSource::Power(kind), inflicts),
                            &mut enemies,
                        );
                    } else if let Ok((_, mut enemy, ..)) = enemies.get_mut(entity) {
                        // Nothing to hurt with: what it carries goes on as
                        // it is, armor or not.
                        enemy.statuses.inflict(inflicts, &book);
                        enemy.engaged = true;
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
        0.45,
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
            sprite.custom_size = Some(Vec2::new(length, 0.45 * H_WORLD_UNITS));
        });
    commands
        .entity(arc)
        .entry::<Transform>()
        .and_modify(move |mut transform| {
            transform.rotation = Quat::from_rotation_z(angle);
        });
}
