use super::*;
use crate::data::{ChapterConfig, DeviceKind, RoomConfig};
use bevy::audio::{PlaybackSettings, Volume};

#[test]
fn the_editor_keeps_echoes_in_the_hub() {
    for from_run in [false, true] {
        let mut game = HeadlessGame::new();
        {
            let mut data = game.app.world_mut().resource_mut::<GameData>();
            for room_id in [0, 1] {
                let mut room: RoomConfig = yaml_serde::from_str(
                    "
room_id: 0
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_riveted_wall, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns: []
echo_spots: [{ x_h: 6, y_h: 1 }]
devices: [{ kind: rift, position_h: { x: 12, y: 1 } }]
",
                )
                .expect("the room parses");
                room.room_id = room_id;
                data.rooms.insert(room_id, room);
            }
        }
        game.app
            .world_mut()
            .resource_mut::<PlayerSave>()
            .slot_mut()
            .deaths = 1;
        if from_run {
            game.start_run();
            game.tap(KeyCode::Space);
            game.tap(KeyCode::Escape);
            assert_eq!(game.screen(), GameScreen::Paused);
        }
        game.press_menu(MenuAction::OpenEditor);
        assert_eq!(game.screen(), GameScreen::Editor);
        let first = game.session().room_id;
        for room_id in [first, 1 - first, first, 1 - first] {
            game.run_seconds(0.1);
            let world = game.app.world_mut();
            let expected = usize::from(room_id == RoomConfig::HUB_ID);
            assert_eq!(
                world.query::<&hub::Echo>().iter(world).count(),
                expected,
                "echoes belong only in the edited Hub"
            );
            game.tap(if room_id == RoomConfig::HUB_ID {
                KeyCode::PageDown
            } else {
                KeyCode::PageUp
            });
        }
        assert_eq!(game.session().room_id, first, "browsing preserves the run");
    }
}

#[test]
fn the_editor_silences_music_and_effects_and_restores_audio_when_closed() {
    for from_run in [false, true] {
        let mut game = HeadlessGame::new();
        if from_run {
            *game
                .app
                .world_mut()
                .resource_mut::<GameData>()
                .rooms
                .get_mut(&1)
                .expect("room 1 exists") = yaml_serde::from_str(
                "
room_id: 1
size: { width_h: 24, height_h: 13.5 }
player_spawn: { x_h: 2.5, y_h: 1 }
platforms:
  - { material: city_pavement, rect_h: { x: 0, y: 0, width: 24, height: 1 } }
enemy_spawns: []
bonus: { x_h: 20, y_h: 1 }
",
            )
            .expect("the room parses");
            game.start_run();
            game.tap(KeyCode::Space);
            game.tap(KeyCode::Escape);
            assert_eq!(game.screen(), GameScreen::Paused);
        }
        game.press_menu(MenuAction::OpenEditor);
        assert_eq!(game.screen(), GameScreen::Editor);
        for cue in [SoundCue::Jump, SoundCue::UiConfirm] {
            game.app.world_mut().resource_mut::<SoundQueue>().push(cue);
        }
        game.app.update();
        let world = game.app.world_mut();
        let mut sounds = world.query_filtered::<&PlaybackSettings, With<ManagedAudio>>();
        assert!(sounds.iter(world).count() > 0, "audio layers are present");
        assert!(
            sounds
                .iter(world)
                .all(|sound| sound.volume == Volume::Linear(0.0))
        );

        game.tap(KeyCode::Escape);
        game.tap(KeyCode::Escape);
        game.wait_for_screen(GameScreen::MainMenu, 1.0);
        let world = game.app.world_mut();
        assert!(
            world
                .query::<(&ManagedAudio, &PlaybackSettings)>()
                .iter(world)
                .any(|(audio, sound)| audio.class == AudioClass::IntroMusic
                    && sound.volume != Volume::Linear(0.0))
        );
    }
}

/// Presses Cmd+`letter` as an AZERTY Mac sends it: the key is reported by its
/// QWERTY position (`code`) and typed as `letter`, and while Cmd is held macOS
/// sends no key-up, so a repeat arrives as a second press of a held key.
fn command_presses(game: &mut HeadlessGame, code: KeyCode, letter: &str, presses: usize) {
    game.typed_key(KeyCode::SuperLeft, Key::Super, ButtonState::Pressed);
    game.app.update();
    for _ in 0..presses {
        game.typed_key(code, Key::Character(letter.into()), ButtonState::Pressed);
        game.app.update();
    }
    game.typed_key(code, Key::Character(letter.into()), ButtonState::Released);
    game.typed_key(KeyCode::SuperLeft, Key::Super, ButtonState::Released);
    game.app.update();
}

