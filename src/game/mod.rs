use std::collections::{BTreeMap, BTreeSet};

use bevy::{
    audio::{AddAudioSource, AudioPlugin},
    ecs::system::SystemParam,
    prelude::*,
};

use crate::data::{
    BonusConfig, BonusFamily, BonusRarity, DustKind, EnemyAttackConfig, EnemyDetectionConfig,
    EnemyMaterial, EnemyTypeId, GameData, MoveSlot, PLAYER_COLLISION_WIDTH_H, RoomConfig,
};

mod assets;
mod audio;
mod blackout;
mod bloom;
mod bonus_pickup;
mod bonus_screen;
mod bonus_text;
mod boss_bar;
mod boss_drops;
mod build_window;
mod camera;
mod collision;
mod colorways;
mod combat;
mod controls;
mod crossing;
mod death;
mod devices;
mod dialogue;
mod drift;
#[cfg(debug_assertions)]
mod editor;
mod enemy_markers;
mod entrances;
mod flow;
mod fonts;
#[cfg(debug_assertions)]
mod gallery;
mod glossary;
mod glossary_demo;
#[cfg(debug_assertions)]
mod hitbox_overlay;
mod hub;
mod impact;
mod interact;
mod interface;
mod lighting;
mod marks;
mod menus;
mod mirror;
mod motes;
mod passage;
mod pause_blur;
mod player;
mod random;
mod room_art;
mod room_intro;
mod room_shot;
mod room_won;
mod run_end;
mod run_timer;
mod save;
mod screens;
mod session;
mod settings;
mod shaders;
mod shop;
mod skyline;
mod sprites;
mod stats;
mod tells;
mod title;
mod touch;
mod training;
mod ui_motion;
mod ui_style;
mod visual_walkthrough;
mod wash;
mod world;

#[cfg(debug_assertions)]
pub use gallery::{Address, GalleryPlugin};
pub use interface::FitWindowPlugin;
pub use room_shot::{HeroSpot, Moments, RoomShotPlugin};
pub use visual_walkthrough::{VisualWalkthroughPlugin, WalkthroughScope};

#[cfg(test)]
mod tests;

use audio::{DamageSound, SoundCue, SoundQueue};
use camera::{
    BackgroundParallax, CameraFocus, PictureShown, RoomCamera, RoomPicture, ScreenCamera,
};
use collision::{HALF_BODY_WIDTH, PlatformSurface, Platforms};
use colorways::ColorwayImages;
use combat::{EnemyAttack, EnemyBody, EnemyHealthBar, EnemyHealthBarBackground, EnemyShieldIcon};
use controls::{ControlBindings, GameAction};
use crossing::Crossing;
use flow::PhaseTimer;
use fonts::FontRole;
use interact::{InReach, Interactable};
use lighting::Unlit;
use menus::{MenuAction, MenuFocus, PendingLeave, SlotChoice, SlotPurpose, VolumeChannel};
use player::{PlayerAction, PlayerBody, Strike};
use random::RandomState;
use save::PlayerSave;
use session::{BonusPick, PlannedRoom, RunSession};
use settings::{PlayerSettings, PreferencesDir, SettingsReturn, Switch};
use shaders::{CityLightsMaterial, Flame, Glowing, LayerFrames, ShaderAssets};
use skyline::SkylineVeil;
use sprites::{AnimatedSprite, SpriteSheet, SpriteSheetSpec, SpriteSheets, set_animation};
use stats::{Cause, PlayerStats, Tally};
use tells::{BonusTell, TellAt, TellEffect};
use world::RoomEntity;

const H_WORLD_UNITS: f32 = 48.0;
/// Horizontal speed, in world units per second, above which a body counts as moving.
const MOVING_SPEED_THRESHOLD: f32 = 20.0;

pub struct GamePlugin;

/// Room a new run starts in, and the chapter it is played in. Defaults to
/// the Hub, room 0, in chapter 1; `--room <id>` and `--chapter <id>` override
/// them for debugging, and restarts from the pause menu return to the same
/// room.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct StartRoom {
    pub room_id: u16,
    pub chapter_id: u8,
}

impl StartRoom {
    /// Room `room_id`, played in chapter 1.
    pub fn new(room_id: u16) -> Self {
        Self {
            room_id,
            chapter_id: 1,
        }
    }
}

