use super::*;

#[test]
fn the_paper_chapter_replaces_shared_art_and_keeps_the_hero_and_solids() {
    let mut game = HeadlessGame::new();
    let room: RoomConfig = yaml_serde::from_str(
        "
room_id: 1
size: { width_h: 32, height_h: 13.5 }
player_spawn: { x_h: 3, y_h: 1 }
platforms:
  - { material: sci_fi_dark_rivets, rect_h: { x: 0, y: 0, width: 32, height: 1 } }
  - { material: sci_fi_dark_rivets, rect_h: { x: 16, y: 1, width: 5, height: 3 } }
props:
  - { prop: sci_fi_steel_crate, position_h: { x_h: 12, y_h: 1 } }
  - { prop: sci_fi_steel_block, position_h: { x_h: 13, y_h: 1 } }
  - { prop: sci_fi_framed_fan, position_h: { x_h: 23, y_h: 4 } }
enemy_spawns:
  - { slot: 1, position_h: { x_h: 28, y_h: 1 } }
bonus: { x_h: 30, y_h: 1 }
",
    )
    .expect("a shared room with a solid prop");
    let expected = PlatformSurface::of_room(&room, game.data());
    assert!(expected.len() > room.platforms.len(), "the crate is solid");
    game.app
        .world_mut()
        .resource_mut::<GameData>()
        .rooms
        .insert(1, room);
    game.app.insert_resource(StartRoom {
        room_id: 0,
        chapter_id: 6,
    });
    game.start_run();
    assert_eq!(game.session().chapter_id, 6);
    let world = game.app.world_mut();
    let actual = world
        .query::<&PlatformSurface>()
        .iter(world)
        .collect::<Vec<_>>();
    assert_eq!(actual.len(), expected.len());
    for surface in expected {
        assert!(
            actual.iter().any(|other| {
                (other.left - surface.left).abs() < f32::EPSILON
                    && (other.right - surface.right).abs() < f32::EPSILON
                    && (other.bottom - surface.bottom).abs() < f32::EPSILON
                    && (other.top - surface.top).abs() < f32::EPSILON
            }),
            "paper artwork keeps the shared platform and prop collision"
        );
    }
    let painted = world.resource::<ColorwayImages>();
    let server = world.resource::<AssetServer>();
    let paper = "paper".parse().expect("paper colorway");
    let floor = painted.texture(
        server,
        "surfaces/textures/sci_fi/dark_rivets.png",
        Some(&paper),
    );
    let prop = painted.texture(server, "props/sci_fi/steel_crate.png", Some(&paper));
    let details = [
        "surfaces/textures/paper/edge_top.png",
        "surfaces/textures/paper/edge_side.png",
        "surfaces/textures/paper/edge_bottom.png",
    ]
    .map(|path| server.load::<Image>(path));
    let sprites = world.query::<&Sprite>().iter(world).collect::<Vec<_>>();
    assert!(sprites.iter().any(|sprite| sprite.image == floor));
    assert!(sprites.iter().any(|sprite| sprite.image == prop));
    for detail in details {
        assert!(
            sprites.iter().any(|sprite| sprite.image == detail),
            "the exposed edges show the cut stack of card"
        );
    }
    let sheets = world.resource::<SpriteSheets>();
    let fan_id = "sci_fi_framed_fan"
        .parse::<crate::data::PropId>()
        .expect("fan prop");
    let original = sheets.0.get(&fan_id.sheet()).expect("original fan sheet");
    let layout =
        world
            .resource::<ColorwayImages>()
            .prop_layout(&fan_id, Some(&paper), &original.layout);
    assert_ne!(
        layout, original.layout,
        "paper rosettes use their high resolution atlas"
    );
    let atlas = world
        .resource::<Assets<TextureAtlasLayout>>()
        .get(&layout)
        .expect("paper fan atlas");
    assert_eq!(atlas.size, UVec2::new(1024, 256));
    let fan_image = world.resource::<ColorwayImages>().texture(
        world.resource::<AssetServer>(),
        "props/sci_fi/framed_fan.png",
        Some(&paper),
    );
    let fan_size = 32.0 / world.resource::<GameData>().props.px_per_h;
    let fans = world
        .query::<(&Sprite, &AnimatedSprite)>()
        .iter(world)
        .filter(|(sprite, _)| sprite.image == fan_image)
        .collect::<Vec<_>>();
    assert_eq!(fans.len(), 1);
    let (fan, animation) = fans.first().expect("one paper fan");
    assert_eq!(fan.custom_size, Some(Vec2::splat(fan_size) * H_WORLD_UNITS));
    assert_eq!(animation.frames, 4);
    let sheets = world.resource::<SpriteSheets>();
    let hero_images = sheets
        .0
        .iter()
        .filter(|(key, _)| key.starts_with("player_"))
        .map(|(_, sheet)| sheet.image.clone())
        .collect::<Vec<_>>();
    assert!(
        world
            .query_filtered::<&Sprite, With<PlayerBody>>()
            .iter(world)
            .all(|sprite| hero_images.contains(&sprite.image)),
        "the hero keeps its original colored sheets"
    );
    let before = world
        .query_filtered::<&Transform, With<PlayerBody>>()
        .single(world)
        .expect("one colored hero")
        .translation
        .x;
    let canopies = world
        .query::<(Entity, &Transform, &BackgroundParallax)>()
        .iter(world)
        .filter(|(_, _, background)| background.sway.is_some())
        .map(|(entity, transform, _)| (entity, transform.translation))
        .collect::<Vec<_>>();
    let scraps = world
        .query_filtered::<(Entity, &Transform), With<lighting::Speck>>()
        .iter(world)
        .map(|(entity, transform)| (entity, *transform))
        .collect::<Vec<_>>();
    assert!(!canopies.is_empty(), "the paper canopy is animated");
    let reflection = world
        .query_filtered::<&Transform, With<BackgroundParallax>>()
        .iter(world)
        .any(|transform| transform.scale.x < 0.0);
    assert!(
        reflection,
        "adjacent reflected tiles keep irregular tree edges joined"
    );
    assert!(!scraps.is_empty(), "paper scraps drift through the room");
    game.run_seconds(0.35);
    let world = game.app.world();
    assert!(
        canopies.iter().any(|(entity, before)| world
            .get::<Transform>(*entity)
            .is_some_and(|after| after.translation.distance(*before) > 0.01)),
        "scenery sways even while the player stands still"
    );
    assert!(
        scraps.iter().any(
            |(entity, before)| world.get::<Transform>(*entity).is_some_and(|after| after
                .translation
                .distance(before.translation)
                > 0.01
                && (after.scale.x - before.scale.x).abs() > 0.001)
        ),
        "falling scraps flutter and turn edge-on"
    );
    game.key(KeyCode::KeyD, ButtonState::Pressed);
    game.run_seconds(0.35);
    game.key(KeyCode::KeyD, ButtonState::Released);
    let world = game.app.world_mut();
    let after = world
        .query_filtered::<&Transform, With<PlayerBody>>()
        .single(world)
        .expect("the hero after walking")
        .translation
        .x;
    assert!(after > before, "the shared floor remains walkable");
}
