use super::*;
use crate::{data::GameplayConfig, game::bonus_pickup::BonusPickup};

mod blackout_sheets;
mod bloom_sheets;
mod boss_sheets;
mod dunes_sheets;
mod effect_sheets;
mod enemy_sheets;
mod marsh_sheets;
mod mirror_sheets;
mod monster_sheets;
mod paper_sheets;
mod player_sheets;
mod quarry_sheets;

pub(super) fn load_sprites(
    mut commands: Commands,
    data: Res<GameData>,
    asset_server: Res<AssetServer>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let mut sheets = BTreeMap::new();
    for spec in sheet_specs(&data) {
        let layout = atlas_layouts.add(atlas_layout(&spec));
        // Sheets under `ui/`, `pickups/`, `effects/` and `props/`
        // are pixel art drawn near 1:1, and every enemy is pixel art drawn
        // larger than its sheets, so they keep their hard pixel edges.
        let image = if spec.path.starts_with("ui/")
            || spec.path.starts_with("pickups/")
            || spec.path.starts_with("effects/")
            || spec.path.starts_with("props/")
            || spec.path.starts_with("enemies/")
        {
            crate::game::ui_style::load_pixel_art(&asset_server, spec.path)
        } else {
            asset_server.load(spec.path)
        };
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

fn atlas_layout(spec: &SpriteSheetSpec) -> TextureAtlasLayout {
    // Exporters use the same cap to wrap long clips without dropping frames.
    let columns = (16_384 / spec.frame_width).max(1).min(spec.frames as u32);
    TextureAtlasLayout::from_grid(
        UVec2::new(spec.frame_width, spec.frame_height),
        columns,
        (spec.frames as u32).div_ceil(columns),
        None,
        Some(spec.first_cell * UVec2::new(spec.frame_width, spec.frame_height)),
    )
}

/// Every sprite sheet the game loads: what `load_sprites` lays out.
fn sheet_specs(data: &GameData) -> Vec<SpriteSheetSpec> {
    player_sheets::sprites(&data.player_animations)
        .into_iter()
        .chain(enemy_sheets::sprites())
        .chain(boss_sheets::sprites())
        .chain(monster_sheets::sprites())
        .chain(marsh_sheets::sprites())
        .chain(quarry_sheets::sprites())
        .chain(dunes_sheets::sprites())
        .chain(paper_sheets::sprites())
        .chain(blackout_sheets::sprites())
        .chain(bloom_sheets::sprites())
        .chain(mirror_sheets::sprites())
        .chain(effect_sheets::sprites())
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

/// The smoke bloom a cleared room's bonus is taken from, the same every time: its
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
    // A fighter held after a blow stands on the frame it was struck on.
    mut query: Query<(&mut Sprite, &mut AnimatedSprite), Without<impact::Held>>,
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
            .chain(marsh_sheets::sprites())
            .chain(quarry_sheets::sprites())
            .chain(dunes_sheets::sprites())
            .chain(paper_sheets::sprites())
            .chain(blackout_sheets::sprites())
            .chain(bloom_sheets::sprites())
            .chain(mirror_sheets::sprites())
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
        let demos = data
            .bonuses
            .glossary
            .iter()
            .map(|term| (&term.term, &term.demo))
            .chain(
                data.bonuses
                    .bonuses
                    .iter()
                    .map(|bonus| (&bonus.name, &bonus.demo)),
            );
        for (name, demo) in demos {
            for layer in demo.iter().flat_map(|demo| &demo.layers) {
                let length = frames.get(&layer.sheet).copied();
                assert!(
                    length.is_some_and(|length| layer.frame.unwrap_or(0) < length),
                    "the demo of {name} plays `{}`, which is not a sheet with a frame {:?}",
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
        let idle = &data.enemies.idle_life;
        let mut named = vec![
            idle.alert_effect.sheet.clone(),
            idle.lost_effect.sheet.clone(),
            idle.heard_effect.sheet.clone(),
        ];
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
                    .footsteps
                    .iter()
                    .map(|steps| steps.effect.sheet.clone()),
            );
            for turn in enemy
                .phases
                .iter()
                .filter_map(|phase| phase.transition.as_ref())
            {
                named.extend(
                    [&turn.gather]
                        .into_iter()
                        .chain(&turn.burst)
                        .chain(turn.arcs.as_ref().map(|arcs| &arcs.effect))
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
                named.extend(attack.flare.iter().map(|flare| flare.burst.sheet.clone()));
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
            .chain(marsh_sheets::sprites())
            .chain(quarry_sheets::sprites())
            .chain(dunes_sheets::sprites())
            .chain(paper_sheets::sprites())
            .chain(blackout_sheets::sprites())
            .chain(bloom_sheets::sprites())
            .chain(mirror_sheets::sprites())
            .chain(effect_sheets::sprites())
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
                image_width % spec.frame_width == 0 && image_width >= atlas_layout(&spec).size.x,
                "{} atlas width does not fit its configured frames",
                path.display()
            );
            assert!(
                image_height % spec.frame_height == 0 && image_height >= atlas_layout(&spec).size.y,
                "{} atlas height does not fit its configured frame rows",
                path.display()
            );
        }
    }
}
