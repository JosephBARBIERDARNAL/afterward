use super::*;
use crate::data::BossPhase;
use crate::data::{
    Backdrop, ChapterConfig, EnemySlot, EnemySpawnConfig, EnemyTypeId, ProfileLayer, RoomConfig,
    SpawnedEnemy,
};
use bevy::{image::ImageLoaderSettings, sprite::Anchor};

const ENEMY_SPRITE_SCALE: f32 = 0.62;

/// What building a room reads and writes: the rooms themselves and the run
/// it is built for.
#[derive(SystemParam)]
pub(super) struct RoomBuild<'w> {
    data: Res<'w, GameData>,
    session: ResMut<'w, RunSession>,
    random: ResMut<'w, RandomState>,
}

/// What a room's scenery is drawn with: its images and sprite sheets, its
/// art in every colorway, and the shaders of its backdrop.
#[derive(SystemParam)]
pub(super) struct RoomArt<'w> {
    asset_server: Res<'w, AssetServer>,
    pub(super) sheets: Res<'w, SpriteSheets>,
    colorways: Res<'w, ColorwayImages>,
    shaders: ShaderAssets<'w>,
    bloom: bloom::BloomArt<'w>,
}

pub(super) fn spawn_room(
    mut commands: Commands,
    build: RoomBuild,
    mut camera: Query<(&mut Transform, &mut RoomCamera), With<RoomCamera>>,
    mut art: RoomArt,
) {
    let RoomBuild {
        data,
        mut session,
        mut random,
    } = build;
    if session.world_loaded {
        return;
    }
    let Some(room) = data.rooms.get(&session.room_id) else {
        return;
    };
    let chapter = data.chapter(session.chapter_id);
    draw_room(&mut commands, room, chapter, &data, &mut art);
    let sheets = &*art.sheets;
    if !session.walked_in {
        session.skyline_slide = 0.0;
        spawn_room_player(
            &mut commands,
            room,
            &data,
            sheets,
            chapter.blackout.as_ref(),
        );
    }
    session.wave = 0;
    session.untouched = true;
    session.flawless = false;
    session.habits = default();
    session.wave_wait_s = 0.0;
    session.arrivals.clear();
    if session.has_enemies(&data) {
        spawn_enemies(
            &mut commands,
            room,
            chapter,
            &data,
            sheets,
            Some(0),
            Some(&mut random),
        );
    }

    if let Ok((mut transform, mut rig)) = camera.single_mut() {
        rig.size_h = Vec2::new(room.size.width_h, room.size.height_h);
        let center_h = rig.clamp_center_h(
            Vec2::new(room.spawn().x_h, room.spawn().y_h + 0.5),
            &data.gameplay,
        );
        transform.translation.x = center_h.x * H_WORLD_UNITS;
        transform.translation.y = center_h.y * H_WORLD_UNITS;
    }
    session.world_loaded = true;
}