impl Default for StartRoom {
    fn default() -> Self {
        Self::new(RoomConfig::HUB_ID)
    }
}

impl std::str::FromStr for StartRoom {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value
            .parse()
            .map(Self::new)
            .map_err(|error| format!("--room expects a room ID such as 3, got {value:?}: {error}"))
    }
}

/// How many bonuses, drawn at random, every run opens with: `--bonuses 5`,
/// or `--bonuses all`, to try them without earning them. It is the
/// starting point of the debug editor's playtest setting of the same name.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StartingBonuses(pub usize);

impl std::str::FromStr for StartingBonuses {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value == "all" {
            return Ok(Self(usize::MAX));
        }
        value
            .parse()
            .map(Self)
            .map_err(|error| format!("--bonuses expects a number or `all`, got {value:?}: {error}"))
    }
}

/// The weapon every run holds: `--weapon axe`, to try one without choosing
/// it in the Hub: a pick made there takes over from it.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct StartWeapon(pub Option<crate::data::WeaponId>);

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        let starting_bonuses = app
            .world()
            .get_resource::<StartingBonuses>()
            .map_or(0, |bonuses| bonuses.0);
        let weapon = app
            .world()
            .get_resource::<StartWeapon>()
            .and_then(|weapon| weapon.0.clone());
        #[cfg(debug_assertions)]
        app.add_systems(OnEnter(GameScreen::Editor), stats::end_given_up);
        #[cfg(debug_assertions)]
        app.add_plugins(editor::EditorPlugin)
            .init_resource::<hitbox_overlay::HitboxOverlay>()
            .add_systems(
                Update,
                (
                    hitbox_overlay::toggle_hitbox_overlay,
                    hitbox_overlay::draw_hitbox_overlay,
                )
                    .chain(),
            );
        // The playback systems `add_audio_source` registers need the audio
        // output of `AudioPlugin`; headless tests run without it.
        if app.is_plugin_added::<AudioPlugin>() {
            app.add_audio_source::<audio::MusicStream>();
        } else {
            app.init_asset::<audio::MusicStream>();
        }
        app.add_plugins((
            pause_blur::PauseBlurPlugin,
            lighting::LightingPlugin,
            shaders::ShaderPlugin,
            bloom::BloomPlugin,
            mirror::MirrorPlugin,
            title::TitlePlugin,
            devices::DevicesPlugin,
            training::TrainingPlugin,
        ))
        .register_asset_loader(audio::MusicStreamLoader)
        .init_state::<GameScreen>()
        .insert_resource(RunSession {
            playtest: session::Playtest {
                starting_bonuses,
                ..default()
            },
            weapon: weapon.clone(),
            weapon_asked: weapon,
            ..default()
        })
        .init_resource::<Crossing>()
        .init_resource::<drift::Drift>()
        .init_resource::<passage::Passage>()
        .init_resource::<crossing::IrisHole>()
        .init_resource::<CameraFocus>()
        .init_resource::<run_end::RunEndTally>()
        .init_resource::<SkylineVeil>()
        .init_resource::<StartRoom>()
        .init_resource::<PlayerSettings>()
        .init_resource::<PreferencesDir>()
        .init_resource::<SettingsReturn>()
        .init_resource::<MenuFocus>()
        .init_resource::<PendingLeave>()
        .init_resource::<SlotChoice>()
        .init_resource::<InReach>()
        .init_resource::<build_window::BuildFocus>()
        .init_resource::<dialogue::Talk>()
        .init_resource::<shop::ShopFocus>()
        .init_resource::<shop::ShopPurchase>()
        .add_message::<shop::WareBought>()
        .add_message::<menus::MenuPressed>()
        .add_message::<Tally>()
        .init_resource::<PlayerStats>()
        .init_resource::<PlayerSave>()
        .add_message::<BonusTell>()
        .add_message::<combat::DustJump>()
        .add_message::<combat::DustMoment>()
        .add_message::<combat::Noise>()
        .add_message::<combat::HabitRead>()
        .init_resource::<combat::Shedding>()
        .init_resource::<ControlBindings>()
        .init_resource::<SoundQueue>()
        .init_resource::<audio::SoundBank>()
        .init_resource::<RandomState>()
        .insert_resource(PhaseTimer(Timer::from_seconds(0.5, TimerMode::Once)))
        .add_systems(
            PreStartup,
            (fonts::load_the_game_fonts, ui_style::load_panel_frames),
        )
        .add_systems(
            PreUpdate,
            (
                controls::read_gamepads.after(bevy::input::InputSystems),
                ui_motion::restore_faded_colors,
            ),
        )
        .add_systems(
            PostUpdate,
            ui_motion::apply_ui_opacity.before(bevy::ui::UiSystems::Prepare),
        )
        // Once the frame's body stands as it is drawn.
        .add_systems(
            PostUpdate,
            player::show_the_veins.before(TransformSystems::Propagate),
        )
        .add_systems(
            Startup,
            (
                camera::spawn_camera,
                interface::spawn_interface,
                interact::spawn_interact_prompt,
                tells::spawn_the_tray,
                boss_bar::spawn_boss_bars,
                bonus_screen::spawn_bonus_screen,
                glossary::spawn_glossary,
                (run_timer::spawn_run_timer, hub::spawn_the_weapon_hint),
                build_window::spawn_build_window,
                shop::spawn_the_shop,
                dialogue::spawn_the_chat_box,
                menus::spawn_menu,
                skyline::spawn_the_skyline
                    .after(shaders::initialize_shaded_quads)
                    .after(save::load_the_save),
                title::spawn_the_title,
                assets::load_sprites,
                colorways::paint_colorways,
                settings::initialize_settings,
                save::load_the_save,
                controls::initialize_control_bindings,
                (audio::initialize_sound_bank, audio::start_intro_music).chain(),
            ),
        )
        // The time played counts as it goes, and is kept as the game closes.
        .add_systems(Update, save::count_play_time)
        .add_systems(
            Last,
            save::keep_the_time_played.run_if(on_message::<bevy::app::AppExit>),
        )
        .add_systems(
            Update,
            (
                (
                    blackout::strike_an_arc,
                    blackout::run_the_arcs,
                    blackout::light_the_bonus,
                    blackout::pass_behind_the_room,
                )
                    .run_if(in_state(GameScreen::Playing)),
                blackout::keep_the_waiting_hero_dark,
                blackout::heat_the_bodies.after(lighting::light_the_world),
            ),
        )
        .add_systems(
            OnEnter(GameScreen::Playing),
            (
                world::spawn_room,
                audio::start_chapter_music,
                audio::start_run_ambience,
            ),
        )
        .add_systems(
            OnEnter(GameScreen::RoomIntro),
            (
                world::spawn_room,
                room_intro::start_room_intro,
                audio::start_chapter_music,
                audio::start_run_ambience,
            ),
        )
        .add_systems(
            OnEnter(GameScreen::RoomLoading),
            (
                crossing::leave_the_room,
                world::spawn_room,
                crossing::start_the_crossing,
                skyline::spawn_the_crossed_skyline,
            )
                .chain(),
        )
        .add_systems(OnExit(GameScreen::RoomIntro), room_intro::end_room_intro)
        .add_systems(
            OnEnter(GameScreen::Passage),
            (
                passage::carry_the_room_over,
                world::spawn_room,
                passage::lay_the_passage,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                (passage::raise_the_gangway, passage::walk_the_passage)
                    .chain()
                    .after(player::update_player)
                    .run_if(in_state(GameScreen::Passage)),
                passage::raise_the_gangway
                    .after(player::update_player)
                    .run_if(in_state(GameScreen::Playing)),
                passage::point_to_the_gate.after(camera::follow_camera),
                passage::work_the_gates
                    .before(player::update_player)
                    .run_if(
                        in_state(GameScreen::Playing)
                            .or_else(in_state(GameScreen::Passage))
                            .or_else(in_state(GameScreen::RoomIntro)),
                    ),
            ),
        )
        .add_systems(
            OnEnter(GameScreen::MainMenu),
            (
                save::keep_the_time_played,
                stats::end_given_up,
                world::cleanup_room,
                audio::stop_run_audio,
                audio::start_intro_music,
                camera::let_go_of_the_camera,
            ),
        )
        // A restart confirmed on the pause menu opens a new run the way the
        // main menu does: the room given up is taken down, and so is what the
        // run was playing, so the opening music carries the start room again.
        .add_systems(
            OnTransition {
                exited: GameScreen::ConfirmLeave,
                entered: GameScreen::RoomIntro,
            },
            (
                world::cleanup_room,
                audio::stop_run_audio,
                audio::start_intro_music,
                camera::let_go_of_the_camera,
            ),
        )
        .add_systems(
            OnEnter(GameScreen::Transitioning),
            (audio::fade_out_intro_music, camera::let_go_of_the_camera),
        )
        // A run is counted from the moment it opens, from the main menu or
        // restarted from the pause menu.
        .add_systems(
            OnTransition {
                exited: GameScreen::MainMenu,
                entered: GameScreen::RoomIntro,
            },
            stats::begin_a_run,
        )
        .add_systems(
            OnTransition {
                exited: GameScreen::ConfirmLeave,
                entered: GameScreen::RoomIntro,
            },
            stats::begin_a_run,
        )
        // A won run leads back to the Hub too: the room it was won in stood
        // behind the screen it ended on, and goes now.
        .add_systems(
            OnTransition {
                exited: GameScreen::Complete,
                entered: GameScreen::RoomIntro,
            },
            (
                world::cleanup_room,
                audio::start_intro_music,
                camera::let_go_of_the_camera,
                stats::begin_a_run,
            ),
        )
        // Death leads back to the Hub, where the next run begins. The
        // room was taken down as the run ended.
        .add_systems(
            OnTransition {
                exited: GameScreen::Dead,
                entered: GameScreen::RoomIntro,
            },
            (stats::begin_a_run, death::shut_on_the_hero),
        )
        .add_systems(Update, stats::keep_the_stats.after(flow::room_clear_check))
        .add_systems(
            Update,
            (
                (hub::wake_the_hub, hub::stir_the_echoes).chain(),
                hub::switch_weapon
                    .before(player::update_player)
                    .run_if(in_state(GameScreen::Playing)),
                hub::show_the_weapon,
            ),
        )
        .add_systems(OnEnter(GameScreen::Build), build_window::open_build_window)
        .add_systems(OnEnter(GameScreen::Shop), shop::open_the_list)
        .add_systems(OnEnter(GameScreen::Bonus), bonus_screen::name_the_build_key)
        .add_systems(
            Update,
            (
                (
                    build_window::navigate_build_window,
                    build_window::toggle_test_room_bonuses,
                )
                    .chain()
                    .run_if(in_state(GameScreen::Build)),
                (
                    build_window::update_build_window,
                    build_window::mark_the_build.run_if(in_state(GameScreen::Build)),
                )
                    .chain(),
                (
                    shop::shop_at_the_merchant,
                    shop::lay_out_the_list_again,
                    shop::scroll_the_list,
                )
                    .chain()
                    .run_if(in_state(GameScreen::Shop)),
                (
                    shop::open_the_shop_at_the_merchant,
                    hub::step_up_to_the_rift,
                )
                    .run_if(in_state(GameScreen::Playing)),
                dialogue::go_on_talking.run_if(in_state(GameScreen::Dialogue)),
                dialogue::show_the_chat_box,
                shop::update_the_shop,
                shop::mark_the_ware,
                glossary::update_glossary,
                glossary_demo::play_demos,
                (
                    bonus_text::write_descriptions.after(bonus_screen::update_bonus_screen),
                    marks::draw_the_marks.after(bonus_screen::mark_the_offers),
                    marks::draw_the_level_ticks.after(bonus_screen::mark_the_offers),
                ),
            )
                .chain(),
        )
        .add_systems(
            OnEnter(GameScreen::Dead),
            (
                stats::end_in_death.before(world::cleanup_room),
                world::cleanup_room,
                audio::stop_run_audio,
                audio::start_intro_music,
                camera::let_go_of_the_camera,
                death::back_to_the_hub
                    .after(stats::end_in_death)
                    .after(world::cleanup_room),
            ),
        )
        .add_systems(
            OnEnter(GameScreen::Complete),
            (
                stats::end_in_victory,
                run_end::open_the_run_end,
                audio::stop_run_audio,
                audio::queue_victory_cue,
            )
                .chain(),
        )
        .add_systems(OnExit(GameScreen::Complete), run_end::close_the_run_end)
        .add_systems(
            Update,
            (
                run_end::skip_the_run_end.before(menus::navigate_menus),
                run_end::show_the_run_end,
                run_end::show_the_hero,
            )
                .chain()
                .run_if(in_state(GameScreen::Complete)),
        )
        .add_systems(
            Update,
            (
                interface::update_letterbox,
                screens::update_screen_text,
                (
                    title::wake_the_title,
                    title::land_the_leap,
                    menus::navigate_menus.run_if(title::menu_is_up),
                    menus::flash_pressed_buttons,
                    screens::handle_screen_input.run_if(title::menu_is_up),
                    menus::update_menu,
                    (
                        menus::highlight_menu_buttons,
                        menus::light_card_frames,
                        menus::update_setting_readings,
                    ),
                    title::ease_the_menu_in.run_if(in_state(GameScreen::MainMenu)),
                )
                    .chain(),
                interface::update_room_transition_overlay,
                interface::update_menu_modal,
                (
                    bonus_screen::update_bonus_screen,
                    bonus_screen::mark_the_offers.run_if(in_state(GameScreen::Bonus)),
                    bonus_screen::light_the_offers,
                ),
                // The skyline is laid behind the view as it now stands.
                camera::update_background_parallax.after(passage::walk_the_passage),
                interface::update_hud,
                (interface::update_run_supplies, interface::show_the_moves),
                run_timer::update_run_timer,
                interface::update_chapter_pips,
                interface::update_health_bar,
                interface::update_dust_bar,
                interface::show_earned_shards,
                boss_bar::update_boss_bars,
                enemy_markers::update_enemy_markers.after(camera::follow_camera),
                shaders::attach_glows,
                interact::show_the_interact_prompt,
                (
                    skyline::show_the_skyline,
                    skyline::slide_the_skyline,
                    title::show_the_title,
                    title::lay_the_title_scene,
                    title::darken_after_the_leap,
                    title::blink_the_prompt,
                ),
            ),
        )
        .add_systems(
            Update,
            (
                // The Hub opening after a death holds the
                // camera on it from the room's first frame, before the hero
                // is let go.
                camera::follow_camera.run_if(
                    not(in_state(GameScreen::RoomIntro))
                        .or_else(any_with_component::<death::OpeningOnTheHero>)
                        .or_else(walked_in)
                        .and_then(not(in_state(GameScreen::Passage))),
                ),
                (player::update_player, player::feel_the_weight)
                    .chain()
                    .run_if(not(in_state(GameScreen::RoomIntro)).or_else(walked_in)),
            )
                .chain()
                .before(combat::use_the_techniques)
                .run_if(
                    in_state(GameScreen::Playing)
                        .or_else(in_state(GameScreen::Bonus))
                        // The hero settles behind the talk, without input.
                        .or_else(in_state(GameScreen::Dialogue))
                        .or_else(in_state(GameScreen::Passage))
                        .or_else(in_state(GameScreen::RoomIntro)),
                ),
        )
        .add_systems(
            Update,
            (
                // After `update_player`: the techniques start from where it
                // left the player, and land what its leaps and dashes reached.
                combat::use_the_techniques,
                combat::fly_the_grab_hooks,
                (combat::power_the_dash, combat::trail_the_dash).chain(),
                // Release, on its own key, lets the dust go.
                (
                    combat::throw_weapon_moves,
                    combat::gather_the_charge,
                    combat::release_the_dust,
                )
                    .chain(),
                // Fast Dust jumps on the frame after the hit, and erosion
                // ticks before the enemies act at the pace it sets; then what
                // became of the dust is seen.
                (
                    combat::jump_the_dust,
                    combat::erode_the_clinging,
                    combat::take_back_the_wisps,
                    combat::answer_the_dust,
                )
                    .chain(),
                (
                    combat::deal_the_turns,
                    combat::leave_the_remains,
                    combat::redraw_the_fallen,
                    combat::listen,
                    combat::keep_the_herds,
                    combat::keep_the_paths,
                    combat::update_enemy_ai,
                    death::leave_the_fallen,
                    combat::hide_in_the_smoke,
                    combat::age_the_living,
                    combat::fade_the_untouchable,
                    combat::show_the_habits,
                )
                    .chain(),
                (combat::dress_the_clinging, combat::shift_the_boss_phase).chain(),
                combat::update_enemy_platform_physics,
                combat::update_falls,
                (
                    combat::put_out_a_won_room,
                    // What a wave leaves is raised where it stands before it
                    // moves on, from the frame it sets off.
                    combat::raise_the_wave_trails,
                    combat::update_projectiles,
                    combat::burn_the_flares,
                    combat::wear_down_the_stuck_shots,
                    combat::dress_the_bolts,
                    combat::update_hazards,
                    combat::sweep_the_beams,
                    combat::show_the_dive_lines,
                    combat::bring_down_the_rain,
                    (combat::light_the_fuses, combat::burn_the_fuses).chain(),
                )
                    .chain(),
                // A tuple holds twenty systems at most: what a fight
                // leaves on screen is one of them.
                (
                    combat::scatter_the_numbers,
                    combat::update_damage_numbers,
                    combat::break_up_the_dead,
                    combat::tumble_the_wreckage,
                    combat::update_dead_enemies,
                    combat::eat_the_dead,
                    combat::weather_the_stone,
                    combat::shatter_the_dead,
                    combat::drain_the_dead,
                    (combat::erode_the_dead, combat::blow_the_sand).chain(),
                    combat::crumble_the_rubble,
                    combat::update_impact_effects,
                    combat::shake_the_floor,
                    combat::arc_over_a_turned_boss,
                    combat::update_health_bars,
                    combat::update_enemy_shields,
                    combat::shed_the_dust,
                )
                    .chain(),
                death::stage_the_death,
                (
                    combat::send_in_the_next_wave,
                    combat::raise_the_arriving,
                    entrances::dress_the_entrances,
                    impact::give_under_blows,
                    impact::let_go_of_the_held,
                    player::show_the_wound,
                    combat::show_the_exposure,
                )
                    .chain(),
                bonus_pickup::spawn_bonus_pickup,
                interact::mark_what_is_in_reach,
                (
                    bonus_pickup::update_bonus_pickup,
                    bonus_pickup::start_the_opening,
                    bonus_pickup::open_the_bonus,
                )
                    .chain(),
                // The step out comes last: the next room is not to be found
                // cleared by the fallen of the one left.
                (passage::open_the_way, drift::set_off).chain(),
                (flow::room_clear_check, passage::step_out).chain(),
            )
                .chain()
                .run_if(in_state(GameScreen::Playing)),
        )
        // On every screen, so a freeze a blow began always ends, whatever
        // the screen has turned to meanwhile.
        .add_systems(
            Update,
            impact::feel_the_impacts.before(camera::follow_camera),
        )
        .add_systems(
            Update,
            (
                boss_drops::drop_what_the_boss_held,
                boss_drops::pick_up_what_the_boss_held,
                boss_drops::lift_the_labels,
            )
                .chain(),
        )
        .add_systems(Update, room_won::pace_the_clock)
        // A fight won clears what it left behind and is played out in the
        // room (`room_won`).
        .add_systems(
            Update,
            (
                combat::clear_room_combat_effects
                    .run_if(room_won::the_fight_is_won)
                    .after(flow::room_clear_check),
                room_won::play_the_win
                    .before(camera::follow_camera)
                    .run_if(in_state(GameScreen::Playing)),
            ),
        )
        .add_systems(
            Update,
            (
                flow::handle_bonus_input,
                bonus_screen::open_the_build_from_the_offers,
            )
                .run_if(in_state(GameScreen::Bonus)),
        )
        .add_systems(
            Update,
            (
                room_intro::update_room_intro.run_if(in_state(GameScreen::RoomIntro)),
                (
                    room_intro::pose_room_intro,
                    entrances::dress_the_entrances,
                    drift::carry_the_smoke,
                    drift::gather_into_the_hero,
                    crossing::open_out_from_the_hero.run_if(in_state(GameScreen::RoomIntro)),
                )
                    .chain()
                    .run_if(
                        in_state(GameScreen::RoomLoading)
                            .or_else(in_state(GameScreen::Crossing))
                            .or_else(in_state(GameScreen::Passage))
                            .or_else(in_state(GameScreen::TransitioningOut))
                            .or_else(in_state(GameScreen::RoomIntro)),
                    ),
            )
                .chain(),
        )
        .add_systems(
            Update,
            flow::update_room_transition.run_if(in_state(GameScreen::Transitioning)),
        )
        .add_systems(
            Update,
            // After the timer has ticked, so the dark is shut on the frame
            // the room is left.
            (drift::come_apart, crossing::close_in_on_the_hero)
                .after(flow::update_room_transition)
                .run_if(in_state(GameScreen::Transitioning)),
        )
        // Wherever the dark between two rooms stands, on whatever screen.
        .add_systems(
            Update,
            (death::open_out_from_the_hero, crossing::draw_the_iris)
                .chain()
                .before(camera::follow_camera),
        )
        .add_systems(
            Update,
            (crossing::cross_the_city, crossing::update_the_crossing)
                .chain()
                .run_if(in_state(GameScreen::Crossing)),
        )
        .add_systems(
            Update,
            flow::update_room_transition_fade_out.run_if(in_state(GameScreen::TransitioningOut)),
        )
        // What the bonuses show of themselves, after the fight has moved on
        // this frame.
        .add_systems(
            Update,
            (
                tells::show_bonus_tells,
                tells::leave_afterimages,
                tells::update_fading,
            )
                .chain()
                .after(flow::room_clear_check)
                .run_if(in_state(GameScreen::Playing)),
        )
        .add_systems(
            Update,
            (
                tells::update_the_tray,
                wash::wash_the_screen,
                ui_style::fit_the_interface,
                ui_motion::animate_appearing,
                ui_motion::animate_disappearing,
                ui_motion::animate_shaking,
                ui_motion::tick_press_flashes,
            ),
        )
        .add_systems(
            Update,
            audio::mourn_the_fallen.run_if(in_state(GameScreen::Playing)),
        )
        .add_systems(
            Update,
            (
                assets::animate_sprites,
                combat::update_hit_effects,
                motes::drift_the_motes,
                combat::move_the_flecks,
            )
                .run_if(
                    in_state(GameScreen::Playing)
                        .or_else(in_state(GameScreen::RoomIntro))
                        .or_else(in_state(GameScreen::Transitioning))
                        .or_else(in_state(GameScreen::Crossing))
                        .or_else(in_state(GameScreen::Passage))
                        .or_else(in_state(GameScreen::Bonus))
                        // The Hub goes on moving behind the merchant's shelves,
                        // the talk and the rift's question.
                        .or_else(in_state(GameScreen::Shop))
                        .or_else(in_state(GameScreen::Dialogue))
                        .or_else(in_state(GameScreen::ConfirmRun)),
                ),
        )
        .add_systems(
            PostUpdate,
            (
                audio::play_sound_queue,
                audio::play_the_next_track,
                audio::sound_the_boss_charge,
                audio::update_audio_volume,
            )
                .chain(),
        );
    }
}

