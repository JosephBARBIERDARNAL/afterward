use super::*;
use crate::data::{Backdrop, EnemySpawnConfig, EnemySplitConfig, ProfileLayer, RoomConfig};
use bevy::{image::ImageLoaderSettings, sprite::Anchor};

const ENEMY_SPRITE_SCALE: f32 = 0.62;

/// What building a room reads and writes: the rooms themselves, the run it is
/// built for, and the slide that may have brought the player to its door.
#[derive(SystemParam)]
pub(super) struct RoomBuild<'w> {
    data: Res<'w, GameData>,
    pan: ResMut<'w, RoomPan>,
    session: ResMut<'w, RunSession>,
}

/// What a room's scenery is drawn with: its images and sprite sheets, its
/// art in every colorway, and the shaders of its backdrop.
#[derive(SystemParam)]
pub(super) struct RoomArt<'w> {
    asset_server: Res<'w, AssetServer>,
    pub(super) sheets: Res<'w, SpriteSheets>,
    colorways: Res<'w, ColorwayImages>,
    shaders: ShaderAssets<'w>,
}

pub(super) fn spawn_room(
    mut commands: Commands,
    build: RoomBuild,
    mut camera: Query<(&mut Transform, &mut RoomCamera), With<RoomCamera>>,
    mut art: RoomArt,
) {
    let RoomBuild {
        data,
        mut pan,
        mut session,
    } = build;
    if session.world_loaded {
        return;
    }
    // Until the slide says otherwise, this room is walked into from nowhere:
    // its entrance starts over rather than carrying on from a crossing.
    pan.came_through_a_door = false;
    let Some(room) = data.rooms.get(&session.room_id) else {
        return;
    };
    draw_room(&mut commands, room, &data, &mut art);
    let sheets = &*art.sheets;
    spawn_player(&mut commands, room, &data, sheets);
    session.wave = 0;
    session.untouched = true;
    session.flawless = false;
    session.wave_wait_s = 0.0;
    if session.has_enemies(&data) {
        spawn_enemies(&mut commands, room, &data, sheets, Some(0));
    }
    spawn_exit_door(&mut commands, room, &data, sheets);
    spawn_entry_door(&mut commands, room, &data, sheets);

    if let Ok((mut transform, mut rig)) = camera.single_mut() {
        rig.size_h = Vec2::new(room.size.width_h, room.size.height_h);
        let center_h = rig.clamp_center_h(
            Vec2::new(room.player_spawn.x_h, room.player_spawn.y_h + 0.5),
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
    data: &GameData,
    art: &mut RoomArt,
) {
    let (asset_server, sheets, colorways) = (&*art.asset_server, &*art.sheets, &*art.colorways);
    let shaders = &mut art.shaders;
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
    for (index, backdrop) in room.background_profiles.iter().enumerate() {
        match backdrop {
            Backdrop::Profile(name) => {
                let Some(profile) = data.backgrounds.profiles.get(name) else {
                    continue;
                };
                profiles.push((name.as_str(), profile));
                if room.shows_layer(name, ProfileLayer::Sky) {
                    drawn_skies += 1;
                    let alpha = room.layer_opacity(name, ProfileLayer::Sky) / drawn_skies as f32;
                    let drift = room.layer_drift(name, ProfileLayer::Sky);
                    skies.push((index, profile, profile.backdrop.as_str(), 0.0, alpha, drift));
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
                    },
                    RoomEntity,
                ));
            }
        }
    }
    let first_layer = room.background_profiles.len();
    let mut scenery = profiles
        .iter()
        .flat_map(|(name, profile)| {
            profile
                .layers
                .iter()
                .enumerate()
                .filter(|(index, _)| room.shows_layer(name, ProfileLayer::Scenery(*index)))
                .map(|(index, layer)| {
                    let layer_ref = ProfileLayer::Scenery(index);
                    let opacity = room.layer_opacity(name, layer_ref);
                    let drift = room.layer_drift(name, layer_ref);
                    (
                        *profile,
                        layer.asset.as_str(),
                        layer.parallax,
                        opacity,
                        drift,
                    )
                })
        })
        .collect::<Vec<_>>();
    scenery.sort_by(|first, second| first.2.total_cmp(&second.2));
    // The haze of the room's mood thickens over the layers furthest off: the
    // skies, standing still, take it all, the nearest layer the least.
    let mood = data.gameplay.lighting.mood(room.chapter_id);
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
        |(index, (profile, asset, parallax, alpha, drift))| {
            (first_layer + index, profile, asset, parallax, alpha, drift)
        },
    ));
    for (depth, profile, asset, parallax, alpha, drift) in layers {
        let tile = Vec2::new(profile.tile_width_h(), profile.tile_h) * H_WORLD_UNITS;
        let (first_tile, last_tile) = if profile.repeat_horizontal {
            (
                -2,
                (room.size.width_h * H_WORLD_UNITS / tile.x).ceil() as i32 + 2,
            )
        } else {
            (0, 0)
        };
        let filtering = profile.filtering;
        let image = asset_server
            .load_builder()
            .with_settings(move |settings: &mut ImageLoaderSettings| {
                settings.sampler = filtering.into();
            })
            .load(asset.to_string());
        // One material per layer, so its tiles batch together: it draws the
        // layer as a sprite would, with its lit windows and stars breathing.
        let material = shaders.city_lights.add(CityLightsMaterial::new(
            image,
            Color::WHITE.with_alpha(alpha),
            depth,
            &data.gameplay.effects.city_lights,
            haze_at(parallax),
        ));
        for tile_index in first_tile..=last_tile {
            let base_x = (tile_index as f32 + 0.5) * tile.x;
            commands.spawn((
                Mesh2d(shaders.quad.0.clone()),
                MeshMaterial2d(material.clone()),
                // `update_background_parallax` keeps it centered on the
                // camera vertically.
                Transform::from_xyz(base_x, 0.0, -80.0 + depth as f32).with_scale(tile.extend(1.0)),
                BackgroundParallax {
                    base_x,
                    factor: parallax,
                    tile,
                    drift: drift * H_WORLD_UNITS,
                },
                RoomEntity,
            ));
        }
    }

    spawn_room_platforms(commands, room, data);
    room_art::draw(commands, room, data, asset_server, sheets, colorways);
    devices::spawn_devices(commands, room, data, asset_server, colorways);
}