pub(super) fn draw_room(
    commands: &mut Commands,
    room: &RoomConfig,
    chapter: &ChapterConfig,
    data: &GameData,
    art: &mut RoomArt,
) {
    let (asset_server, sheets, colorways) = (&*art.asset_server, &*art.sheets, &*art.colorways);
    let opened = chapter.has_gates().then(|| room.with_doorways(&data.props));
    let room = opened.as_ref().unwrap_or(room);
    let shaders = &mut art.shaders;
    let look = room.look.as_ref().unwrap_or(&chapter.look);
    let colorway = look.colorway.as_ref();
    let bloom = chapter
        .bloom
        .filter(|_| room.room_id != RoomConfig::HUB_ID)
        .map(|config| art.bloom.open(commands, room, config));
    if let Some(mirror) = chapter.mirror
        && room.room_id != RoomConfig::HUB_ID
    {
        mirror::raise(commands, room, mirror);
    }
    if let Some(blackout) = &chapter.blackout
        && room.room_id != RoomConfig::HUB_ID
    {
        blackout::lay_the_dark(commands, room, data, blackout, asset_server);
    }
    // The profiles are mixed rather than laid one over the other. Their skies
    // are blended in equal parts, each drawn over the ones before it at the
    // share that leaves them all even; a plain color is a sky like any other,
    // with no layers. Their layers are then dealt together from the furthest
    // to the nearest, by how fast each scrolls, so one skyline's far towers
    // stand behind the other's near ones.
    let view_size = Vec2::new(
        data.gameplay.viewport_width_h(),
        data.gameplay.viewport.height_h,
    ) * H_WORLD_UNITS;
    // A sky the room hides is left out of the blend, so the others stay even.
    let mut profiles = Vec::new();
    let mut skies = Vec::new();
    let mut drawn_skies = 0;
    for (index, backdrop) in look.background_profiles.iter().enumerate() {
        match backdrop {
            Backdrop::Profile(name) => {
                let Some(profile) = data.backgrounds.profiles.get(name) else {
                    continue;
                };
                profiles.push((name.as_str(), profile));
                if look.shows_layer(name, ProfileLayer::Sky) {
                    drawn_skies += 1;
                    let alpha = look.layer_opacity(name, ProfileLayer::Sky) / drawn_skies as f32;
                    let drift = look.layer_drift(name, ProfileLayer::Sky);
                    skies.push((
                        index,
                        profile,
                        profile.backdrop.as_str(),
                        0.0,
                        alpha,
                        drift,
                        None,
                        None,
                        profile.mirror_repeat,
                    ));
                }
            }
            // One view tall like a profile's sky, and as wide as the room
            // with a view to spare on each side, standing still behind it.
            Backdrop::Color(color) => {
                drawn_skies += 1;
                let alpha = 1.0 / drawn_skies as f32;
                let tile = Vec2::new(
                    room.size.width_h * H_WORLD_UNITS + 2.0 * view_size.x,
                    view_size.y,
                );
                let base_x = room.size.width_h * H_WORLD_UNITS / 2.0;
                // Drawn as a layer is, so the light tells it from the room.
                let sky = shaders.city_lights.add(CityLightsMaterial::new(
                    Handle::default(),
                    Color::from(*color).with_alpha(alpha),
                    index,
                    &data.gameplay.effects.city_lights,
                    Color::NONE,
                ));
                commands.spawn((
                    Mesh2d(shaders.quad.0.clone()),
                    MeshMaterial2d(sky),
                    Transform::from_xyz(base_x, 0.0, -80.0 + index as f32)
                        .with_scale(tile.extend(1.0)),
                    BackgroundParallax {
                        base_x,
                        factor: 1.0,
                        tile,
                        drift: 0.0,
                        sway: None,
                    },
                    RoomEntity,
                ));
            }
        }
    }
    let first_layer = look.background_profiles.len();
    let mut scenery = profiles
        .iter()
        .flat_map(|(name, profile)| {
            profile
                .layers
                .iter()
                .enumerate()
                .filter(|(index, _)| look.shows_layer(name, ProfileLayer::Scenery(*index)))
                .map(|(index, layer)| {
                    let layer_ref = ProfileLayer::Scenery(index);
                    let opacity = look.layer_opacity(name, layer_ref);
                    let drift = look.layer_drift(name, layer_ref);
                    (
                        *profile,
                        layer.asset.as_str(),
                        layer.parallax,
                        opacity,
                        drift,
                        layer.sway,
                        layer.animation,
                        layer.mirrored(profile),
                    )
                })
        })
        .collect::<Vec<_>>();
    scenery.sort_by(|first, second| first.2.total_cmp(&second.2));
    // The haze of the room's mood thickens over the layers furthest off: the
    // skies, standing still, take it all, the nearest layer the least.
    let mood = &chapter.mood;
    let nearest = scenery
        .last()
        .map_or(1.0, |layer| layer.2)
        .max(f32::EPSILON);
    let haze_at = |parallax: f32| {
        let thickness = mood.haze_far + (mood.haze_near - mood.haze_far) * (parallax / nearest);
        Color::from(mood.haze).with_alpha(thickness.clamp(0.0, 1.0))
    };
    // Every sky stands at its place in the list, the layers after them all.
    let layers = skies.into_iter().chain(scenery.into_iter().enumerate().map(
        |(index, (profile, asset, parallax, alpha, drift, sway, animation, mirrored))| {
            (
                first_layer + index,
                profile,
                asset,
                parallax,
                alpha,
                drift,
                sway,
                animation,
                mirrored,
            )
        },
    ));
    for (depth, profile, asset, parallax, alpha, drift, sway, animation, mirrored) in layers {
        let tile = Vec2::new(profile.tile_width_h(), profile.tile_h) * H_WORLD_UNITS;
        let (first_tile, last_tile) = if profile.repeat_horizontal {
            (
                -2,
                (room.size.width_h * H_WORLD_UNITS / tile.x).ceil() as i32 + 2,
            )
        } else {
            (0, 0)
        };
        let source_size = Vec2::new(
            profile.source_size_px.width as f32,
            profile.source_size_px.height as f32,
        );
        let bloom_material = bloom
            .as_ref()
            .filter(|_| asset.starts_with("background/bloom/"))
            .map(|mask| {
                let px_per_h = profile.source_size_px.height as f32 / profile.tile_h;
                let frames = animation.map(|animation| LayerFrames::new(&animation, source_size));
                art.bloom
                    .materials
                    .add(mask.sky(asset_server, asset, alpha, px_per_h, frames))
            });
        let city_material = bloom_material.is_none().then(|| {
            let filtering = profile.filtering;
            let image = asset_server
                .load_builder()
                .with_settings(move |settings: &mut ImageLoaderSettings| {
                    settings.sampler = filtering.into();
                })
                .load(asset.to_string());
            shaders.city_lights.add(
                CityLightsMaterial::new(
                    image,
                    Color::WHITE.with_alpha(alpha),
                    depth,
                    &data.gameplay.effects.city_lights,
                    haze_at(parallax),
                )
                .animated(animation, source_size),
            )
        });
        for tile_index in first_tile..=last_tile {
            let base_x = (tile_index as f32 + 0.5) * tile.x;
            let reflected = mirrored && tile_index % 2 != 0;
            let scale = Vec3::new(if reflected { -tile.x } else { tile.x }, tile.y, 1.0);
            let mut tile_entity = commands.spawn((
                Mesh2d(shaders.quad.0.clone()),
                // `update_background_parallax` keeps it centered on the
                // camera vertically.
                Transform::from_xyz(base_x, 0.0, -80.0 + depth as f32).with_scale(scale),
                BackgroundParallax {
                    base_x,
                    factor: parallax,
                    tile,
                    drift: drift * H_WORLD_UNITS,
                    sway,
                },
                RoomEntity,
            ));
            if let Some(material) = &bloom_material {
                tile_entity.insert((MeshMaterial2d(material.clone()), bloom::BloomSky));
            }
            if let Some(material) = &city_material {
                tile_entity.insert(MeshMaterial2d(material.clone()));
            }
        }
    }

    spawn_room_platforms(commands, room, data);
    room_art::draw(
        commands,
        room,
        chapter,
        data,
        (asset_server, sheets, colorways),
        bloom
            .as_ref()
            .map(|mask| (mask, &shaders.quad.0, &mut *art.bloom.materials)),
    );
    devices::spawn_devices(commands, room, data, asset_server, colorways, colorway);
    training::raise_targets(commands, room, chapter, data, sheets);
    if opened.is_some() {
        passage::spawn_gates(commands, room, data, (asset_server, colorways), colorway);
    }
}

