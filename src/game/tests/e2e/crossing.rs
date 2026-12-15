use super::*;
use crate::game::{
    collision::PlatformSurface,
    crossing::{ChapterTitle, Iris},
    drift::Smoke,
    interface::HealthBarFrame,
    motes::Mote,
    shaders::CityLightsMaterial,
    skyline::{CrossedSkyline, SkylineTile},
};
use bevy::ecs::query::QueryFilter;
use std::collections::BTreeSet;

/// A room is left as smoke, in the dark, rather than through a door or with
/// the camera sliding across: once its way on is open (here, the Hub's bonus
/// chosen), the room carries the hero on by itself. They come apart where they stand as the dark closes in
/// on them; the next room is stood up in the dark while the smoke drifts over
/// it to the spawn; and the light opens back out from the hero as they form.
/// The camera never travels.
#[test]
fn the_hero_crosses_the_dark_as_smoke_and_the_light_opens_out_from_them() {
    let mut game = HeadlessGame::new();
    game.begin_run();
    game.choose_opening_bonus();
    assert!(game.session().way_open);
    assert_eq!(game.iris_radius(), None, "the room stands in its own light");

    // Nothing is pressed: the room carries the player on by itself.
    game.wait_for_screen(GameScreen::Transitioning, 5.0);
    assert_eq!(game.session().room_id, 0, "from the room they stand in");
    let stood_at = game.player_at();
    game.run_seconds(0.1);
    let closing = game.iris_radius().expect("the dark closes in");
    assert_eq!(
        game.player_clip(),
        "player_dissolve",
        "the hero comes apart"
    );
    assert_eq!(game.player_at(), stood_at, "where they stand");
    assert!(game.motes() > 0, "shedding specks of smoke");
    game.run_seconds(0.2);
    let closer = game.iris_radius().expect("the dark closes in");
    assert!(closer < closing, "on them, from {closing} to {closer}");

    game.wait_for_screen(GameScreen::Crossing, 3.0);
    assert_eq!(
        game.iris_radius(),
        Some(0.0),
        "the screen is dark but for the smoke"
    );
    let first = game
        .session()
        .room_order
        .get(1)
        .expect("the run orders its rooms")
        .room_id;
    assert_eq!(
        game.session().room_id,
        first,
        "the next room stands in the dark"
    );
    let room = game
        .data()
        .rooms
        .get(&first)
        .expect("the room is in the data")
        .with_doorways(&game.data().props);
    let gates = usize::from(room.entrance_h().is_some()) + usize::from(room.exit_h().is_some());
    assert_eq!(
        game.platform_colliders(),
        PlatformSurface::of_room(&room, game.data()).len() + gates,
        "and only it: a platform of the room left would stand in this one as \
         an invisible wall"
    );
    assert_eq!(game.players(), 1, "its player has yet to form");
    assert_eq!(game.player_opacity(), 0.0);
    let smoke_from = game.smoke_at().expect("the smoke drifts over the dark");
    let camera = game.camera_center();
    game.run_seconds(0.2);
    let smoke_on = game.smoke_at().expect("the smoke drifts over the dark");
    assert_ne!(smoke_from, smoke_on, "towards the spawn");
    assert_eq!(game.camera_center(), camera, "the camera does not travel");
    assert_eq!(
        game.hud_shown(),
        Visibility::Visible,
        "crossing into the next room is still being in the run, so the HUD \
         stays up"
    );

    game.wait_for_screen(GameScreen::RoomIntro, 3.0);
    game.run_seconds(0.1);
    assert_eq!(game.smoke_at(), None, "the smoke has landed");
    assert_eq!(
        game.player_clip(),
        "player_materialize",
        "the hero forms out of it"
    );
    assert!(game.player_opacity() > 0.0);
    let opening = game.iris_radius().expect("the light opens out");
    game.run_seconds(0.3);
    let wider = game.iris_radius().expect("the light opens out");
    assert!(wider > opening, "from the hero, from {opening} to {wider}");

    game.wait_for_screen(GameScreen::Playing, 5.0);
    assert_eq!(game.iris_radius(), None, "and the dark is gone");
    assert_eq!(game.players(), 1, "with the hero standing in the room");
}

