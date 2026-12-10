//! The Cobalt Quarry's golems (`assets/quarry_sheets.rs`): each finds a
//! standing player and wounds them with the attacks its type is given.
//!
//! Written like the monsters' own scenario, on an inline hall rather than an
//! authored room, so a layout edit never breaks it. The hall is wide enough
//! for the Geode to hold its preferred distance and still have a shot.

use super::super::*;
use std::{path::Path, time::Duration};

use bevy::{prelude::MinimalPlugins, state::app::StatesPlugin, time::TimeUpdateStrategy};

#[test]
fn every_quarry_golem_reaches_a_standing_player() {
    for golem in ["knapper", "anvil", "geode", "splinter"] {
        let asset_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets");
        let mut data = GameData::load(&asset_root).expect("the game data should load");
        *data.rooms.get_mut(&1).expect("room 1 should exist") = yaml_serde::from_str(&format!(
            "
room_id: 1
size: {{ width_h: 48, height_h: 13.5 }}
player_spawn: {{ x_h: 10, y_h: 1 }}
platforms:
  - {{ material: city_pavement, rect_h: {{ x: 0, y: 0, width: 48, height: 1 }} }}
enemy_spawns:
  - {{ type_id: {golem}, position_h: {{ x: 17, y: 1 }} }}
bonus: {{ x_h: 43, y_h: 1 }}
"
        ))
        .expect("the test layout should parse");
        let sheet = |frames| SpriteSheet {
            image: Handle::default(),
            layout: Handle::default(),
            frame_size: Vec2::new(64.0, 64.0),
            frames,
            fps: 24.0,
        };
        // Every clip its attacks play, long enough for any strike frame.
        let type_config = data
            .enemies
            .types
            .get(golem)
            .expect("the type is in the data");
        let clips = type_config
            .attack
            .iter()
            .chain(&type_config.attacks)
            .filter_map(|attack| attack.clip.clone())
            .map(|clip| (format!("{golem}_{clip}"), sheet(40)))
            .collect::<Vec<_>>();
        let sheets = BTreeMap::from_iter(
            [
                (String::from("player_idle"), sheet(1)),
                (format!("{golem}_idle"), sheet(4)),
                (format!("{golem}_walk"), sheet(4)),
            ]
            .into_iter()
            .chain(clips),
        );

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_state(GameScreen::Playing)
            .insert_resource(data)
            .insert_resource(SpriteSheets(sheets))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                20,
            )))
            .insert_resource(RunSession {
                room_id: 1,
                health: 100.0,
                max_health: 100.0,
                ..default()
            })
            .insert_resource(RandomState(0x716d_7561_7272_7921))
            .init_resource::<SoundQueue>()
            .add_message::<BonusTell>()
            .add_message::<Tally>()
            .add_message::<combat::SmokeMoment>()
            .add_systems(
                Startup,
                |mut commands: Commands, data: Res<GameData>, sheets: Res<SpriteSheets>| {
                    let room = data.rooms.get(&1).expect("the room is in the data");
                    world::spawn_room_platforms(&mut commands, room, &data);
                    world::spawn_player(&mut commands, room, &data, &sheets);
                    world::spawn_enemies(
                        &mut commands,
                        room,
                        data.chapter(4),
                        &data,
                        &sheets,
                        None,
                        None,
                    );
                },
            )
            .add_systems(
                Update,
                (
                    combat::update_enemy_ai,
                    combat::update_enemy_platform_physics,
                    combat::update_projectiles,
                    combat::update_hazards,
                )
                    .chain(),
            );

        for _ in 0..900 {
            app.update();
            if app.world().resource::<RunSession>().health < 100.0 {
                break;
            }
        }
        assert!(
            app.world().resource::<RunSession>().health < 100.0,
            "the {golem} should have wounded the player"
        );
    }
}