#[test]
fn the_edited_room_is_lit_and_laid_out_as_it_is_played() {
    let mut game = HeadlessGame::with_copied_data();
    game.press_menu(MenuAction::OpenEditor);
    assert_eq!(game.screen(), GameScreen::Editor);
    game.run_seconds(0.2);
    let shown = game.app.world().resource::<lighting::ShownRoom>().0;
    assert_eq!(
        shown.map(|shown| shown.room_id),
        Some(game.session().room_id),
        "the edited room is lit"
    );
    let world = game.app.world_mut();
    let specks = world
        .query_filtered::<(), With<lighting::Speck>>()
        .iter(world)
        .count();
    assert!(specks > 0, "and its mood laid out: dust in the air");
}

#[test]
fn the_editor_edits_undoes_with_cmd_z_on_azerty_saves_and_playtests() {
    let mut game = HeadlessGame::with_copied_data();
    // Its door would have to be given a floor again in a wider room.
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("the room is in the data")
        .exit = None;
    game.press_menu(MenuAction::OpenEditor);
    assert_eq!(game.screen(), GameScreen::Editor);
    // The editor opens the start room, the empty room 0; Page Down moves on
    // to room 1, which this scenario edits.
    game.tap(KeyCode::PageDown);
    let width = |game: &HeadlessGame| {
        game.data()
            .rooms
            .get(&1)
            .expect("the room is in the data")
            .size
            .width_h
    };
    let original = width(&game);
    let (step, edited) = (KeyCode::ArrowRight, original + 0.5);
    let playable = |game: &HeadlessGame| {
        game.data()
            .rooms
            .get(&1)
            .expect("the room is in the data")
            .playable
    };
    assert!(playable(&game), "room 1 is played in runs");

    // Room rows: Room, Chapter, then Playable, which Right takes out of
    // runs; Down again selects the width, then two edits.
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::ArrowDown);
    game.tap(step);
    assert!(!playable(&game), "the editor marks the room unplayable");
    game.tap(KeyCode::ArrowDown);
    game.tap(step);
    assert_eq!(width(&game), edited);
    // M turns to the chapter's rows, where Background 1 is the chapter's:
    // the edit changes its look.
    game.tap(KeyCode::KeyM);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::ArrowRight);
    let background = game.data().chapter(1).look.background_profiles.clone();

    // Cmd+Z, typed with AZERTY's Z key (QWERTY's W), undoes both edits.
    command_presses(&mut game, KeyCode::KeyW, "z", 2);
    assert_eq!(width(&game), original, "two Cmd+Z presses undo both edits");
    assert!(!playable(&game), "and leave the earlier one");
    assert_ne!(game.data().chapter(1).look.background_profiles, background);

    // Back on the room's rows (past the mood's), Cmd+S writes the edited
    // room to the data folder.
    game.tap(KeyCode::KeyM);
    game.tap(KeyCode::KeyM);
    for _ in 0..3 {
        game.tap(KeyCode::ArrowDown);
    }
    game.tap(step);
    command_presses(&mut game, KeyCode::KeyS, "s", 1);
    let saved_path = RoomConfig::file_path(&game.data().asset_root, 1);
    let saved: RoomConfig = yaml_serde::from_str(
        &fs::read_to_string(&saved_path).expect("the editor wrote the room file"),
    )
    .expect("the saved room is valid YAML");
    assert_eq!(saved.size.width_h, edited);
    assert!(!saved.playable, "the room is saved unplayable");

    // Cmd+R asks how the room should be played, and Enter plays it.
    command_presses(&mut game, KeyCode::KeyR, "r", 1);
    assert_eq!(game.screen(), GameScreen::Editor);
    game.tap(KeyCode::Enter);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().room_id, 1);
    assert_eq!(width(&game), edited);
}