impl HeadlessGame {
    fn camera_center(&mut self) -> Vec2 {
        let world = self.app.world_mut();
        world
            .query_filtered::<&Transform, With<RoomCamera>>()
            .single(world)
            .expect("the game draws through one camera")
            .translation
            .truncate()
    }

    /// How many platforms the player can walk into, drawn or not.
    fn platform_colliders(&mut self) -> usize {
        let world = self.app.world_mut();
        world
            .query_filtered::<Entity, With<PlatformSurface>>()
            .iter(world)
            .count()
    }

    fn hud_shown(&mut self) -> Visibility {
        let world = self.app.world_mut();
        *world
            .query_filtered::<&Visibility, With<HealthBarFrame>>()
            .single(world)
            .expect("the run draws one health bar")
    }

    /// How visible the player is, from 0 before they have formed to 1 once
    /// they are standing in the room.
    fn player_opacity(&mut self) -> f32 {
        let world = self.app.world_mut();
        world
            .query_filtered::<&Sprite, With<PlayerBody>>()
            .single(world)
            .expect("a room holds one player")
            .color
            .alpha()
    }

    /// The clip the player is drawn from.
    fn player_clip(&mut self) -> String {
        let world = self.app.world_mut();
        world
            .query_filtered::<&AnimatedSprite, With<PlayerBody>>()
            .single(world)
            .expect("a room holds one player")
            .sheet
            .clone()
    }

    /// Where the smoke carrying the hero is, if it is on its way.
    fn smoke_at(&mut self) -> Option<Vec2> {
        let world = self.app.world_mut();
        world
            .query_filtered::<&Transform, With<Smoke>>()
            .iter(world)
            .next()
            .map(|transform| transform.translation.truncate())
    }

    fn player_at(&mut self) -> Vec2 {
        let world = self.app.world_mut();
        world
            .query_filtered::<&Transform, With<PlayerBody>>()
            .single(world)
            .expect("a room holds one player")
            .translation
            .truncate()
    }

    fn motes(&mut self) -> usize {
        let world = self.app.world_mut();
        world.query::<&Mote>().iter(world).count()
    }

    /// How far the hole of light in the dark between two rooms is open, if
    /// the dark stands at all.
    fn iris_radius(&mut self) -> Option<f32> {
        let world = self.app.world_mut();
        world
            .query::<&Iris>()
            .iter(world)
            .next()
            .map(|iris| iris.radius)
    }

    fn players(&mut self) -> usize {
        let world = self.app.world_mut();
        world
            .query_filtered::<Entity, With<PlayerBody>>()
            .iter(world)
            .count()
    }
}

/// Into a new chapter the smoke crosses the city instead of the dark: the
/// dark opens out from it onto the skyline, the chapter's title stands over
/// it, and the dark closes back on it before the new room opens.
#[test]
fn a_new_chapter_is_crossed_into_over_the_city_under_its_title() {
    for chapter_id in 1..=3 {
        let mut game = HeadlessGame::new();
        let boss = RoomConfig::boss_room_id(chapter_id);
        game.app.insert_resource(StartRoom::new(boss));
        game.begin_run();
        assert_eq!(game.session().room_id, boss);
        game.defeat_enemies();
        game.take_bonus();
        game.choose_bonus(0);
        game.wait_for_screen(GameScreen::Crossing, 10.0);
        assert_eq!(
            game.session()
                .room_order
                .get(2)
                .map(|planned| planned.room_id),
            Some(game.session().room_id),
            "into the next chapter’s first drawn room"
        );
        assert_eq!(game.session().chapter_id, chapter_id + 1);
        let crossing_s = game
            .app
            .world()
            .resource::<PhaseTimer>()
            .0
            .duration()
            .as_secs_f32();
        game.run_seconds(crossing_s / 2.0);
        assert_eq!(game.screen(), GameScreen::Crossing);
        assert_eq!(
            game.app.world().resource::<SkylineVeil>().0,
            1.0,
            "the city stands over the new room"
        );
        assert!(
            game.iris_radius().is_some_and(|radius| radius > 1.0e3),
            "with the dark opened out onto it"
        );
        assert!(game.smoke_at().is_some(), "the smoke streaking over it");
        assert_eq!(
            game.chapter_title(),
            Some(String::from(match chapter_id {
                1 => "CHAPTER TWO",
                2 => "CHAPTER THREE",
                _ => "CHAPTER FOUR",
            })),
            "under the chapter's title"
        );

        game.wait_for_screen(GameScreen::RoomIntro, 5.0);
        assert!(
            game.iris_radius()
                .is_some_and(|radius| radius < H_WORLD_UNITS),
            "the dark closed back on it, and opens out from the hero"
        );
        assert_eq!(
            game.app.world().resource::<SkylineVeil>().0,
            0.0,
            "and the city is gone"
        );
        assert_eq!(game.chapter_title(), None, "with the title");
        game.wait_for_screen(GameScreen::Playing, 10.0);
        assert_eq!(game.iris_radius(), None);
    }
}