/// Spawns the colliders of the room's platforms and solid props;
/// `room_art::draw` draws them.
pub(super) fn spawn_room_platforms(commands: &mut Commands, room: &RoomConfig, data: &GameData) {
    for surface in PlatformSurface::of_room(room, data) {
        commands.spawn((surface, RoomEntity));
    }
}

/// The exit door, standing on the room's `exit`. It is locked until the room's
/// bonus item has been picked up and a bonus chosen.
pub(super) fn spawn_exit_door(
    commands: &mut Commands,
    room: &RoomConfig,
    data: &GameData,
    sheets: &SpriteSheets,
) {
    let interact = &data.gameplay.room_flow.interact;
    spawn_door(
        commands,
        Vec2::new(room.exit.x_h, room.exit.y_h),
        data,
        sheets,
        (
            ExitDoor,
            Interactable {
                reach_h: Vec2::new(interact.door_reach_x_h, interact.door_reach_y_h),
                verb: "enter",
            },
        ),
    );
}

/// The door the player came in through, standing where their walk into the
/// room begins: `room_intro` opens it, walks them out of it, and sends it
/// away once they are in.
pub(super) fn spawn_entry_door(
    commands: &mut Commands,
    room: &RoomConfig,
    data: &GameData,
    sheets: &SpriteSheets,
) {
    let intro = &data.gameplay.room_flow.room_intro;
    spawn_door(
        commands,
        Vec2::new(
            room.player_spawn.x_h - intro.player_walk_in_s * intro.player_walk_in_speed_h_s,
            room.player_spawn.y_h,
        ),
        data,
        sheets,
        EntryDoor,
    );
}

