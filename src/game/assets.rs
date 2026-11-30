use super::*;
use crate::{
    data::{GameplayConfig, HealthPickupConfig},
    game::{bonus_pickup::BonusPickup, combat::HealthPickup},
};

mod boss_sheets;
mod effect_sheets;
mod enemy_sheets;
mod monster_sheets;
mod player_sheets;

pub(super) fn load_sprites(
    mut commands: Commands,
    data: Res<GameData>,
    asset_server: Res<AssetServer>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let mut sheets = BTreeMap::new();
    for spec in sheet_specs(&data) {
        // Sheets under `ui/`, `pickups/`, `effects/`, `props/` and `doors/`
        // are pixel art drawn near 1:1, and every enemy but the robots of
        // `enemies/type1*/` is pixel art drawn larger than its sheets, so they
        // keep their hard pixel edges; the robots' sheets are scaled down and
        // look better with the default filtering.
        let image = if spec.path.starts_with("ui/")
            || spec.path.starts_with("pickups/")
            || spec.path.starts_with("effects/")
            || spec.path.starts_with("props/")
            || spec.path.starts_with("doors/")
            || (spec.path.starts_with("enemies/") && !spec.path.starts_with("enemies/type1"))
        {
            crate::game::ui_style::load_pixel_art(&asset_server, spec.path)
        } else {
            asset_server.load(spec.path)
        };
        let layout = atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(spec.frame_width, spec.frame_height),
            spec.frames as u32,
            1,
            None,
            Some(spec.first_cell * UVec2::new(spec.frame_width, spec.frame_height)),
        ));
        sheets.insert(
            spec.key,
            SpriteSheet {
                image,
                layout,
                frame_size: Vec2::new(spec.frame_width as f32, spec.frame_height as f32),
                frames: spec.frames,
                fps: spec.fps,
            },
        );
    }
    commands.insert_resource(SpriteSheets(sheets));
}

/// Every sprite sheet the game loads: what `load_sprites` lays out, and what
/// `scripts/asset_browser.py` animates on the asset browser.
fn sheet_specs(data: &GameData) -> Vec<SpriteSheetSpec> {
    player_sheets::sprites(&data.player_animations)
        .into_iter()
        .chain(enemy_sheets::sprites())
        .chain(boss_sheets::sprites())
        .chain(monster_sheets::sprites())
        .chain(effect_sheets::sprites())
        .chain([
            exit_door_sheet(&data.gameplay.room_flow.exit_door),
            health_pickup_sheet(&data.gameplay.health_pickup),
        ])
        .chain(bonus_pickup_sheets(&data.gameplay))
        // Every prop, still or animated, so a room draws them all one way.
        .chain(data.props.props.iter().map(|(id, prop)| {
            let animation = prop.animation;
            SpriteSheetSpec {
                key: id.sheet(),
                path: prop.sprite.clone(),
                frame_width: prop.size_px[0],
                frame_height: prop.size_px[1],
                frames: animation.map_or(1, |animation| animation.frames),
                fps: animation.map_or(1.0, |animation| animation.fps),
                first_cell: UVec2::ZERO,
            }
        }))
        .collect()
}

/// The exit door's frames, shown by state (locked, unlocked, opening) rather
/// than played at a frame rate.
fn exit_door_sheet(door: &crate::data::ExitDoorConfig) -> SpriteSheetSpec {
    SpriteSheetSpec {
        key: ExitDoor::SHEET.into(),
        path: door.sheet.clone(),
        frame_width: door.frame_size_px.width,
        frame_height: door.frame_size_px.height,
        frames: door.frames,
        fps: 1.0,
        first_cell: UVec2::ZERO,
    }
}

/// The health drop an enemy may leave behind: one still frame, loaded with
/// every other sprite so laying one down never waits on the asset server.
fn health_pickup_sheet(pickup: &HealthPickupConfig) -> SpriteSheetSpec {
    SpriteSheetSpec {
        key: HealthPickup::SHEET.into(),
        path: pickup.sprite.clone(),
        frame_width: pickup.sprite_size_px.width,
        frame_height: pickup.sprite_size_px.height,
        frames: 1,
        fps: 1.0,
        first_cell: UVec2::ZERO,
    }
}