impl HeadlessGame {
    /// The chapter's title standing over the city, while one does.
    fn chapter_title(&mut self) -> Option<String> {
        let world = self.app.world_mut();
        let children = world
            .query_filtered::<&Children, With<ChapterTitle>>()
            .iter(world)
            .next()?
            .to_vec();
        children
            .first()
            .and_then(|child| world.get::<Text>(*child))
            .map(|text| text.0.clone())
    }
}

/// The city crossed into a new chapter is that chapter's own, in its haze,
/// and it is gone with the crossing; the menus' city stays as it was laid.
#[test]
fn a_crossing_shows_the_skyline_of_the_chapter_being_entered() {
    for chapter_id in 2..=3 {
        let mut game = HeadlessGame::new();
        let menus = game.city::<Without<CrossedSkyline>>();
        assert_eq!(
            menus,
            game.city_of(game.data().gameplay.effects.skyline.chapter),
            "the menus stand over the configured chapter"
        );
        game.cross_into(chapter_id);
        let entered = game.city_of(chapter_id);
        assert_ne!(entered, menus);
        assert_eq!(game.city::<With<CrossedSkyline>>(), entered);
        assert_eq!(
            game.city_shown::<With<CrossedSkyline>>(),
            [Visibility::Visible]
        );
        assert_eq!(
            game.city_shown::<Without<CrossedSkyline>>(),
            [Visibility::Hidden],
            "the menus' city does not stand in its way"
        );

        game.wait_for_screen(GameScreen::RoomIntro, 5.0);
        assert!(game.city_shown::<With<CrossedSkyline>>().is_empty());
        assert_eq!(game.city::<Without<CrossedSkyline>>(), menus);
    }
}

/// A chapter whose look is a plain color is entered over that color alone.
#[test]
fn a_crossing_into_a_chapter_with_a_plain_sky_shows_its_color() {
    let mut game = HeadlessGame::new();
    let color = "#336699";
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .chapters
        .get_mut(&2)
        .expect("chapter 2 is made")
        .look
        .background_profiles = vec![color.parse().expect("a color is a backdrop")];
    game.cross_into(2);
    assert!(game.city::<With<CrossedSkyline>>().is_empty());
    let sky = LinearRgba::from(Srgba::hex(color).expect("a color")).to_vec4();
    let world = game.app.world_mut();
    let drawn = world
        .query_filtered::<(&MeshMaterial2d<CityLightsMaterial>, &ChildOf), With<SkylineTile>>()
        .iter(world)
        .filter(|(_, root)| world.get::<CrossedSkyline>(root.parent()).is_some())
        .filter_map(|(material, _)| {
            world
                .resource::<Assets<CityLightsMaterial>>()
                .get(&material.0)
        })
        .any(|material| material.settings.tint.abs_diff_eq(sky, 1e-4));
    assert!(drawn, "the plain sky stands over the room");
}

/// A city's layers: each one's image, and the haze over it in thousandths.
type City = BTreeSet<(String, [i32; 4])>;

fn thousandths(haze: Vec4) -> [i32; 4] {
    haze.to_array()
        .map(|channel| (channel * 1000.0).round() as i32)
}