/// Spawns the colliders of the room's platforms and solid props;
/// `room_art::draw` draws them.
pub(super) fn spawn_room_platforms(commands: &mut Commands, room: &RoomConfig, data: &GameData) {
    for surface in PlatformSurface::of_room(room, data) {
        commands.spawn((surface, RoomEntity));
    }
}

#[cfg(test)]
pub(super) fn spawn_player(
    commands: &mut Commands,
    room: &RoomConfig,
    data: &GameData,
    sheets: &SpriteSheets,
) {
    spawn_room_player(commands, room, data, sheets, None);
}

pub(super) fn spawn_room_player(
    commands: &mut Commands,
    room: &RoomConfig,
    data: &GameData,
    sheets: &SpriteSheets,
    blackout: Option<&crate::data::Blackout>,
) {
    let animations = &data.player_animations;
    let key = "player_idle";
    let Some(sheet) = sheets.0.get(key) else {
        return;
    };
    let mut sprite = Sprite::from_atlas_image(
        sheet.image.clone(),
        TextureAtlas {
            layout: sheet.layout.clone(),
            index: 0,
        },
    );
    // Draw the body `body_height_h` tall with its feet on the collision box's
    // baseline; the anchor sits at the box's center, half an H above the feet.
    sprite.custom_size = Some(
        sheet.frame_size * animations.body_height_h * H_WORLD_UNITS / animations.body_height_px,
    );
    let px_per_h = animations.body_height_px / animations.body_height_h;
    let body_center_from_bottom_px = sheet.frame_size.y - animations.feet_row_px + px_per_h / 2.0;
    let mut hero = commands.spawn((
        sprite,
        Anchor(Vec2::new(
            0.0,
            body_center_from_bottom_px / sheet.frame_size.y - 0.5,
        )),
        Transform::from_xyz(
            room.spawn().x_h * H_WORLD_UNITS,
            (room.spawn().y_h + 0.5) * H_WORLD_UNITS,
            4.0,
        ),
        AnimatedSprite {
            sheet: key.to_string(),
            frame: 0,
            frames: sheet.frames,
            timer: Timer::from_seconds(1.0 / sheet.fps, TimerMode::Repeating),
            looping: true,
        },
        PlayerBody::default(),
        RoomEntity,
        // The hero is drawn in its own colours, over the light: the room's
        // mood would grade it toward its blue like the rest of the room.
        Unlit,
        // Ringed light then dark, so it reads on any chapter's backdrop.
        shaders::Outlined,
    ));
    if room.room_id == RoomConfig::HUB_ID {
        hero.insert(hub::HubHero);
    } else if let Some(blackout) = blackout {
        blackout::light_the_hero(&mut hero, blackout);
    }
}