#[test]
fn the_editor_selects_all_copies_into_another_room_adds_and_paints_a_decoration() {
    let mut game = HeadlessGame::with_copied_data();
    game.press_menu(MenuAction::OpenEditor);
    assert_eq!(game.screen(), GameScreen::Editor);
    // Page Down leaves the start room 0 for room 1, the room copied below.
    game.tap(KeyCode::PageDown);
    let room = |game: &HeadlessGame, room_id: u16| {
        game.data()
            .rooms
            .get(&room_id)
            .expect("the room is in the data")
            .clone()
    };
    let first = room(&game, 1);
    let second = room(&game, 2);
    let on_disk: RoomConfig = yaml_serde::from_str(
        &fs::read_to_string(RoomConfig::file_path(&game.data().asset_root, 1))
            .expect("room 1 is readable"),
    )
    .expect("room 1 is valid YAML");
    assert_eq!(first, on_disk, "the D that opens the editor adds nothing");

    // Cmd+A and Cmd+C copy every platform, decoration, and enemy of room 1;
    // Cmd+V pastes them into room 2, and Cmd+Z takes them out again.
    command_presses(&mut game, KeyCode::KeyA, "a", 1);
    command_presses(&mut game, KeyCode::KeyC, "c", 1);
    game.tap(KeyCode::PageDown);
    command_presses(&mut game, KeyCode::KeyV, "v", 1);
    let pasted = room(&game, 2);
    assert_eq!(
        pasted.platforms.len(),
        second.platforms.len() + first.platforms.len()
    );
    assert_eq!(
        pasted.enemy_spawns.len(),
        second.enemy_spawns.len() + first.enemy_spawns.len()
    );
    command_presses(&mut game, KeyCode::KeyZ, "z", 1);
    assert_eq!(room(&game, 2), second);
    assert_eq!(room(&game, 1), first, "copying leaves room 1 as it was");

    // D adds a decoration, its Fill row first: Right repaints it.
    game.tap(KeyCode::KeyD);
    let added = room(&game, 2).decorations.len();
    assert_eq!(added, second.decorations.len() + 1);
    let fill = |game: &HeadlessGame| {
        room(game, 2)
            .decorations
            .get(added - 1)
            .expect("the decoration added")
            .fill
            .clone()
    };
    let before = fill(&game);
    game.tap(KeyCode::ArrowRight);
    assert_ne!(fill(&game), before);

    // Cmd+S writes the decoration to room 2's file.
    command_presses(&mut game, KeyCode::KeyS, "s", 1);
    let saved: RoomConfig = yaml_serde::from_str(
        &fs::read_to_string(RoomConfig::file_path(&game.data().asset_root, 2))
            .expect("the editor wrote the room file"),
    )
    .expect("the saved room is valid YAML");
    assert_eq!(saved.decorations.len(), added);
    assert_eq!(
        saved
            .decorations
            .get(added - 1)
            .expect("the decoration added")
            .fill,
        fill(&game)
    );
}

#[test]
fn the_editor_redraws_an_edited_room_with_its_background_in_place() {
    let mut game = HeadlessGame::with_copied_data();
    game.press_menu(MenuAction::OpenEditor);
    assert_eq!(game.screen(), GameScreen::Editor);

    // P adds a platform and redraws the room on the frame of the press: the
    // new background layers must already sit on the camera, not flash elsewhere.
    game.key(KeyCode::KeyP, ButtonState::Pressed);
    game.app.update();
    let world = game.app.world_mut();
    let camera_y = world
        .query_filtered::<&Transform, With<RoomCamera>>()
        .single(world)
        .expect("one camera")
        .translation
        .y;
    let backgrounds = world
        .query_filtered::<&Transform, With<camera::BackgroundParallax>>()
        .iter(world)
        .map(|transform| transform.translation.y)
        .collect::<Vec<_>>();
    assert!(!backgrounds.is_empty());
    assert!(
        backgrounds
            .iter()
            .all(|&y| (y - camera_y).abs() < f32::EPSILON),
        "background layers at {backgrounds:?}, camera at {camera_y}"
    );
}

#[test]
fn the_editor_shows_its_shortcuts_only_while_h_is_held() {
    let mut game = HeadlessGame::with_copied_data();
    game.press_menu(MenuAction::OpenEditor);
    assert_eq!(game.screen(), GameScreen::Editor);
    let help_visible = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<(&Text, &InheritedVisibility)>()
            .iter(world)
            .find(|(text, _)| text.0 == "box-select")
            .map(|(_, visibility)| visibility.get())
    };
    assert_eq!(help_visible(&mut game), Some(false), "hidden by default");
    game.key(KeyCode::KeyH, ButtonState::Pressed);
    game.app.update();
    assert_eq!(help_visible(&mut game), Some(true), "shown while H is held");
    game.key(KeyCode::KeyH, ButtonState::Released);
    game.app.update();
    assert_eq!(
        help_visible(&mut game),
        Some(false),
        "hidden again on release"
    );
}

