//! The bonus item standing on a cleared room's `bonus` spot: the same
//! capsule every time. Interact pressed within reach of it opens the bonus
//! screen, which then offers three bonuses, each at the rarity it was drawn
//! at.

use super::*;

#[derive(Component)]
pub(super) struct BonusPickup;

impl BonusPickup {
    /// Its idle loop's key in `SpriteSheets`.
    pub(super) const SHEET: &'static str = "bonus_pickup";
    /// Its taking's key in `SpriteSheets`.
    pub(super) const OPEN_SHEET: &'static str = "bonus_pickup_open";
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
    commands.spawn((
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

/// The item opening once its bonus is chosen, and how far that has gone: how
/// long since it began, the motes it still owes the air, where it stood, and
/// whether its glass has burst yet.
#[derive(Component)]
pub(super) struct Opening {
    elapsed_s: f32,
    motes_owed: f32,
    spot: Vec3,
    shattered: bool,
}

impl Opening {
    /// How far the opening has gone, from 0 as it begins to 1 as it
    /// shatters.
    pub(super) fn progress(&self, data: &GameData) -> f32 {
        (self.elapsed_s / data.gameplay.moments.bonus_opening.duration_s).clamp(0.0, 1.0)
    }
}

/// Opens the bonus screen when Interact is pressed within reach of the item,
/// on the bonuses it holds. The item stands idle behind it, out of reach, and
/// opens once one is chosen (`start_the_opening`).
pub(super) fn update_bonus_pickup(
    resources: BonusPickupResources,
    mut commands: Commands,
    mut random: ResMut<RandomState>,
    mut next_screen: ResMut<NextState<GameScreen>>,
    pickups: Query<Entity, (With<BonusPickup>, With<Interactable>)>,
) {
    let BonusPickupResources {
        data,
        keys,
        controls,
        mut in_reach,
        mut session,
        ..
    } = resources;
    for entity in &pickups {
        if in_reach.0 != Some(entity) || !controls.just_pressed(GameAction::Interact, &keys) {
            continue;
        }
        in_reach.0 = None;
        commands.entity(entity).remove::<Interactable>();
        session.offered_bonuses =
            flow::draw_bonus_offers(&data, &session, &mut random, &BTreeSet::new());
        session.previous_offers = session
            .offered_bonuses
            .iter()
            .map(|offer| offer.id.clone())
            .collect();
        commands.write_message(Tally::Offered(
            session.previous_offers.iter().cloned().collect(),
        ));
        session.selected_choice = bonus_screen::BonusChoice::Offer(0);
        next_screen.set(GameScreen::Bonus);
        return;
    }
}

/// An item whose bonus screen has opened, not yet opening.
type ChosenItem = (With<BonusPickup>, Without<Interactable>, Without<Opening>);

/// Starts the item opening once its bonus is chosen and the room is played
/// again: it plays its taking instead of its idle loop, holding the player
/// still to watch it (`open_the_bonus`).
pub(super) fn start_the_opening(
    mut commands: Commands,
    session: Res<RunSession>,
    sheets: Res<SpriteSheets>,
    mut sounds: ResMut<SoundQueue>,
    mut pickups: Query<(Entity, &Transform, &mut Sprite), ChosenItem>,
    mut players: Query<&mut PlayerBody>,
) {
    if !session.door_open {
        return;
    }
    let Some(open) = sheets.0.get(BonusPickup::OPEN_SHEET) else {
        return;
    };
    for (entity, transform, mut sprite) in &mut pickups {
        commands
            .entity(entity)
            .remove::<AnimatedSprite>()
            .insert(Opening {
                elapsed_s: 0.0,
                motes_owed: 0.0,
                spot: transform.translation,
                shattered: false,
            });
        sprite.image = open.image.clone();
        sprite.texture_atlas = Some(TextureAtlas {
            layout: open.layout.clone(),
            index: 0,
        });
        for mut player in &mut players {
            player.held_still = true;
            player.velocity.x = 0.0;
        }
        sounds.push(SoundCue::BonusTaken);
    }
}

/// Plays the item opening: the camera closes on it while it charges up,
/// shuddering, burning brighter and drawing motes of air in; then its glass
/// shatters in a flare of light and a jolt, its glow dies while the pieces
/// fly, and the player takes in what it held (`PlayerAction::Empowered`)
/// before it lets them go. Its clip is set frame by frame
/// from the time: the frames before the shatter spread over `duration_s`,
/// the rest over `settle_s`.
pub(super) fn open_the_bonus(
    mut commands: Commands,
    time: Res<Time>,
    data: Res<GameData>,
    (mut random, sheets): (ResMut<RandomState>, Res<SpriteSheets>),
    (mut focus, mut sounds): (ResMut<CameraFocus>, ResMut<SoundQueue>),
    mut items: Query<
        (
            Entity,
            &mut Opening,
            &mut Transform,
            &mut Glowing,
            &mut Sprite,
        ),
        With<BonusPickup>,
    >,
    mut players: Query<(&mut PlayerBody, &Transform), Without<BonusPickup>>,
) {
    let config = &data.gameplay.moments.bonus_opening;
    let item = &data.gameplay.room_flow.bonus_pickup;
    for (entity, mut opening, mut transform, mut glowing, mut sprite) in &mut items {
        opening.elapsed_s += time.delta_secs();
        let spot = opening.spot;
        // It lasts until the pieces have flown and the player has taken in
        // what it held, whichever is the longer.
        let empowered_s = data.player_animations.clips.empowered.duration_s();
        let total_s = config.duration_s + config.settle_s.max(empowered_s);
        let t = (opening.elapsed_s / total_s).min(1.0);
        if t >= 1.0 {
            commands.entity(entity).despawn();
            for (mut player, _) in &mut players {
                player.held_still = false;
            }
            continue;
        }
        let eased = t * t * (3.0 - 2.0 * t);
        focus.hold(
            spot.truncate() / H_WORLD_UNITS,
            1.0 + (config.zoom - 1.0) * eased,
            config.pull * eased,
        );
        // How far it has charged (0 to 1 at the shatter), and how far the
        // pieces have flown since (0 to 1 as they are gone).
        let charge = (opening.elapsed_s / config.duration_s).min(1.0);
        let settle = ((opening.elapsed_s - config.duration_s) / config.settle_s).clamp(0.0, 1.0);
        let frame = if charge < 1.0 {
            (charge * item.shatter_frame as f32) as usize
        } else {
            item.shatter_frame + (settle * (item.open_frames - item.shatter_frame) as f32) as usize
        };
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = frame.min(item.open_frames - 1);
        }
        if charge >= 1.0 {
            if !opening.shattered {
                opening.shattered = true;
                transform.translation = spot;
                let color = Color::from(data.gameplay.effects.glow.bonus_color);
                let middle = spot.truncate() + Vec2::Y * item.height_h * 0.1 * H_WORLD_UNITS;
                lighting::flare(
                    &mut commands,
                    middle,
                    &data.gameplay.lighting.lights.kill,
                    Some(color),
                );
                commands.spawn(impact::Impact {
                    freeze_s: 0.0,
                    shake_h: config.shake_h,
                });
                // What it held goes into the player, lifting them off the
                // floor, chest to the sky, in a ring of gold light sweeping
                // them feet to crown.
                for (mut player, player_transform) in &mut players {
                    player.start_action(PlayerAction::Empowered, empowered_s);
                    let middle = player_transform.translation.truncate()
                        + Vec2::new(
                            config.level_up_offset_h * player.facing,
                            config.level_up_h / 2.0 - 0.5,
                        ) * H_WORLD_UNITS;
                    combat::play_effect(
                        &mut commands,
                        &sheets,
                        "vfx_level_up",
                        middle.extend(6.5),
                        config.level_up_h,
                        false,
                    );
                }
                sounds.push(SoundCue::BonusShatter);
                sounds.push(SoundCue::Empowered);
            }
            if settle >= 1.0 {
                sprite.color.set_alpha(0.0);
            }
            glowing.brightness = config.brightness * (1.0 - settle) * (1.0 - settle);
            continue;
        }
        let shudder = config.shudder_h * charge * charge * (opening.elapsed_s * 95.0).sin();
        transform.translation = spot + Vec3::X * shudder * H_WORLD_UNITS;
        glowing.brightness = 1.0 + (config.brightness - 1.0) * charge;
        // The air it draws in, faster as it goes, each mote arriving before
        // it shatters.
        let left_s = config.duration_s - opening.elapsed_s;
        opening.motes_owed += config.motes_per_s * time.delta_secs() * (0.4 + 1.2 * charge);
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
            motes::Mote::send(
                &mut commands,
                (from, spot.truncate()),
                swirl,
                true,
                (0.0, life_s),
                color,
            );
        }
    }
}