/// Spawns the enemies of `room` played in `chapter`: those of `wave`, or
/// all of them without one. With `rolls`, each regular enemy (a boss never)
/// rolls for its slot's stronger type and for armor (`room_flow.enemy_rolls`),
/// the two rolls apart; without, each walks in as its chapter stands it, as
/// the editor shows it.
pub(super) fn spawn_enemies(
    commands: &mut Commands,
    room: &RoomConfig,
    chapter: &ChapterConfig,
    data: &GameData,
    sheets: &SpriteSheets,
    wave: Option<u8>,
    mut rolls: Option<&mut RandomState>,
) {
    // Only the enemies of `wave`, or all of them without one (the editor
    // shows every wave at once). Those of the wave a room opens with appear
    // one after another, evenly spread over the intro window; those of a
    // later wave rise at once, each held for as long as that takes (in a run,
    // `combat::send_in_the_next_wave` brings them in one by one instead).
    // Neither knows where the player is until it sees them.
    let appear_spread_s = data.gameplay.room_flow.room_intro.enemy_appear_spread_s;
    let arriving = wave.is_some_and(|wave| wave > 0);
    let spawns = room
        .enemy_spawns
        .iter()
        .filter(|spawn| wave.is_none_or(|wave| spawn.wave == wave))
        .collect::<Vec<_>>();
    let last_index = spawns.len().saturating_sub(1).max(1) as f32;
    for (index, spawn) in spawns.into_iter().enumerate() {
        spawn_rolled_enemy(
            commands,
            spawn,
            chapter,
            (data, sheets),
            entrances::Arrival {
                arriving,
                delay_s: index as f32 / last_index * appear_spread_s,
                style: chapter.enemy_entrance,
            },
            rolls.as_deref_mut(),
        );
    }
}

/// Spawns the enemy of one room spawn played in `chapter`, rolling, with
/// `rolls` and unless it is a boss, for its slot's stronger type and for
/// armor (`room_flow.enemy_rolls`), the two rolls apart. A type that runs
/// with a herd comes in as its whole herd, side by side, each rolling apart.
pub(super) fn spawn_rolled_enemy(
    commands: &mut Commands,
    spawn: &EnemySpawnConfig,
    chapter: &ChapterConfig,
    (data, sheets): (&GameData, &SpriteSheets),
    arrival: entrances::Arrival,
    mut rolls: Option<&mut RandomState>,
) {
    let odds = &data.gameplay.room_flow.enemy_rolls;
    let type_id = spawn.enemy.type_in(chapter);
    let profile = data.enemies.types.get(type_id);
    let herd = profile.and_then(|enemy| enemy.herd);
    let boss = spawn.enemy == SpawnedEnemy::Slot(EnemySlot::Boss)
        || profile.is_some_and(|enemy| enemy.category() == "boss");
    // The first where the room puts it, the others to one side and the
    // other of it in turn.
    for place in 0..herd.map_or(1, |herd| herd.comes_in) {
        let side = if place % 2 == 1 { 1.0 } else { -1.0 };
        let apart_h = side * f32::from(place.div_ceil(2)) * herd.map_or(0.0, |herd| herd.spacing_h);
        let mut rolled = Rolled {
            type_id,
            // One placed by name is stronger if a chapter names it so.
            stronger: matches!(&spawn.enemy, SpawnedEnemy::TypeId(type_id) if data
                .chapters
                .values()
                .flat_map(|chapter| &chapter.enemy_slots)
                .any(|slot| slot.stronger == *type_id)),
            chapter_id: chapter.chapter_id,
            armor: 0,
            dark: chapter.blackout.as_ref(),
        };
        if let Some(random) = rolls.as_deref_mut()
            && !boss
        {
            let (stronger, armor) = (random.roll(), random.roll());
            if let SpawnedEnemy::Slot(slot) = spawn.enemy
                && stronger < odds.stronger
                && let Some(type_id) = chapter.stronger_on(slot)
            {
                rolled.type_id = type_id;
                rolled.stronger = true;
            }
            rolled.armor = odds.armor_for(armor);
        }
        let mut placed = spawn.clone();
        placed.position_h.x_h += apart_h;
        spawn_enemy(commands, &placed, rolled, data, sheets, arrival, None);
    }
}