#[test]
fn the_editor_toggles_the_viewport_and_sight_overlays() {
    let mut game = HeadlessGame::with_copied_data();
    game.press_menu(MenuAction::OpenEditor);
    assert_eq!(game.screen(), GameScreen::Editor);
    // Room 1, which has enemies, so the sight overlay draws its bands and
    // lines for real rather than finding nothing to draw.
    game.tap(KeyCode::PageDown);
    // The status bar names the overlays that are on, and says nothing of
    // them while none is, so a toggle is visible even without a window to
    // draw them in.
    let shown = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world.query::<&Text>().iter(world).find_map(|text| {
            text.0
                .split("     ")
                .find(|part| part.starts_with("Overlays"))
                .map(str::to_string)
        })
    };
    assert_eq!(shown(&mut game), None, "none are on to begin with");

    game.tap(KeyCode::KeyF);
    assert_eq!(shown(&mut game).as_deref(), Some("Overlays: frame"));
    game.tap(KeyCode::KeyV);
    assert_eq!(shown(&mut game).as_deref(), Some("Overlays: frame, sight"));

    // Each key turns its own overlay back off, and the room is never edited.
    let room = game
        .data()
        .rooms
        .get(&1)
        .expect("the room is in the data")
        .clone();
    game.tap(KeyCode::KeyF);
    assert_eq!(shown(&mut game).as_deref(), Some("Overlays: sight"));
    game.tap(KeyCode::KeyV);
    assert_eq!(shown(&mut game), None);
    assert_eq!(
        *game.data().rooms.get(&1).expect("the room is in the data"),
        room,
        "the toggles edit nothing"
    );
}

#[test]
fn the_clean_view_hides_the_panels_until_g_or_escape() {
    let mut game = HeadlessGame::with_copied_data();
    game.press_menu(MenuAction::OpenEditor);
    assert_eq!(game.screen(), GameScreen::Editor);
    let toolbar_visible = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<(&Text, &InheritedVisibility)>()
            .iter(world)
            .find(|(text, _)| text.0 == "+ Platform")
            .map(|(_, visibility)| visibility.get())
    };
    assert_eq!(toolbar_visible(&mut game), Some(true));
    game.tap(KeyCode::KeyG);
    assert_eq!(
        toolbar_visible(&mut game),
        Some(false),
        "G shows the room alone"
    );
    game.tap(KeyCode::KeyG);
    assert_eq!(
        toolbar_visible(&mut game),
        Some(true),
        "G again brings it back"
    );
    game.tap(KeyCode::KeyG);
    game.tap(KeyCode::Escape);
    assert_eq!(toolbar_visible(&mut game), Some(true), "Escape leaves it");
    assert_eq!(
        game.screen(),
        GameScreen::Editor,
        "without leaving the editor"
    );
}

#[test]
fn escape_asks_before_leaving_the_editor() {
    let mut game = HeadlessGame::new();
    game.press_menu(MenuAction::OpenEditor);
    let asked = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<&Text>()
            .iter(world)
            .any(|text| text.0.starts_with("Leave the editor?"))
    };
    assert!(!asked(&mut game));
    game.tap(KeyCode::Escape);
    game.run_seconds(0.1);
    assert_eq!(
        game.screen(),
        GameScreen::Editor,
        "one press does not leave"
    );
    assert!(asked(&mut game), "the status bar asks first");

    // Doing anything else stays, and the next Escape asks again.
    game.tap(KeyCode::ArrowDown);
    game.run_seconds(0.1);
    assert!(!asked(&mut game));
    game.tap(KeyCode::Escape);
    game.run_seconds(0.1);
    assert_eq!(game.screen(), GameScreen::Editor);
    assert!(asked(&mut game));
    game.tap(KeyCode::Escape);
    game.wait_for_screen(GameScreen::MainMenu, 1.0);
}

#[test]
fn a_playtest_is_played_the_way_its_settings_ask() {
    let mut game = HeadlessGame::with_copied_data();
    game.press_menu(MenuAction::OpenEditor);
    game.tap(KeyCode::PageDown);
    assert!(
        !game
            .data()
            .rooms
            .get(&1)
            .expect("the room is in the data")
            .enemy_spawns
            .is_empty()
    );

    // Cmd+R opens the settings on their first row, the room. Down and Right
    // turn infinite health on, Down and Right turn the enemies off, and Down
    // and a Left (wrapping round from none) ask for every bonus.
    command_presses(&mut game, KeyCode::KeyR, "r", 1);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::ArrowRight);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::ArrowRight);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::ArrowLeft);
    // Escape puts the settings away without leaving the editor or playing.
    game.tap(KeyCode::Escape);
    assert_eq!(game.screen(), GameScreen::Editor);

    // They are remembered, and a second Cmd+R plays the room with them.
    command_presses(&mut game, KeyCode::KeyR, "r", 2);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().room_id, 1);
    assert!(game.enemies().is_empty(), "the room opens empty");
    // Every bonus, but one kind of dust on each move: the infusions
    // taken last replace the others on their move.
    let bonuses = &game.data().bonuses.bonuses;
    assert_eq!(
        game.session().owned_bonuses.len(),
        bonuses
            .iter()
            .filter(|bonus| bonus.infusion().is_none())
            .count()
            + MoveSlot::ALL.len()
    );
    // With every bonus owned, the empty room's door opens at once and makes
    // the player hardier: health is read once that has settled.
    game.run_seconds(0.2);
    let health = game.session().health;
    game.hit_player(health * 2.0);
    game.run_seconds(0.3);
    assert_eq!(game.session().health, health, "a hit costs no health");
    // The room is empty and its door already open, so the hero may well be
    // on their way out of it by now: what matters is that they are alive.
    assert_ne!(game.screen(), GameScreen::Dead, "and the run goes on");
}