#[derive(States, Debug, Clone, Copy, Default, Eq, PartialEq, Hash)]
enum GameScreen {
    #[default]
    MainMenu,
    /// Room entrance: the player walks in, then the enemies appear.
    RoomIntro,
    Playing,
    Paused,
    /// Asks, over the paused run, whether to give it up: the pause menu's
    /// Restart and Give up both end the run being played.
    ConfirmLeave,
    Bonus,
    /// Every bonus the run owns and what each is doing, over the paused
    /// room: `GameAction::ShowBuild` opens and closes it.
    Build,
    /// What the Hub's merchant sells, over the paused Hub: Interact on them
    /// opens it.
    Shop,
    /// Talk in the Hub, in a box over it (`dialogue.rs`).
    Dialogue,
    /// Asks, over the Hub, whether to start a run, saying what it takes:
    /// Interact on the rift opens it (`hub.rs`).
    ConfirmRun,
    Transitioning,
    RoomLoading,
    /// In the dark between two rooms, the smoke carrying the hero across.
    Crossing,
    /// Walking from one room's gate to the next one's (`passage.rs`).
    Passage,
    TransitioningOut,
    Settings,
    Controls,
    /// Over the main menu's scene, the saved games to continue or to start
    /// over in, and whether to give one up.
    Saves,
    Dead,
    Complete,
    /// Debug room editor (debug builds only).
    #[cfg(debug_assertions)]
    Editor,
}

impl GameScreen {
    /// The screens the player stands in the room on: playing it, forming in
    /// it, or drifting out of it. Crossing between rooms is still being in
    /// the run, so the HUD stays up rather than blinking off and back on.
    pub(crate) fn shows_the_hud(self) -> bool {
        matches!(
            self,
            Self::RoomIntro
                | Self::Playing
                | Self::Transitioning
                | Self::RoomLoading
                | Self::Crossing
                | Self::Passage
        )
    }
}

/// Whether the room opening was walked into: the hero keeps the controls.
fn walked_in(session: Res<RunSession>) -> bool {
    session.walked_in
}

fn move_towards(current: f32, target: f32, max_delta: f32) -> f32 {
    if (target - current).abs() <= max_delta {
        target
    } else {
        current + (target - current).signum() * max_delta
    }
}