/// Who walks in on an enemy spawn: the type its chapter stands there, whether
/// that is a stronger one, the chapter its health is measured for, and the
/// layers of armor it comes with.
pub(super) struct Rolled<'a> {
    pub(super) type_id: &'a EnemyTypeId,
    pub(super) stronger: bool,
    pub(super) chapter_id: u8,
    pub(super) armor: u8,
    /// The blackout it burns in, if its chapter is one.
    pub(super) dark: Option<&'a crate::data::Blackout>,
}

/// One enemy of a room, with its health bar and its armor's icons. An
/// arriving one comes in (`entrances.rs`) as a later wave does; one
/// `born_of_the_fallen`, a piece of another that fell or one redrawn, has
/// that share of its type's health and goes on with the fight. Nothing is spawned for a type with no entry or no idle sheet.
pub(super) fn spawn_enemy(
    commands: &mut Commands,
    spawn: &EnemySpawnConfig,
    rolled: Rolled,
    data: &GameData,
    sheets: &SpriteSheets,
    arrival: entrances::Arrival,
    born_of_the_fallen: Option<f32>,
) -> Option<Entity> {
    let Rolled {
        type_id,
        stronger,
        chapter_id,
        armor,
        dark,
    } = rolled;
    let flow = &data.gameplay.room_flow;
    let (stronger_health, stronger_damage) = if stronger {
        (flow.stronger_enemies.health, flow.stronger_enemies.damage)
    } else {
        (1.0, 1.0)
    };
    let profile = data.enemies.types.get(type_id)?;
    let key = type_id.idle_sheet();
    let sheet = sheets.0.get(key)?;
    let scale = profile
        .sprite
        .as_ref()
        .map_or(ENEMY_SPRITE_SCALE, |sprite| sprite.scale);
    // Source pixels: empty rows above and below the figure, and the height
    // of the entity origin above the feet. Combat and AI measure from that
    // origin, so it sits mid-body rather than mid-frame for padded sheets.
    let (frame_top_padding_px, frame_bottom_padding_px, origin_above_feet_px) = profile
        .sprite
        .as_ref()
        .map_or((0.0, 0.0, sheet.frame_size.y / 2.0), |sprite| {
            (
                sprite.top_padding_px,
                sprite.bottom_padding_px,
                sprite.origin_above_feet_px,
            )
        });
    let written = if profile.attacks.is_empty() {
        profile.attack.iter().collect::<Vec<_>>()
    } else {
        profile.attacks.iter().collect::<Vec<_>>()
    };
    let attacks = written
        .iter()
        .map(|config| EnemyAttack::from(*config).scaled(stronger_damage))
        .collect::<Vec<_>>();
    // One born of another's fall has its share of the health, and does not
    // come apart again.
    let health = profile.health
        * flow.enemy_health.multiplier(chapter_id)
        * stronger_health
        * born_of_the_fallen.unwrap_or(1.0);
    let phases = profile
        .phases
        .iter()
        .map(|phase| (phase.health_fraction_at_or_below, phase.cooldown_multiplier))
        .collect::<Vec<_>>();
    // The order it throws its attacks in, one line per phase: the line its
    // type wrote for that phase, or else every attack the phase allows, in
    // the order they are written.
    let cycles = (0..=phases.len())
        .map(|index| {
            let phase = BossPhase::at(index);
            profile.sequences.get(&phase).map_or_else(
                || {
                    written
                        .iter()
                        .enumerate()
                        .filter(|(_, attack)| attack.phase.is_none_or(|only| only == phase))
                        .map(|(place, _)| place)
                        .collect()
                },
                |order| {
                    order
                        .iter()
                        .filter_map(|id| {
                            written
                                .iter()
                                .position(|attack| attack.id.as_deref() == Some(id.as_str()))
                        })
                        .collect()
                },
            )
        })
        .collect::<Vec<Vec<usize>>>();
    let feet_offset = origin_above_feet_px * scale;
    let visible_top_offset = (sheet.frame_size.y
        - frame_top_padding_px
        - frame_bottom_padding_px
        - origin_above_feet_px)
        * scale;
    let hover = profile.hover_h * H_WORLD_UNITS;
    let home_y = spawn.position_h.y_h * H_WORLD_UNITS + feet_offset + hover;
    let facing = f32::from(spawn.facing);
    let enemy = commands
        .spawn((
            Sprite {
                // An idle enemy watches the way the room points it.
                flip_x: facing < 0.0,
                ..Sprite::from_atlas_image(
                    sheet.image.clone(),
                    TextureAtlas {
                        layout: sheet.layout.clone(),
                        index: 0,
                    },
                )
            },
            Anchor(Vec2::new(
                0.0,
                (frame_bottom_padding_px + origin_above_feet_px) / sheet.frame_size.y - 0.5,
            )),
            Transform::from_xyz(spawn.position_h.x_h * H_WORLD_UNITS, home_y, 3.0)
                .with_scale(Vec3::splat(scale)),
            AnimatedSprite {
                sheet: key.to_string(),
                frame: 0,
                frames: sheet.frames,
                timer: Timer::from_seconds(1.0 / sheet.fps, TimerMode::Repeating),
                looping: true,
            },
            EnemyBody {
                type_id: type_id.clone(),
                stronger,
                material: profile.material,
                armor,
                health,
                max_health: health,
                movement_speed_h_s: profile.movement_speed_h_s,
                home_y,
                feet_offset,
                hover,
                visible_top_offset,
                hurtbox_size: Vec2::new(profile.hurtbox_h.width, profile.hurtbox_h.height)
                    * H_WORLD_UNITS,
                vertical_velocity: 0.0,
                grounded: true,
                jump_height_h: profile
                    .jump_height_h
                    .unwrap_or(data.enemies.jumping.jump_height_h),
                jump_cooldown: 0.0,
                jump: None,
                movement: profile.movement,
                up: Vec2::Y,
                clinging: false,
                climb: None,
                ambush: profile.ambush,
                hang: None,
                intangible: profile.intangible,
                lurk: profile.lurk,
                lurking: profile.lurk.is_some(),
                veiled: None,
                hearing: profile.hearing,
                shell: profile.shell,
                front_guard: profile.front_guard,
                burrow: profile.burrow,
                burrowed: combat::Burrowed::Up,
                fold: profile.fold,
                lull_s: None,
                behavior: profile.behavior.clone(),
                procedural_movement: profile.procedural_movement.as_ref().map(|movement| {
                    ProceduralMovementState {
                        phase_radians: 0.0,
                        bob_height_h: movement.bob_height_h,
                        cycles_per_h: movement.cycles_per_h,
                        lean_radians: movement.lean_degrees.to_radians(),
                    }
                }),
                preferred_distance_h: profile.preferred_distance_h,
                attacks,
                facing,
                engaged: born_of_the_fallen.is_some(),
                attack_cooldown: 0.0,
                windup_remaining: 0.0,
                attack_target: None,
                combo_hit_pending: None,
                active_attack: 0,
                next_attack: 0,
                hurt_timer: 0.0,
                flash_s: 0.0,
                knockback_velocity: 0.0,
                phases,
                phases_announced: 0,
                cycles,
                phase_shift_s: None,
                statuses: combat::Statuses::default(),
                hauled: None,
                movement_sound_timer: 0.0,
                stance: arrival
                    .arriving
                    .then_some((combat::Stance::Clip, data.gameplay.room_flow.waves.arrive_s)),
                countering: false,
                wounds: 0,
                splits: born_of_the_fallen.is_none(),
                last_blow: None,
            },
            combat::EnemyMind::new(spawn.position_h.x_h * H_WORLD_UNITS, facing),
            entrances::EnemyEntrance::new(
                Vec3::splat(scale),
                spawn.position_h.x_h * H_WORLD_UNITS,
                arrival,
                if arrival.arriving {
                    data.gameplay.room_flow.waves.arrive_s
                } else {
                    data.gameplay.room_flow.room_intro.enemy_appear_s
                },
                (
                    sheet.frame_size,
                    (frame_bottom_padding_px + origin_above_feet_px) / sheet.frame_size.y - 0.5,
                ),
            ),
            RoomEntity,
        ))
        .id();
    if let Some(dark) = dark {
        let (fill, rim) = dark.body(stronger);
        commands.entity(enemy).insert((
            shaders::FlatSilhouette {
                fill: Color::from(fill),
                rim: rim.map(Color::from),
            },
            blackout::Heat(0.0),
        ));
    }
    if arrival.arriving {
        commands
            .entity(enemy)
            .insert(combat::Arriving(Timer::from_seconds(
                data.gameplay.room_flow.waves.arrive_s,
                TimerMode::Once,
            )));
    }
    let bar_position = Vec3::new(
        spawn.position_h.x_h * H_WORLD_UNITS,
        home_y + visible_top_offset + 6.0,
        5.0,
    );
    // A boss's health is written across the top of the screen instead
    // (`boss_bar.rs`).
    // A training target keeps no tally of its health at all.
    if !matches!(profile.behavior.as_str(), "boss" | "training") {
        // A dark rim, inset track, and pale upper bevel keep the tiny bars
        // readable against both the skyline and the enemy's silhouette.
        for (size, offset, depth, color) in [
            (
                Vec2::new(52.0 * 0.7, 6.0 * 0.8),
                Vec2::ZERO,
                -0.3,
                Color::srgb(0.07, 0.075, 0.09),
            ),
            (
                Vec2::new(50.0 * 0.7, 5.0 * 0.8),
                Vec2::ZERO,
                -0.2,
                Color::srgb(0.32, 0.30, 0.29),
            ),
            (
                combat::ENEMY_BAR_SIZE,
                Vec2::ZERO,
                -0.1,
                Color::srgb(0.10, 0.035, 0.045),
            ),
            (
                Vec2::new(48.0 * 0.7, 0.4),
                Vec2::new(0.0, 1.8),
                -0.1,
                Color::srgb(0.57, 0.51, 0.43),
            ),
        ] {
            commands.spawn((
                Sprite::from_color(color, size),
                Transform::from_translation(bar_position + offset.extend(depth)),
                EnemyHealthBarBackground { enemy, offset },
                Unlit,
                RoomEntity,
            ));
        }
        commands.spawn((
            Sprite::from_color(
                if armor > 0 {
                    combat::SHIELDED_HEALTH_BAR
                } else {
                    combat::HEALTH_BAR
                },
                combat::ENEMY_BAR_SIZE,
            ),
            Transform::from_translation(bar_position),
            EnemyHealthBar {
                enemy,
                max_health: health,
            },
            Unlit,
            RoomEntity,
        ));
    }
    let own_shield = format!("{type_id}_shield");
    let shield_key = if sheets.0.contains_key(&own_shield) {
        own_shield.as_str()
    } else {
        combat::SHIELD_SHEET
    };
    let Some(shield) = sheets.0.get(shield_key) else {
        return Some(enemy);
    };
    for layer in 0..armor {
        let icon = EnemyShieldIcon::of_layer(enemy, layer, armor, shield_key);
        commands.spawn((
            Sprite {
                custom_size: Some(shield.frame_size * combat::SHIELD_HEIGHT / shield.frame_size.y),
                ..Sprite::from_atlas_image(
                    shield.image.clone(),
                    TextureAtlas {
                        layout: shield.layout.clone(),
                        index: 0,
                    },
                )
            },
            Transform::from_translation(
                bar_position + Vec3::new(icon.offset_x, combat::SHIELD_OFFSET_Y, 0.0),
            ),
            icon,
            Unlit,
            RoomEntity,
        ));
    }
    Some(enemy)
}

pub(super) fn cleanup_room(
    mut commands: Commands,
    entities: Query<Entity, With<RoomEntity>>,
    mut session: ResMut<RunSession>,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
    session.world_loaded = false;
}

#[derive(Component)]
pub(crate) struct RoomEntity;