/// A closed door from the exit-door sheet, standing with its foot on `at_h`.
fn spawn_door(
    commands: &mut Commands,
    at_h: Vec2,
    data: &GameData,
    sheets: &SpriteSheets,
    door: impl Bundle,
) {
    let Some(sheet) = sheets.0.get(ExitDoor::SHEET) else {
        return;
    };
    let height = sheet.frame_size.y / data.gameplay.room_flow.exit_door.px_per_h * H_WORLD_UNITS;
    let mut sprite = Sprite::from_atlas_image(
        sheet.image.clone(),
        TextureAtlas {
            layout: sheet.layout.clone(),
            index: 0,
        },
    );
    sprite.custom_size = Some(Vec2::new(
        height * sheet.frame_size.x / sheet.frame_size.y,
        height,
    ));
    commands.spawn((
        sprite,
        Transform::from_xyz(
            at_h.x * H_WORLD_UNITS,
            at_h.y * H_WORLD_UNITS + height / 2.0,
            2.0,
        ),
        door,
        RoomEntity,
    ));
}

pub(super) fn spawn_player(
    commands: &mut Commands,
    room: &RoomConfig,
    data: &GameData,
    sheets: &SpriteSheets,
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
    commands.spawn((
        sprite,
        Anchor(Vec2::new(
            0.0,
            body_center_from_bottom_px / sheet.frame_size.y - 0.5,
        )),
        Transform::from_xyz(
            room.player_spawn.x_h * H_WORLD_UNITS,
            (room.player_spawn.y_h + 0.5) * H_WORLD_UNITS,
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
    ));
}

pub(super) fn spawn_enemies(
    commands: &mut Commands,
    room: &RoomConfig,
    data: &GameData,
    sheets: &SpriteSheets,
    wave: Option<u8>,
) {
    // Only the enemies of `wave`, or all of them without one (the editor
    // shows every wave at once). Those of the wave a room opens with appear
    // one after another, evenly spread over the intro window; a later wave
    // rises all at once, held for as long as that takes. Neither knows where
    // the player is until it sees them.
    let appear_spread_s = data.gameplay.room_flow.room_intro.enemy_appear_spread_s;
    let arriving = wave.is_some_and(|wave| wave > 0);
    let style = data
        .gameplay
        .moments
        .enemy_entrance
        .style_of(room.chapter_id);
    let spawns = room
        .enemy_spawns
        .iter()
        .filter(|spawn| wave.is_none_or(|wave| spawn.wave == wave))
        .collect::<Vec<_>>();
    let last_index = spawns.len().saturating_sub(1).max(1) as f32;
    for (index, spawn) in spawns.into_iter().enumerate() {
        spawn_enemy(
            commands,
            spawn,
            data,
            sheets,
            entrances::Arrival {
                arriving,
                delay_s: index as f32 / last_index * appear_spread_s,
                style,
            },
            None,
        );
    }
}

/// One enemy of a room, with its health bar and its armor's icons. An
/// arriving one comes in (`entrances.rs`) as a later wave does; one
/// `born_of_a_split` is a piece of another that fell, and goes on with its
/// fight. Nothing is spawned for a type with no entry or no idle sheet.
pub(super) fn spawn_enemy(
    commands: &mut Commands,
    spawn: &EnemySpawnConfig,
    data: &GameData,
    sheets: &SpriteSheets,
    arrival: entrances::Arrival,
    born_of_a_split: Option<&EnemySplitConfig>,
) -> Option<Entity> {
    let profile = data.enemies.types.get(&spawn.type_id)?;
    let key = spawn.type_id.idle_sheet();
    let sheet = sheets.0.get(key)?;
    let scale = match (&profile.sprite, &*spawn.type_id) {
        (Some(sprite), _) => sprite.scale,
        (None, _) => ENEMY_SPRITE_SCALE,
    };
    // Source pixels: empty rows above and below the figure, and the height
    // of the entity origin above the feet. Combat and AI measure from that
    // origin, so it sits mid-body rather than mid-frame for padded sheets.
    let (frame_top_padding_px, frame_bottom_padding_px, origin_above_feet_px) =
        match (&profile.sprite, &*spawn.type_id) {
            (Some(sprite), _) => (
                sprite.top_padding_px,
                sprite.bottom_padding_px,
                sprite.origin_above_feet_px,
            ),
            (None, "blade_unit" | "dark_blade_unit") => (61.0, 0.0, sheet.frame_size.y / 2.0),
            (None, "rifle_unit" | "dark_rifle_unit") => (56.0, 0.0, sheet.frame_size.y / 2.0),
            (None, "heavy_unit" | "dark_heavy_unit") => (51.0, 0.0, sheet.frame_size.y / 2.0),
            (None, _) => (0.0, 0.0, sheet.frame_size.y / 2.0),
        };
    let attacks = if profile.attacks.is_empty() {
        profile
            .attack
            .iter()
            .map(EnemyAttack::from)
            .collect::<Vec<_>>()
    } else {
        profile
            .attacks
            .iter()
            .map(EnemyAttack::from)
            .collect::<Vec<_>>()
    };
    // One born of another's fall has its share of the health, and does not
    // come apart again.
    let health = profile.health * born_of_a_split.map_or(1.0, |split| split.health_fraction);
    let armor = spawn.armor_layers + profile.armor_layers;
    let phase_two = profile
        .phase_two
        .as_ref()
        .map(|phase| (phase.health_fraction_at_or_below, phase.cooldown_multiplier));
    let feet_offset = origin_above_feet_px * scale;
    let visible_top_offset = (sheet.frame_size.y
        - frame_top_padding_px
        - frame_bottom_padding_px
        - origin_above_feet_px)
        * scale;
    let home_y = spawn.position_h.y_h * H_WORLD_UNITS + feet_offset;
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
                type_id: spawn.type_id.clone(),
                material: profile.material,
                armor,
                health,
                max_health: health,
                movement_speed_h_s: profile.movement_speed_h_s,
                home_y,
                feet_offset,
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
                behavior: profile.behavior.clone(),
                flight: profile.flight,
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
                engaged: born_of_a_split.is_some(),
                attack_cooldown: 0.0,
                windup_remaining: 0.0,
                combo_hit_pending: None,
                active_attack: 0,
                next_attack: 0,
                hurt_timer: 0.0,
                flash_s: 0.0,
                knockback_velocity: 0.0,
                phase_two,
                phase_two_announced: false,
                phase_shift_s: None,
                statuses: combat::Statuses::default(),
                hauled: None,
                movement_sound_timer: 0.0,
                stance: arrival
                    .arriving
                    .then_some((combat::Stance::Clip, data.gameplay.room_flow.waves.arrive_s)),
                countering: false,
                wounds: 0,
                splits: born_of_a_split.is_none(),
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
            ),
            RoomEntity,
        ))
        .id();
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
    if profile.behavior != "boss" {
        commands.spawn((
            Sprite::from_color(Color::BLACK, Vec2::new(52.0, 6.0)),
            Transform::from_translation(bar_position - Vec3::Z * 0.1),
            EnemyHealthBarBackground { enemy },
            Unlit,
            RoomEntity,
        ));
        commands.spawn((
            Sprite::from_color(
                if armor > 0 {
                    combat::SHIELDED_HEALTH_BAR
                } else {
                    combat::HEALTH_BAR
                },
                Vec2::new(48.0, 4.0),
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
    let own_shield = format!("{}_shield", spawn.type_id);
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

/// The exit door; its sprite's atlas index shows its state.
#[derive(Component)]
pub(crate) struct ExitDoor;

impl ExitDoor {
    pub(crate) const SHEET: &str = "exit_door";
    pub(crate) const UNLOCKED_FRAME: usize = 1;
    pub(crate) const FIRST_OPENING_FRAME: usize = 2;
}

/// The door the player steps out of when a room opens, drawn from the same
/// sheet as the exit door and gone once they are standing in the room.
#[derive(Component)]
pub(crate) struct EntryDoor;
