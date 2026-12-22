mod data;
mod game;

use std::{error::Error, path::Path, time::Duration};

use bevy::{
    app::ScheduleRunnerPlugin,
    audio::{AudioLoader, AudioPlugin, AudioSource},
    prelude::*,
    render::RenderPlugin,
    window::{ExitCondition, MonitorSelection, WindowMode},
    winit::WinitPlugin,
};
use data::{GameData, WindowStartMode};

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let arguments = std::env::args().collect::<Vec<_>>();
    let visual_walkthrough = arguments
        .iter()
        .position(|argument| argument == "--visual-walkthrough")
        .map(|index| {
            arguments
                .get(index + 1)
                .ok_or(
                    "--visual-walkthrough expects what to look at: `menus`, `dust`, `begin`, \
                     a room ID such as 3, or a span of rooms such as 3-5",
                )?
                .parse::<game::WalkthroughScope>()
        })
        .transpose()?;
    let room_shot = arguments.iter().any(|argument| argument == "--shot");
    let moments = arguments
        .iter()
        .position(|argument| argument == "--moments")
        .map(|index| {
            arguments
                .get(index + 1)
                .ok_or("--moments expects how many pictures to take")?
                .parse::<game::Moments>()
        })
        .transpose()?;
    let hero = arguments
        .iter()
        .position(|argument| argument == "--hero")
        .map(|index| {
            arguments
                .get(index + 1)
                .ok_or("--hero expects where the feet stand, in H")?
                .parse::<game::HeroSpot>()
        })
        .transpose()?;
    let bloom = arguments
        .iter()
        .position(|argument| argument == "--bloom")
        .map(|index| {
            arguments
                .get(index + 1)
                .ok_or("--bloom expects how much of the clear to have spread, 0 to 1")?
                .parse::<f32>()
                .ok()
                .filter(|share| (0.0..=1.0).contains(share))
                .ok_or("--bloom expects how much of the clear to have spread, 0 to 1")
        })
        .transpose()?;
    let start_room = arguments
        .iter()
        .position(|argument| argument == "--room")
        .map(|index| {
            arguments
                .get(index + 1)
                .ok_or("--room expects a room ID")?
                .parse::<game::StartRoom>()
        })
        .transpose()?
        .unwrap_or_default();
    let start_chapter = arguments
        .iter()
        .position(|argument| argument == "--chapter")
        .map(|index| {
            arguments
                .get(index + 1)
                .ok_or("--chapter expects a chapter number")?
                .parse::<u8>()
                .map_err(|error| format!("--chapter expects a chapter number such as 2: {error}"))
        })
        .transpose()?;
    let starting_bonuses = arguments
        .iter()
        .position(|argument| argument == "--bonuses")
        .map(|index| {
            arguments
                .get(index + 1)
                .ok_or("--bonuses expects a number or `all`")?
                .parse::<game::StartingBonuses>()
        })
        .transpose()?
        .unwrap_or_default();
    let start_weapon = arguments
        .iter()
        .position(|argument| argument == "--weapon")
        .map(|index| {
            arguments
                .get(index + 1)
                .ok_or("--weapon expects a weapon such as hands")?
                .parse::<data::WeaponId>()
        })
        .transpose()?;
    // `--gallery` shows one enemy or boss at a time, what it is given opening
    // on it; `--shot` beside it takes pictures instead.
    #[cfg(debug_assertions)]
    let gallery = arguments
        .iter()
        .position(|argument| argument == "--gallery")
        .map(|index| {
            arguments
                .get(index + 1)
                .filter(|address| !address.starts_with("--"))
                .map_or(Ok(game::Address::default()), |address| address.parse())
        })
        .transpose()?;
    #[cfg(not(debug_assertions))]
    let gallery: Option<()> = None;
    // A walkthrough of rooms opens on the first of them.
    let start_room = match visual_walkthrough {
        Some(game::WalkthroughScope::Rooms { first, .. }) => game::StartRoom::new(first),
        Some(game::WalkthroughScope::Dust | game::WalkthroughScope::Death) => {
            game::StartRoom::new(1)
        }
        Some(game::WalkthroughScope::Begin) => game::StartRoom::new(0),
        _ => start_room,
    };
    let start_room = game::StartRoom {
        chapter_id: start_chapter.unwrap_or(start_room.chapter_id),
        ..start_room
    };
    // A release archive ships `assets/` beside the executable; a build run
    // from the checkout reads the sources in place.
    let asset_root = std::env::current_exe()?
        .parent()
        .map(|dir| dir.join("assets"))
        .filter(|dir| dir.is_dir())
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets"));
    let game_data = GameData::load(&asset_root)?;
    let last_room = match visual_walkthrough {
        Some(game::WalkthroughScope::Rooms { last, .. }) => last,
        _ => start_room.room_id,
    };
    if !game_data.chapters.contains_key(&start_room.chapter_id) {
        return Err(format!(
            "chapter {} is not made; available chapters: {:?}",
            start_room.chapter_id,
            game_data.chapters.keys().collect::<Vec<_>>()
        )
        .into());
    }
    for room in [start_room.room_id, last_room] {
        if !game_data.rooms.contains_key(&room) {
            return Err(format!(
                "room {room} does not exist; available rooms: {:?}",
                game_data.rooms.keys().collect::<Vec<_>>()
            )
            .into());
        }
    }
    if let Some(weapon) = &start_weapon
        && !game_data.weapons.weapons.contains_key(weapon)
    {
        return Err(format!(
            "weapon {weapon} is not made; available weapons: {:?}",
            game_data
                .weapons
                .weapons
                .keys()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        )
        .into());
    }
    #[cfg(debug_assertions)]
    if let Some(address) = &gallery {
        game::GalleryPlugin::check(address, &game_data)?;
    }
    let asset_plugin = AssetPlugin {
        file_path: asset_root.to_string_lossy().into_owned(),
        ..default()
    };

    let mut app = App::new();
    app.insert_resource(start_room)
        .insert_resource(starting_bonuses)
        .insert_resource(game::StartWeapon(start_weapon));

    if room_shot {
        // A picture of the room and nothing else: no window to open, no sound
        // to play, and every shader compiled before the frame that needs it.
        app.insert_resource(game_data)
            .add_plugins(
                DefaultPlugins
                    .set(asset_plugin)
                    .set(WindowPlugin {
                        primary_window: None,
                        exit_condition: ExitCondition::DontExit,
                        ..default()
                    })
                    .set(RenderPlugin {
                        synchronous_pipeline_compilation: true,
                        ..default()
                    })
                    .disable::<WinitPlugin>()
                    .disable::<AudioPlugin>(),
            )
            .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(
                1.0 / 60.0,
            )))
            // The sounds still load, so nothing complains; nothing plays them.
            .init_asset::<AudioSource>()
            .init_asset_loader::<AudioLoader>()
            .add_plugins(game::GamePlugin);
        #[cfg(debug_assertions)]
        if let Some(address) = gallery.clone() {
            app.add_plugins(game::GalleryPlugin {
                address,
                shots: true,
                panels: arguments.iter().any(|argument| argument == "--panels"),
                hitboxes: arguments.iter().any(|argument| argument == "--hitboxes"),
            });
        }
        if gallery.is_none() {
            app.add_plugins(game::RoomShotPlugin {
                grid: arguments.iter().any(|argument| argument == "--grid"),
                moments,
                hero,
                bloom,
            });
        }
        return match app.run() {
            AppExit::Success => Ok(()),
            AppExit::Error(_) => Err("no picture could be taken".into()),
        };
    }

    let start_mode = game_data.gameplay.window.start_mode;
    let mut window = Window {
        title: "Afterward".to_string(),
        mode: if start_mode == WindowStartMode::BorderlessFullscreen {
            WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
        } else {
            WindowMode::Windowed
        },
        resizable: game_data.gameplay.window.resizable_windowed,
        ..default()
    };
    window.set_maximized(start_mode == WindowStartMode::Maximized);

    let plugins = DefaultPlugins.set(asset_plugin).set(WindowPlugin {
        primary_window: Some(window),
        ..default()
    });
    app.insert_resource(game_data);
    if visual_walkthrough.is_some() {
        // A walkthrough is watched, not heard: the sounds load, nothing plays them.
        app.add_plugins(plugins.disable::<AudioPlugin>())
            .init_asset::<AudioSource>()
            .init_asset_loader::<AudioLoader>();
    } else {
        app.add_plugins(plugins);
    }
    app.add_plugins(game::GamePlugin);

    // A walkthrough opens its own window size.
    if start_mode == WindowStartMode::Fitted && visual_walkthrough.is_none() {
        app.add_plugins(game::FitWindowPlugin);
    }
    if let Some(scope) = visual_walkthrough {
        app.add_plugins(game::VisualWalkthroughPlugin { scope });
    }

    #[cfg(debug_assertions)]
    if let Some(address) = gallery {
        app.add_plugins(game::GalleryPlugin {
            address,
            shots: false,
            panels: true,
            hitboxes: arguments.iter().any(|argument| argument == "--hitboxes"),
        });
    }

    app.run();

    Ok(())
}