#[test]
fn the_test_room_toggles_any_bonus_and_starts_its_waves_over() {
    let mut game = HeadlessGame::with_copied_data();
    game.press_menu(MenuAction::OpenEditor);

    // Right on the settings' first row asks for the test room.
    command_presses(&mut game, KeyCode::KeyR, "r", 1);
    game.tap(KeyCode::ArrowRight);
    game.tap(KeyCode::Enter);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().room_id, RoomConfig::TEST_ROOM_ID);
    assert!(game.session().owned_bonuses.is_empty());

    // Tab lists every bonus. Enter turns the first on at its lowest rarity,
    // Up raises it, Right walks on to one on another move, which Enter turns
    // on too, and Backspace turns them all off.
    game.tap(KeyCode::Tab);
    assert_eq!(game.screen(), GameScreen::Build);
    let (first, second) = {
        let bonuses = &game.data().bonuses.bonuses;
        let first = bonuses.first().expect("the game has bonuses");
        let second = bonuses.get(1).expect("the game has two bonuses");
        let rarities = first.rarities.keys().copied().collect::<Vec<_>>();
        ((first.id.clone(), rarities), second.id.clone())
    };
    game.tap(KeyCode::Enter);
    assert_eq!(
        game.session().owned_bonuses,
        [BonusPick::new(
            &first.0,
            *first.1.first().expect("a bonus has a rarity")
        )]
    );
    game.tap(KeyCode::ArrowUp);
    assert_eq!(
        game.session()
            .owned_bonuses
            .first()
            .expect("one bonus is owned")
            .rarity,
        *first.1.get(1 % first.1.len()).expect("the next rarity")
    );
    let steps = game
        .app
        .world()
        .resource::<BuildFocus>()
        .order
        .iter()
        .position(|pick| pick.id == second)
        .expect("every bonus is listed");
    for _ in 0..steps {
        game.tap(KeyCode::ArrowRight);
    }
    game.tap(KeyCode::Enter);
    assert!(game.session().has_bonus(&second));
    assert_eq!(game.session().owned_bonuses.len(), 2);
    game.tap(KeyCode::Backspace);
    assert!(game.session().owned_bonuses.is_empty());

    // A number picks the weapon, in the order of the weapons' file, and H
    // turns infinite health on and off.
    let last = game.data().weapons.weapons.len();
    let last_weapon = game.data().weapons.weapons.keys().last().cloned();
    game.tap(
        *crate::game::build_window::TEST_ROOM_WEAPON_KEYS
            .get(last - 1)
            .expect("no more than nine weapons"),
    );
    assert_eq!(game.session().weapon, last_weapon);
    game.tap(KeyCode::KeyH);
    assert!(game.session().playtest.infinite_health);
    game.tap(KeyCode::KeyH);
    assert!(!game.session().playtest.infinite_health);
    game.tap(KeyCode::Tab);
    assert_eq!(game.screen(), GameScreen::Playing);

    // Its last wave down, the room is not cleared: the first comes back.
    game.defeat_enemies();
    game.run_seconds(0.1);
    assert_ne!(game.session().wave, 0);
    let mut waited_s = 0.0;
    while game.session().wave != 0 {
        assert!(waited_s < 5.0, "the first wave should have come back");
        game.run_seconds(0.1);
        waited_s += 0.1;
    }
    assert!(!game.session().room_cleared);
    assert!(!game.enemies().is_empty());
}

#[test]
fn tab_moves_the_selection_to_the_closest_item_of_the_same_kind() {
    let mut game = HeadlessGame::with_copied_data();
    game.press_menu(MenuAction::OpenEditor);
    game.tap(KeyCode::PageDown);
    let enemies = |game: &HeadlessGame| {
        game.data()
            .rooms
            .get(&1)
            .expect("the room is in the data")
            .enemy_spawns
            .clone()
    };
    let authored = enemies(&game).len();

    // Two enemies added on the same spot; the second, left selected, is
    // put on another slot so the two can be told apart.
    game.tap(KeyCode::KeyE);
    game.tap(KeyCode::KeyE);
    game.tap(KeyCode::ArrowRight);
    let (first, second) = (
        enemies(&game)
            .get(authored)
            .expect("the first enemy added")
            .clone(),
        enemies(&game)
            .get(authored + 1)
            .expect("the second enemy added")
            .clone(),
    );
    assert_ne!(first.enemy, second.enemy);

    // Tab leaves the second for the first, the closest enemy there is, so
    // Delete removes the first and only the first.
    game.tap(KeyCode::Tab);
    game.tap(KeyCode::Delete);
    assert_eq!(enemies(&game).len(), authored + 1);
    assert_eq!(enemies(&game).get(authored), Some(&second));
}