impl HeadlessGame {
    /// Clears the boss room before `chapter_id` and runs on to the middle of
    /// the crossing into it.
    fn cross_into(&mut self, chapter_id: u8) {
        self.app
            .insert_resource(StartRoom::new(RoomConfig::boss_room_id(chapter_id - 1)));
        self.begin_run();
        self.defeat_enemies();
        self.take_bonus();
        self.choose_bonus(0);
        self.wait_for_screen(GameScreen::Crossing, 10.0);
        self.run_seconds(1.0);
        assert_eq!(self.screen(), GameScreen::Crossing);
        assert_eq!(self.session().chapter_id, chapter_id);
    }

    /// What the skyline `F` picks out is laid from.
    fn city<F: QueryFilter>(&mut self) -> City {
        let world = self.app.world_mut();
        let tiles = world
            .query_filtered::<&Children, (With<Skyline>, F)>()
            .iter(world)
            .flat_map(|children| children.iter())
            .collect::<Vec<_>>();
        let materials = world.resource::<Assets<CityLightsMaterial>>();
        tiles
            .into_iter()
            .filter_map(|tile| world.get::<MeshMaterial2d<CityLightsMaterial>>(tile))
            .filter_map(|material| materials.get(&material.0))
            .filter_map(|material| {
                let image = material.layer.path()?.to_string();
                Some((image, thousandths(material.settings.haze)))
            })
            .collect()
    }

    /// What a chapter's skyline should be laid from, going by its data.
    fn city_of(&self, chapter_id: u8) -> City {
        let data = self.data();
        let chapter = data.chapter(chapter_id);
        let mood = &chapter.mood;
        let mut layers = Vec::new();
        for backdrop in &chapter.look.background_profiles {
            if let crate::data::Backdrop::Profile(name) = backdrop {
                let profile = data
                    .backgrounds
                    .profiles
                    .get(name)
                    .expect("a known profile");
                layers.push((profile.backdrop.to_string(), 0.0));
                layers.extend(
                    profile
                        .layers
                        .iter()
                        .map(|layer| (layer.asset.to_string(), layer.parallax)),
                );
            }
        }
        let nearest = layers.iter().map(|layer| layer.1).fold(0.0, f32::max);
        layers
            .into_iter()
            .map(|(image, parallax)| {
                let thickness =
                    mood.haze_far + (mood.haze_near - mood.haze_far) * parallax / nearest;
                let haze = LinearRgba::from(Color::from(mood.haze).with_alpha(thickness));
                (image, thousandths(haze.to_vec4()))
            })
            .collect()
    }

    fn city_shown<F: QueryFilter>(&mut self) -> Vec<Visibility> {
        let world = self.app.world_mut();
        world
            .query_filtered::<&Visibility, (With<Skyline>, F)>()
            .iter(world)
            .copied()
            .collect()
    }
}

/// The menus stand over Chapter 1's city until a game saved has cleared
/// rooms enough of a later chapter; then over one of those, drawn as the
/// game opens.
#[test]
fn the_menus_stand_over_a_later_chapter_once_rooms_of_it_are_cleared() {
    use bevy::ecs::system::RunSystemOnce;
    let mut game = HeadlessGame::new();
    let first = game.data().gameplay.effects.skyline.chapter;
    let needed = game.data().gameplay.effects.skyline.rooms_to_show;
    assert_eq!(game.city::<Without<CrossedSkyline>>(), game.city_of(first));
    for (cleared, shown) in [(needed - 1, first), (needed, 3)] {
        let world = game.app.world_mut();
        let laid = world
            .query_filtered::<Entity, (With<Skyline>, Without<CrossedSkyline>)>()
            .iter(world)
            .collect::<Vec<_>>();
        for root in laid {
            world.entity_mut(root).despawn();
        }
        let mut save = world.resource_mut::<PlayerSave>();
        save.start_over_in(1);
        save.slot_mut().rooms_cleared.insert(3, cleared);
        world
            .run_system_once(skyline::spawn_the_skyline)
            .expect("the skyline is laid");
        let chapter = game
            .app
            .world()
            .resource::<skyline::MenusChapter>()
            .id(game.data());
        assert_eq!(chapter, shown, "{cleared} rooms of chapter 3 cleared");
        assert_eq!(game.city::<Without<CrossedSkyline>>(), game.city_of(shown));
    }
}