/// The capsule a cleared room's bonus is taken from, the same every time: its
/// idle loop, and its taking, whose `fps` is only its average pace (the
/// opening sets its frames itself).
fn bonus_pickup_sheets(gameplay: &GameplayConfig) -> [SpriteSheetSpec; 2] {
    let pickup = &gameplay.room_flow.bonus_pickup;
    let opening = &gameplay.moments.bonus_opening;
    let spec = |key: &str, path: &str, frames, fps| SpriteSheetSpec {
        key: key.into(),
        path: path.to_owned(),
        frame_width: pickup.frame_size_px.width,
        frame_height: pickup.frame_size_px.height,
        frames,
        fps,
        first_cell: UVec2::ZERO,
    };
    [
        spec(BonusPickup::SHEET, &pickup.sheet, pickup.frames, pickup.fps),
        spec(
            BonusPickup::OPEN_SHEET,
            &pickup.open_sheet,
            pickup.open_frames,
            pickup.open_frames as f32 / (opening.duration_s + opening.settle_s),
        ),
    ]
}

pub(super) fn animate_sprites(
    time: Res<Time>,
    mut query: Query<(&mut Sprite, &mut AnimatedSprite)>,
) {
    for (mut sprite, mut animation) in &mut query {
        animation.timer.tick(time.delta());
        if !animation.timer.just_finished() {
            continue;
        }
        let Some(atlas) = sprite.texture_atlas.as_mut() else {
            continue;
        };
        // A clip paced faster than the screen is drawn skips frames rather
        // than running late.
        for _ in 0..animation.timer.times_finished_this_tick() {
            if animation.frame + 1 == animation.frames {
                if animation.looping {
                    animation.frame = 0;
                }
            } else {
                animation.frame += 1;
            }
        }
        atlas.index = animation.frame;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    #[test]
    fn every_clip_an_enemy_attack_names_is_a_sheet_long_enough_for_its_strike() {
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let data = GameData::load(&asset_root).expect("game data should load");
        let frames = boss_sheets::sprites()
            .into_iter()
            .chain(enemy_sheets::sprites())
            .chain(monster_sheets::sprites())
            .map(|sheet| (sheet.key, sheet.frames))
            .collect::<BTreeMap<_, _>>();
        for (type_id, enemy) in &data.enemies.types {
            for attack in enemy.attack.iter().chain(&enemy.attacks) {
                let strikes = [
                    attack.clip.as_ref().map(|clip| (clip, attack.strike_frame)),
                    attack
                        .clip
                        .as_ref()
                        .zip(attack.second_strike_frame)
                        .map(|(clip, frame)| (clip, Some(frame))),
                    attack
                        .guard
                        .as_ref()
                        .map(|guard| (&guard.counter_clip, Some(guard.counter_strike_frame))),
                ];
                for (clip, strike_frame) in strikes.into_iter().flatten() {
                    let length = frames.get(&format!("{type_id}_{clip}")).copied();
                    assert!(
                        length.is_some_and(|length| strike_frame.unwrap_or(0) < length),
                        "{type_id} attack {} plays `{clip}`, which is not a sheet \
                         with a frame {strike_frame:?}",
                        attack.kind
                    );
                }
            }
        }
    }

    #[test]
    fn every_sheet_a_glossary_demo_plays_is_loaded_with_the_frame_it_holds() {
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let data = GameData::load(&asset_root).expect("game data should load");
        let frames = sheet_specs(&data)
            .into_iter()
            .map(|sheet| (sheet.key, sheet.frames))
            .collect::<BTreeMap<_, _>>();
        for term in &data.bonuses.glossary {
            for layer in term.demo.iter().flat_map(|demo| &demo.layers) {
                let length = frames.get(&layer.sheet).copied();
                assert!(
                    length.is_some_and(|length| layer.frame.unwrap_or(0) < length),
                    "the demo of {} plays `{}`, which is not a sheet with a frame {:?}",
                    term.term,
                    layer.sheet,
                    layer.frame
                );
            }
        }
    }

    #[test]
    fn every_effect_sheet_an_enemy_names_is_loaded() {
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let data = GameData::load(&asset_root).expect("game data should load");
        let keys = sheet_specs(&data)
            .into_iter()
            .map(|sheet| sheet.key)
            .collect::<BTreeSet<_>>();
        let mut named = vec![data.enemies.idle_life.alert_effect.sheet.clone()];
        for enemy in data.enemies.types.values() {
            named.extend(enemy.death_effect.iter().map(|effect| effect.sheet.clone()));
            named.extend(
                enemy
                    .berserk
                    .iter()
                    .map(|berserk| berserk.effect.sheet.clone()),
            );
            named.extend(
                enemy
                    .death_blast
                    .iter()
                    .filter_map(|blast| blast.art.as_ref())
                    .map(|art| art.sheet.clone()),
            );
            named.extend(
                enemy
                    .footsteps
                    .iter()
                    .map(|steps| steps.effect.sheet.clone()),
            );
            if let Some(turn) = enemy
                .phase_two
                .as_ref()
                .and_then(|phase| phase.transition.as_ref())
            {
                named.extend(
                    [&turn.gather, &turn.aura]
                        .into_iter()
                        .chain(&turn.burst)
                        .map(|effect| effect.sheet.clone()),
                );
            }
            for attack in enemy.attack.iter().chain(&enemy.attacks) {
                for effect in [
                    &attack.impact_effect,
                    &attack.strike_effect,
                    &attack.trail_effect,
                ]
                .into_iter()
                .flatten()
                {
                    named.push(effect.sheet.clone());
                }
                named.extend(
                    attack
                        .hazard
                        .iter()
                        .filter_map(|hazard| hazard.art.as_ref())
                        .map(|art| art.sheet.clone()),
                );
                named.extend(
                    attack
                        .shockwave
                        .iter()
                        .filter_map(|wave| wave.art.as_ref())
                        .map(|art| art.sheet.clone()),
                );
                if let Some(shot) = &attack.shot {
                    named.push(shot.sheet.clone());
                    named.extend(shot.start.iter().chain(&shot.burst).cloned());
                }
            }
        }
        for sheet in named {
            assert!(keys.contains(&sheet), "no sheet `{sheet}` is loaded");
        }
    }

    #[test]
    fn sprite_sheet_layouts_match_their_png_dimensions() {
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let data = GameData::load(&asset_root).expect("game data should load");
        let specs = player_sheets::sprites(&data.player_animations)
            .into_iter()
            .chain(enemy_sheets::sprites())
            .chain(boss_sheets::sprites())
            .chain(monster_sheets::sprites())
            .chain(effect_sheets::sprites())
            .chain([
                exit_door_sheet(&data.gameplay.room_flow.exit_door),
                health_pickup_sheet(&data.gameplay.health_pickup),
            ])
            .chain(bonus_pickup_sheets(&data.gameplay));

        for spec in specs {
            let path = asset_root.join(&spec.path);
            let bytes = fs::read(&path)
                .map_err(|error| format!("failed to read {}: {error}", path.display()))
                .expect("every sheet a spec names can be read");
            assert!(
                bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
                "{} is not a PNG",
                path.display()
            );
            let header: [u8; 12] = bytes
                .get(12..24)
                .and_then(|header| header.try_into().ok())
                .ok_or_else(|| format!("{} has a truncated PNG header", path.display()))
                .expect("every sheet has a whole PNG header");
            let [c0, c1, c2, c3, w0, w1, w2, w3, h0, h1, h2, h3] = header;
            assert_eq!(
                &[c0, c1, c2, c3],
                b"IHDR",
                "{} has no IHDR chunk",
                path.display()
            );

            let image_width = u32::from_be_bytes([w0, w1, w2, w3]);
            let image_height = u32::from_be_bytes([h0, h1, h2, h3]);
            // Sheets are grids of whole frames, and a clip (which may read a
            // slice of one) must fit inside its grid.
            assert!(
                image_width % spec.frame_width == 0
                    && image_width >= spec.frame_width * (spec.first_cell.x + spec.frames as u32),
                "{} atlas width does not fit its configured frames",
                path.display()
            );
            assert!(
                image_height % spec.frame_height == 0
                    && image_height >= spec.frame_height * (spec.first_cell.y + 1),
                "{} atlas height does not fit its configured frame rows",
                path.display()
            );
        }
    }

    /// Not a check: writes every sheet the game loads, one per line, to the
    /// file `ASSET_BROWSER_SHEETS` names, for `scripts/asset_browser.py`. A
    /// clip the game paces itself rather than at its sheet's pace ends its
    /// line with how long it shows each of its frames, so the browser plays
    /// it as the game does.
    #[test]
    #[ignore]
    fn write_sheet_specs_for_the_asset_browser() {
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let data = GameData::load(&asset_root).expect("game data should load");
        let specs = sheet_specs(&data);
        let sheets = specs
            .iter()
            .map(|sheet| (sheet.key.as_str(), (sheet.frames, sheet.fps)))
            .collect::<BTreeMap<_, _>>();
        // The frames before `split` (all of them when it is `None`) shown
        // over `before_s`, the rest over `after_s` or at the sheet's pace.
        let mut paced = BTreeMap::<String, Vec<f32>>::new();
        let mut spread =
            |key: String, split: Option<usize>, before_s: f32, after_s: Option<f32>| {
                let Some(&(frames, fps)) = sheets.get(key.as_str()) else {
                    return;
                };
                let split = split.unwrap_or(frames).min(frames);
                let before = (0..split).map(|_| before_s / split as f32);
                let after = (split..frames).map(|_| {
                    after_s.map_or(1.0 / fps, |after_s| after_s / (frames - split) as f32)
                });
                paced
                    .entry(key)
                    .or_insert_with(|| before.chain(after).collect());
            };
        // Fitted to a length: the dash and the ledge climb (`player::animation`),
        // the hero formed out of the portal (`room_intro`).
        let player = &data.gameplay.player;
        spread("player_dash".into(), None, player.dash.duration_s, None);
        spread(
            "player_ledge_climb".into(),
            None,
            player.ledge.climb_s,
            None,
        );
        let intro = &data.gameplay.room_flow.room_intro;
        spread(
            "player_materialize".into(),
            None,
            intro.player_fade_in_s,
            None,
        );
        // The capsule charging up to its shatter, then its pieces flying
        // (`bonus_pickup`).
        let opening = &data.gameplay.moments.bonus_opening;
        spread(
            BonusPickup::OPEN_SHEET.into(),
            Some(data.gameplay.room_flow.bonus_pickup.shatter_frame),
            opening.duration_s,
            Some(opening.settle_s),
        );
        // A strike's wind-up spread up to the frame it lands on, a roll over
        // its length (`combat::enemy_ai`), a hazard's rise over its warning
        // and the rest over its burn (`combat::hazards`).
        for (type_id, enemy) in &data.enemies.types {
            for attack in enemy.attack.iter().chain(&enemy.attacks) {
                if let (Some(clip), Some(strike)) = (&attack.clip, attack.strike_frame) {
                    spread(
                        format!("{type_id}_{clip}"),
                        Some(strike),
                        attack.windup_s,
                        None,
                    );
                }
                if let Some(guard) = &attack.guard {
                    let clip = format!("{type_id}_{}", guard.counter_clip);
                    spread(
                        clip,
                        Some(guard.counter_strike_frame),
                        guard.counter_windup_s,
                        None,
                    );
                }
                if let Some(hazard) = &attack.hazard
                    && let Some(art) = &hazard.art
                {
                    let (arm_s, burn_s) = (hazard.arm_s, hazard.burn_s);
                    spread(art.sheet.clone(), Some(art.rise_frame), arm_s, Some(burn_s));
                }
            }
            if let Some(roll) = &enemy.roll {
                spread(format!("{type_id}_roll"), None, roll.duration_s, None);
            }
            if let Some(blast) = &enemy.death_blast
                && let Some(art) = &blast.art
            {
                let (fuse_s, burn_s) = (blast.fuse_s, blast.burn_s);
                spread(
                    art.sheet.clone(),
                    Some(art.rise_frame),
                    fuse_s,
                    Some(burn_s),
                );
            }
        }
        let lines = specs
            .iter()
            .map(|sheet| {
                let durations = paced.get(&sheet.key).map_or(String::new(), |durations| {
                    durations
                        .iter()
                        .map(|seconds| format!("{seconds:.4}"))
                        .collect::<Vec<_>>()
                        .join(",")
                });
                format!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{durations}\n",
                    sheet.key,
                    sheet.path,
                    sheet.frame_width,
                    sheet.frame_height,
                    sheet.frames,
                    sheet.fps,
                    sheet.first_cell.x,
                    sheet.first_cell.y,
                )
            })
            .collect::<String>();
        let out =
            std::env::var("ASSET_BROWSER_SHEETS").expect("ASSET_BROWSER_SHEETS should be set");
        fs::write(out, lines).expect("the sheet list should be written");
    }
}