#[test]
fn the_editor_places_a_prop_swaps_its_sprite_saves_and_deletes_it() {
    let mut game = HeadlessGame::with_copied_data();
    game.press_menu(MenuAction::OpenEditor);
    game.tap(KeyCode::PageDown);
    let props = |game: &HeadlessGame| {
        game.data()
            .rooms
            .get(&1)
            .expect("the room is in the data")
            .props
            .clone()
    };
    let authored = props(&game).len();

    // O places the catalog's first prop and selects it; its rows run Prop,
    // Layer, Solid, X, Y.
    game.tap(KeyCode::KeyO);
    assert_eq!(props(&game).len(), authored + 1);
    let placed = props(&game).get(authored).expect("the prop placed").clone();
    assert_eq!(game.data().props.props.keys().next(), Some(&placed.prop));

    // Right swaps it for the next sprite on the same spot.
    game.tap(KeyCode::ArrowRight);
    let swapped = props(&game).get(authored).expect("the prop placed").clone();
    assert_ne!(swapped.prop, placed.prop);
    assert_eq!(swapped.position_h, placed.position_h);

    // Cmd+S writes it to room 1's file, and Delete takes it out again.
    command_presses(&mut game, KeyCode::KeyS, "s", 1);
    let saved: RoomConfig = yaml_serde::from_str(
        &fs::read_to_string(RoomConfig::file_path(&game.data().asset_root, 1))
            .expect("the editor wrote the room file"),
    )
    .expect("the saved room is valid YAML");
    assert_eq!(saved.props, props(&game));
    game.tap(KeyCode::Delete);
    assert_eq!(props(&game).len(), authored);
}

#[test]
fn the_editor_makes_a_lamp_brighter_and_farther_reaching_and_saves_it() {
    let mut game = HeadlessGame::with_copied_data();
    game.press_menu(MenuAction::OpenEditor);
    game.tap(KeyCode::PageDown);
    let placed = |game: &HeadlessGame| {
        game.data()
            .rooms
            .get(&1)
            .and_then(|room| room.props.last())
            .expect("the prop placed")
            .clone()
    };

    // O places the catalog's first prop, the caged lamp; its two light rows
    // are the last, so Up from the first reaches them.
    game.tap(KeyCode::KeyO);
    assert_eq!(&*placed(&game).prop, "cage_lamp");
    game.tap(KeyCode::ArrowUp);
    game.tap(KeyCode::ArrowLeft);
    assert_eq!(placed(&game).light.reach, 0.9);
    game.tap(KeyCode::ArrowUp);
    game.tap(KeyCode::ArrowRight);
    game.tap(KeyCode::ArrowRight);
    assert_eq!(placed(&game).light.brightness, 1.2);

    // Cmd+S writes both, and C gives the lamp its kind's brightness back.
    command_presses(&mut game, KeyCode::KeyS, "s", 1);
    let saved: RoomConfig = yaml_serde::from_str(
        &fs::read_to_string(RoomConfig::file_path(&game.data().asset_root, 1))
            .expect("the editor wrote the room file"),
    )
    .expect("the saved room is valid YAML");
    assert_eq!(saved.props.last(), Some(&placed(&game)));
    game.tap(KeyCode::KeyC);
    assert_eq!(placed(&game).light.brightness, 1.0);
    assert_eq!(placed(&game).light.reach, 0.9);
}

#[test]
fn the_editor_redraws_the_chapter_in_a_colorway_saves_it_and_clears_it() {
    let mut game = HeadlessGame::with_copied_data();
    game.press_menu(MenuAction::OpenEditor);
    game.tap(KeyCode::PageDown);
    let colorway = |game: &HeadlessGame| game.data().chapter(1).look.colorway.clone();

    // The chapter's rows (M) run Chapter, Background 1, Background 2, then
    // Colorway.
    game.tap(KeyCode::KeyM);
    for _ in 0..3 {
        game.tap(KeyCode::ArrowDown);
    }
    // C takes off the colorway the chapter is authored in.
    game.tap(KeyCode::KeyC);
    assert_eq!(colorway(&game), None);
    // Right walks from none to the catalog's first colorway.
    game.tap(KeyCode::ArrowRight);
    let first = game.data().colorways.colorways.keys().next().cloned();
    assert!(first.is_some());
    assert_eq!(colorway(&game), first);

    // Cmd+S writes it into the chapter's file, and C gives the art its own
    // colors back.
    command_presses(&mut game, KeyCode::KeyS, "s", 1);
    let saved: ChapterConfig = yaml_serde::from_str(
        &fs::read_to_string(ChapterConfig::file_path(&game.data().asset_root, 1))
            .expect("the editor wrote the chapter file"),
    )
    .expect("the saved chapter is valid YAML");
    assert_eq!(saved.look.colorway, first);
    game.tap(KeyCode::KeyC);
    assert_eq!(colorway(&game), None);
}

