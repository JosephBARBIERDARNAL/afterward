//! The bonus item hovering over a cleared room's `bonus` spot: the same
//! obelisk every time. Interact pressed within reach of it opens the bonus
//! screen, which then offers three bonuses, each at the rarity it was drawn
//! at.

use super::*;

#[derive(Component)]
pub(super) struct BonusPickup;

impl BonusPickup {
    /// Its sheet's key in `SpriteSheets`.
    pub(super) const SHEET: &'static str = "bonus_pickup";
}

/// Lays the item out once the room is cleared, as long as no bonus has been
/// picked there yet. A room without enemies is cleared the moment it opens, so
/// its item is simply there from the start. A run is longer than the bonuses
/// are many: once the pool cannot still offer a choice of two, the room lays
/// nothing and its door simply opens.
pub(super) fn spawn_bonus_pickup(
    mut commands: Commands,
    resources: BonusPickupResources,
    sheets: Res<SpriteSheets>,
    pickups: Query<Entity, With<BonusPickup>>,
    mut doors: Query<&mut Sprite, With<ExitDoor>>,
) {
    let BonusPickupResources {
        data,
        mut session,
        mut sounds,
        ..
    } = resources;
    if !session.room_cleared || session.door_open || !pickups.is_empty() {
        return;
    }
    if !session.has_offers(&data) {
        for mut sprite in &mut doors {
            if let Some(atlas) = sprite.texture_atlas.as_mut() {
                atlas.index = ExitDoor::UNLOCKED_FRAME;
            }
        }
        session.door_open = true;
        sounds.push(SoundCue::DoorAppear);
        return;
    }
    let color = Color::from(data.gameplay.effects.glow.bonus_color);
    let untouched = &data.gameplay.room_flow.untouched;
    let room = &data.rooms[&session.room_id];
    let item = &data.gameplay.room_flow.bonus_pickup;
    let Some(sheet) = sheets.0.get(BonusPickup::SHEET) else {
        return;
    };
    let height = item.height_h * H_WORLD_UNITS;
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
    let mut pickup = commands.spawn((
        sprite,
        AnimatedSprite {
            sheet: BonusPickup::SHEET.into(),
            frame: 0,
            frames: sheet.frames,
            timer: Timer::from_seconds(1.0 / sheet.fps, TimerMode::Repeating),
            looping: true,
        },
        Transform::from_xyz(
            room.bonus.x_h * H_WORLD_UNITS,
            (room.bonus.y_h + item.height_h / 2.0) * H_WORLD_UNITS,
            2.5,
        ),
        BonusPickup,
        Interactable {
            reach_h: Vec2::splat(item.reach_h),
            verb: "take",
        },
        Glowing {
            color,
            radius_h: data.gameplay.effects.glow.bonus_radius_h
                * if session.flawless {
                    untouched.glow_multiplier
                } else {
                    1.0
                },
            brightness: 1.0,
        },
        RoomEntity,
    ));
    // The item of a room cleared untouched says what that earned.
    if session.flawless {
        pickup.with_child((
            Text2d::new(untouched.label.clone()),
            TextFont {
                font_size: bevy::text::FontSize::Px(14.0),
                ..default()
            },
            TextColor(color),
            FontRole::Display,
            Transform::from_xyz(0.0, (item.height_h / 2.0 + 0.9) * H_WORLD_UNITS, 0.5),
        ));
    }
    sounds.push(SoundCue::BonusAppear);
}

#[derive(SystemParam)]
pub(super) struct BonusPickupResources<'w> {
    data: Res<'w, GameData>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    controls: Res<'w, ControlBindings>,
    in_reach: ResMut<'w, InReach>,
    session: ResMut<'w, RunSession>,
    sounds: ResMut<'w, SoundQueue>,
}

/// The item being taken, and how far that has gone: how long since Interact,
/// the motes it still owes the air, and where it hovered.
#[derive(Component)]
pub(super) struct Opening {
    elapsed_s: f32,
    motes_owed: f32,
    spot: Vec3,
}

/// An item lying there, not yet taken.
type WaitingItem = (With<BonusPickup>, Without<Opening>);

/// Starts taking the item when Interact is pressed within reach of it: it
/// draws the air in, and the bonus screen opens once it gives way
/// (`open_the_bonus`).
pub(super) fn update_bonus_pickup(
    resources: BonusPickupResources,
    mut commands: Commands,
    sheets: Res<SpriteSheets>,
    pickups: Query<(Entity, &Transform), WaitingItem>,
    mut players: Query<&mut PlayerBody>,
) {
    let BonusPickupResources {
        data,
        keys,
        controls,
        mut in_reach,
        mut sounds,
        ..
    } = resources;
    let opening = &data.gameplay.moments.bonus_opening;
    for (entity, transform) in &pickups {
        if in_reach.0 != Some(entity) || !controls.just_pressed(GameAction::Interact, &keys) {
            continue;
        }
        in_reach.0 = None;
        commands
            .entity(entity)
            .remove::<Interactable>()
            .insert(Opening {
                elapsed_s: 0.0,
                motes_owed: 0.0,
                spot: transform.translation,
            });
        for mut player in &mut players {
            player.held_still = true;
            player.velocity.x = 0.0;
        }
        // The gathering is spread over the opening rather than played at its
        // sheet's own pace, so it closes as the item gives way.
        let charge = "vfx_arcane_charge";
        if let (Some(effect), Some(sheet)) = (
            combat::play_effect(
                &mut commands,
                &sheets,
                charge,
                transform.translation + Vec3::Z,
                opening.charge_size_h,
                false,
            ),
            sheets.0.get(charge),
        ) {
            commands.entity(effect).insert(AnimatedSprite {
                sheet: charge.into(),
                frame: 0,
                frames: sheet.frames,
                timer: Timer::from_seconds(
                    opening.duration_s / sheet.frames as f32,
                    TimerMode::Repeating,
                ),
                looping: false,
            });
        }
        sounds.push(SoundCue::BonusTaken);
        return;
    }
}