#[test]
fn the_editor_places_a_device_tunes_it_saves_and_deletes_it() {
    let mut game = HeadlessGame::with_copied_data();
    game.press_menu(MenuAction::OpenEditor);
    game.tap(KeyCode::PageDown);
    let devices = |game: &HeadlessGame| {
        game.data()
            .rooms
            .get(&1)
            .expect("the room is in the data")
            .devices
            .clone()
    };
    let authored = devices(&game).len();

    // T places a hanged hull, the kind picked when nothing else was; its rows
    // run X, Y, Mirrored, Opacity, then its chain.
    game.tap(KeyCode::KeyT);
    assert_eq!(devices(&game).len(), authored + 1);
    let chain =
        |game: &HeadlessGame| match &devices(game).get(authored).expect("the device placed").kind {
            DeviceKind::HangedHull(hull) => Some(hull.chain_h),
            _ => None,
        };
    let before = chain(&game).expect("T added a hanged hull");
    for _ in 0..4 {
        game.tap(KeyCode::ArrowDown);
    }
    game.tap(KeyCode::ArrowRight);
    assert_eq!(
        chain(&game),
        Some(before + 0.25),
        "Right lengthens its chain by a quarter of an H"
    );

    // Cmd+S writes it to room 1's file, and Delete takes it out again.
    command_presses(&mut game, KeyCode::KeyS, "s", 1);
    let saved: RoomConfig = yaml_serde::from_str(
        &fs::read_to_string(RoomConfig::file_path(&game.data().asset_root, 1))
            .expect("the editor wrote the room file"),
    )
    .expect("the saved room is valid YAML");
    assert_eq!(saved.devices, devices(&game));
    game.tap(KeyCode::Delete);
    assert_eq!(devices(&game).len(), authored);
}

#[test]
fn the_editor_places_an_echo_spot_saves_it_and_deletes_it() {
    let mut game = HeadlessGame::with_copied_data();
    game.press_menu(MenuAction::OpenEditor);
    game.tap(KeyCode::PageDown);
    let spots = |game: &HeadlessGame| {
        game.data()
            .rooms
            .get(&1)
            .expect("the room is in the data")
            .echo_spots
            .clone()
    };
    let authored = spots(&game).len();

    // K places a spot an echo may stand on, and Cmd+S writes it to the file.
    game.tap(KeyCode::KeyK);
    assert_eq!(spots(&game).len(), authored + 1);
    command_presses(&mut game, KeyCode::KeyS, "s", 1);
    let saved: RoomConfig = yaml_serde::from_str(
        &fs::read_to_string(RoomConfig::file_path(&game.data().asset_root, 1))
            .expect("the editor wrote the room file"),
    )
    .expect("the saved room is valid YAML");
    assert_eq!(saved.echo_spots, spots(&game));

    // It is selected as it is placed, so Delete takes it out again.
    game.tap(KeyCode::Delete);
    assert_eq!(spots(&game).len(), authored);
}

#[test]
fn the_editor_shows_a_room_in_another_chapter_edits_that_chapter_and_playtests_it_there() {
    let mut game = HeadlessGame::with_copied_data();
    game.press_menu(MenuAction::OpenEditor);
    game.tap(KeyCode::PageDown);
    let shown_types = |game: &mut HeadlessGame| {
        let world = game.app.world_mut();
        world
            .query::<&EnemyBody>()
            .iter(world)
            .map(|enemy| enemy.type_id.to_string())
            .collect::<BTreeSet<_>>()
    };
    game.run_seconds(0.2);
    let chapter_one = shown_types(&mut game);
    assert!(chapter_one.contains("blade_unit"), "{chapter_one:?}");

    // The room's second row shows it in another chapter: its enemies are
    // that chapter's, and its light that chapter's mood.
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::ArrowRight);
    game.run_seconds(0.2);
    let chapter_two = shown_types(&mut game);
    assert!(chapter_two.contains("catto"), "{chapter_two:?}");
    assert!(!chapter_two.contains("blade_unit"), "{chapter_two:?}");
    let shown = game.app.world().resource::<lighting::ShownRoom>().0;
    assert_eq!(shown.map(|shown| shown.chapter_id), Some(2));

    // The chapter's rows: Chapter, Background 1 and 2, Colorway, Entrance,
    // then Slot 1, which Right gives another type.
    let slot = |game: &HeadlessGame| {
        game.data()
            .chapter(2)
            .enemy_slots
            .first()
            .expect("a first slot")
            .base
            .clone()
    };
    let before = slot(&game);
    game.tap(KeyCode::KeyM);
    for _ in 0..5 {
        game.tap(KeyCode::ArrowDown);
    }
    game.tap(KeyCode::ArrowRight);
    let after = slot(&game);
    assert_ne!(after, before);

    // The mood's rows: Chapter, Ambient, then Ambient level, a step up.
    let level = |game: &HeadlessGame| game.data().chapter(2).mood.ambient_level;
    let dim = level(&game);
    game.tap(KeyCode::KeyM);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::ArrowRight);
    assert!((level(&game) - dim - 0.02).abs() < 1e-5);

    // Cmd+S writes the chapter's file.
    command_presses(&mut game, KeyCode::KeyS, "s", 1);
    let saved: ChapterConfig = yaml_serde::from_str(
        &fs::read_to_string(ChapterConfig::file_path(&game.data().asset_root, 2))
            .expect("the editor wrote the chapter file"),
    )
    .expect("the saved chapter is valid YAML");
    assert_eq!(
        saved.enemy_slots.first().map(|slot| slot.base.clone()),
        Some(after)
    );
    assert!((saved.mood.ambient_level - level(&game)).abs() < 1e-5);

    // A playtest plays the room in the chapter it is shown in.
    command_presses(&mut game, KeyCode::KeyR, "r", 1);
    game.tap(KeyCode::Enter);
    game.wait_for_screen(GameScreen::Playing, 10.0);
    assert_eq!(game.session().room_id, 1);
    assert_eq!(game.session().chapter_id, 2);
}

#[test]
fn a_boss_room_is_shown_in_its_own_chapter() {
    let mut game = HeadlessGame::with_copied_data();
    game.press_menu(MenuAction::OpenEditor);
    // From the Hub, past the pool and Chapter 1's boss room, to Chapter 2's.
    let pool = game.data().pool().count();
    for _ in 0..pool + 2 {
        game.tap(KeyCode::PageDown);
    }
    game.run_seconds(0.2);
    let shown = game.app.world().resource::<lighting::ShownRoom>().0;
    assert_eq!(
        shown,
        Some(PlannedRoom {
            room_id: RoomConfig::boss_room_id(2),
            chapter_id: 2
        })
    );
    // Its chapter row stays put.
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::ArrowRight);
    game.run_seconds(0.2);
    let shown = game.app.world().resource::<lighting::ShownRoom>().0;
    assert_eq!(shown.map(|shown| shown.chapter_id), Some(2));
}

/// The room's Exit row gives it a door and takes it away; the door keeps to
/// the right wall, moved up and down from its own rows, and a door nobody
/// could walk up to is not saved.
#[test]
fn the_editor_gives_a_room_its_exit_and_refuses_one_out_of_reach() {
    let mut game = HeadlessGame::with_copied_data();
    game.press_menu(MenuAction::OpenEditor);
    game.tap(KeyCode::PageDown);
    let exit = |game: &HeadlessGame| game.data().rooms.get(&1).expect("room 1").exit;
    let original = exit(&game).expect("room 1 is left through a door");
    // Room, Chapter, Playable, Room width, Room height, Entrance, Exit.
    for _ in 0..6 {
        game.tap(KeyCode::ArrowDown);
    }
    game.tap(KeyCode::ArrowRight);
    assert_eq!(exit(&game), None, "taken away");
    game.tap(KeyCode::ArrowRight);
    let spawn_h = game.data().rooms.get(&1).expect("room 1").spawn().y_h;
    assert_eq!(
        exit(&game).map(|exit| exit.y_h),
        Some(spawn_h),
        "a new door opens on the floor the hero starts on"
    );

    // Up off its floor, the door is refused, and the file left as it was.
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .get_mut(&1)
        .expect("room 1")
        .exit
        .as_mut()
        .expect("the new door")
        .y_h = spawn_h + 3.0;
    let problem = game
        .data()
        .validate()
        .expect_err("out of reach")
        .to_string();
    assert!(problem.contains("room 1's exit"), "{problem}");
    command_presses(&mut game, KeyCode::KeyS, "s", 1);
    let path = RoomConfig::file_path(&game.data().asset_root, 1);
    let saved: RoomConfig = yaml_serde::from_str(&fs::read_to_string(path).expect("room 1's file"))
        .expect("valid YAML");
    assert_eq!(saved.exit, Some(original));
}