/// What taking the item moves: the camera, the item and its aura, the player
/// it holds still, and the run the bonus screen then opens on.
#[derive(SystemParam)]
pub(super) struct OpeningResources<'w> {
    time: Res<'w, Time>,
    data: Res<'w, GameData>,
    sheets: Res<'w, SpriteSheets>,
    random: ResMut<'w, RandomState>,
    focus: ResMut<'w, CameraFocus>,
    session: ResMut<'w, RunSession>,
    next_screen: ResMut<'w, NextState<GameScreen>>,
}

/// Plays the item being taken: the camera closes on it while it lifts,
/// swells, shudders and burns brighter, drawing motes of air in; then it
/// gives way into itself in a flash and a burst, and the bonus screen opens
/// on the three bonuses it holds.
pub(super) fn open_the_bonus(
    mut commands: Commands,
    resources: OpeningResources,
    mut items: Query<(Entity, &mut Opening, &mut Transform, &mut Glowing), With<BonusPickup>>,
    mut players: Query<&mut PlayerBody>,
) {
    let OpeningResources {
        time,
        data,
        sheets,
        mut random,
        mut focus,
        mut session,
        mut next_screen,
    } = resources;
    let config = &data.gameplay.moments.bonus_opening;
    for (entity, mut opening, mut transform, mut glowing) in &mut items {
        opening.elapsed_s += time.delta_secs();
        let t = (opening.elapsed_s / config.duration_s).min(1.0);
        let spot = opening.spot;
        let eased = t * t * (3.0 - 2.0 * t);
        focus.hold(
            spot.truncate() / H_WORLD_UNITS,
            1.0 + (config.zoom - 1.0) * eased,
            config.pull * eased,
        );
        if t >= 1.0 {
            commands.entity(entity).despawn();
            for (key, size_h) in [
                ("vfx_charge_flare", config.burst_size_h),
                ("effect_kill_ring", config.burst_size_h * 0.8),
            ] {
                combat::play_effect(&mut commands, &sheets, key, spot + Vec3::Z, size_h, false);
            }
            commands.spawn(impact::Impact {
                freeze_s: 0.0,
                shake_h: config.shake_h,
            });
            wash::Wash::spawn(
                &mut commands,
                Color::WHITE,
                (config.flash_alpha, 0.0),
                config.flash_s,
            );
            for mut player in &mut players {
                player.held_still = false;
            }
            session.offered_bonuses =
                flow::draw_bonus_offers(&data, &session, &mut random, &BTreeSet::new());
            session.previous_offers = session
                .offered_bonuses
                .iter()
                .map(|offer| offer.id.clone())
                .collect();
            session.selected_choice = bonus_screen::BonusChoice::Offer(0);
            next_screen.set(GameScreen::Bonus);
            return;
        }
        // It gathers itself until its last stretch, then gives way into
        // itself.
        let collapse_from = 1.0 - config.collapse_s / config.duration_s;
        let (scale, lift, shudder, brightness) = if t < collapse_from {
            let k = t / collapse_from;
            (
                1.0 + (config.swell - 1.0) * k * k,
                config.rise_h * (1.0 - (1.0 - k) * (1.0 - k)),
                config.shudder_h * k * k * (opening.elapsed_s * 95.0).sin(),
                1.0 + (config.brightness - 1.0) * k,
            )
        } else {
            let c = (t - collapse_from) / (1.0 - collapse_from);
            (
                config.swell * (1.0 - c * c),
                config.rise_h,
                0.0,
                config.brightness,
            )
        };
        transform.translation = spot + Vec3::new(shudder, lift, 0.0) * H_WORLD_UNITS;
        transform.scale = Vec3::splat(scale.max(0.0));
        glowing.brightness = brightness;
        // The air it draws in, faster as it goes, each mote arriving before
        // it gives way.
        if t >= collapse_from {
            continue;
        }
        let left_s = config.duration_s * collapse_from - opening.elapsed_s;
        opening.motes_owed += config.motes_per_s * time.delta_secs() * (0.4 + 1.2 * t);
        let color = Color::from(config.mote_color);
        while opening.motes_owed >= 1.0 {
            opening.motes_owed -= 1.0;
            let life_s = (0.3 + 0.35 * random.roll()).min(left_s);
            if life_s < 0.08 {
                continue;
            }
            let reach = config.mote_reach_h * (0.55 + 0.45 * random.roll()) * H_WORLD_UNITS;
            let from =
                spot.truncate() + Vec2::from_angle(random.roll() * std::f32::consts::TAU) * reach;
            let swirl = (1.2 + 1.6 * random.roll()) * if random.roll() < 0.5 { -1.0 } else { 1.0 };
            let target = transform.translation.truncate();
            motes::Mote::send(&mut commands, (from, target), swirl, true, life_s, color);
        }
    }
}
