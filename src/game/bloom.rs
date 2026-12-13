//! The living ground belongs to one room. Its world-space mask is shared by
//! the parallax scenery, solid surfaces and enemies, so scrolling never moves a trail.

use super::*;
use crate::data::{ChapterBloom, RoomConfig};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat},
    shader::ShaderRef,
    sprite::Anchor,
    sprite_render::{
        AlphaMode2d, Material2d, Material2dPlugin, MaterialExtension2d, SpriteMaterial,
        SpriteMaterialPlugin,
    },
};

const CELLS_PER_H: f32 = 4.0;
const EDGE_H: f32 = 0.66;
const FLOWERS: usize = 5;

pub(super) struct BloomPlugin;

impl Plugin for BloomPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            Material2dPlugin::<BloomMaterial>::default(),
            SpriteMaterialPlugin::<EnemyPalette>::default(),
        ))
        .add_message::<BloomImpact>()
        .add_systems(
            Update,
            paint_enemies.run_if(any_with_component::<BloomRoom>),
        )
        .add_systems(
            PostUpdate,
            (grow, sway_plants)
                .run_if(in_state(GameScreen::Playing))
                .run_if(any_with_component::<BloomRoom>)
                .before(TransformSystems::Propagate),
        );
    }
}

/// A hit is reported only by Bloom chapters and carries the actual contact point.
#[derive(Message)]
pub(super) struct BloomImpact {
    pub(super) at: Vec2,
    pub(super) kind: BloomImpactKind,
}

pub(super) enum BloomImpactKind {
    Hit,
    Kill,
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(super) struct BloomMaterial {
    #[uniform(0)]
    cell_size: f32,
    #[uniform(0)]
    opacity: f32,
    #[uniform(0)]
    texture_scale: Vec2,
    #[uniform(0)]
    wind: Vec4,
    #[texture(1)]
    #[sampler(2)]
    alive: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    ash: Handle<Image>,
    #[texture(5)]
    #[sampler(6)]
    mask: Handle<Image>,
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct EnemyPalette {
    #[uniform(20)]
    cell_size: f32,
    #[texture(21)]
    #[sampler(22)]
    mask: Handle<Image>,
}

impl MaterialExtension2d for EnemyPalette {
    fn fragment_shader() -> Option<ShaderRef> {
        Some("shaders/bloom_enemy.wesl".into())
    }
}

fn paint_enemies(
    mut commands: Commands,
    rooms: Query<&BloomRoom>,
    enemies: Query<Entity, (With<EnemyBody>, Without<SpriteMaterial<EnemyPalette>>)>,
) {
    if let Ok(room) = rooms.single() {
        for enemy in &enemies {
            commands
                .entity(enemy)
                .insert(SpriteMaterial(room.enemy_palette.clone()));
        }
    }
}

impl BloomMaterial {
    pub(super) fn images_loaded(&self, images: &Assets<Image>) -> bool {
        [&self.mask, &self.alive, &self.ash]
            .into_iter()
            .all(|handle| images.contains(handle.id()))
    }
}

impl Material2d for BloomMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/bloom.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

#[derive(Clone)]
pub(super) struct BloomMask {
    image: Handle<Image>,
    cell_h: f32,
}

impl BloomMask {
    pub(super) fn scenery(&self, server: &AssetServer, path: &str, opacity: f32) -> BloomMaterial {
        let ash = path.strip_suffix(".png").unwrap_or(path);
        BloomMaterial {
            cell_size: self.cell_h * H_WORLD_UNITS,
            opacity,
            texture_scale: Vec2::ZERO,
            wind: Vec4::ZERO,
            alive: ui_style::load_pixel_art(server, path.to_owned()),
            ash: ui_style::load_pixel_art(server, format!("{ash}_ash.png")),
            mask: self.image.clone(),
        }
    }

    pub(super) fn tree(&self, server: &AssetServer) -> BloomMaterial {
        BloomMaterial {
            wind: Vec4::new(0.041, 0.013, 0.0, 0.0),
            ..self.scenery(server, "props/bloom/tree.png", 1.0)
        }
    }

    pub(super) fn surface(
        &self,
        server: &AssetServer,
        name: &str,
        opacity: f32,
        repeat_per_h: Vec2,
    ) -> BloomMaterial {
        BloomMaterial {
            cell_size: self.cell_h * H_WORLD_UNITS,
            opacity,
            texture_scale: repeat_per_h / H_WORLD_UNITS,
            wind: Vec4::ZERO,
            alive: room_art::load_texture(server, &format!("surfaces/bloom/{name}.png")),
            ash: room_art::load_texture(server, &format!("surfaces/bloom/{name}_ash.png")),
            mask: self.image.clone(),
        }
    }
}

#[derive(SystemParam)]
pub(super) struct BloomArt<'w> {
    pub(super) materials: ResMut<'w, Assets<BloomMaterial>>,
    enemy_palettes: ResMut<'w, Assets<EnemyPalette>>,
    images: ResMut<'w, Assets<Image>>,
}

impl BloomArt<'_> {
    pub(super) fn open(
        &mut self,
        commands: &mut Commands,
        room: &RoomConfig,
        config: ChapterBloom,
    ) -> BloomMask {
        let size_h = Vec2::new(room.size.width_h, room.size.height_h);
        let cell_h = (1.0 / CELLS_PER_H).max(size_h.max_element() / 1023.0);
        let size = (size_h / cell_h).ceil().as_uvec2() + UVec2::ONE;
        let mut state = BloomRoom {
            config,
            size,
            size_h,
            cell_h,
            cells: vec![0; (size.x * size.y) as usize],
            image: Handle::default(),
            enemy_palette: Handle::default(),
            previous_hero: Vec2::new(room.player_spawn.x_h, room.player_spawn.y_h + 0.5),
            spread: None,
            full: false,
        };
        state.stamp(state.previous_hero, config.trail_radius_h);
        let mut image = Image::new_fill(
            Extent3d {
                width: size.x,
                height: size.y,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &state.cells,
            TextureFormat::R8Unorm,
            RenderAssetUsages::default(),
        );
        image.sampler = ImageSampler::linear();
        state.image = self.images.add(image);
        state.enemy_palette = self.enemy_palettes.add(EnemyPalette {
            cell_size: cell_h * H_WORLD_UNITS,
            mask: state.image.clone(),
        });
        let mask = BloomMask {
            image: state.image.clone(),
            cell_h,
        };
        commands.spawn((state, RoomEntity));
        mask
    }
}

#[derive(Component)]
pub(super) struct BloomRoom {
    config: ChapterBloom,
    size: UVec2,
    size_h: Vec2,
    cell_h: f32,
    cells: Vec<u8>,
    image: Handle<Image>,
    enemy_palette: Handle<EnemyPalette>,
    previous_hero: Vec2,
    spread: Option<(Vec2, f32)>,
    full: bool,
}

impl BloomRoom {
    fn stamp(&mut self, at: Vec2, radius: f32) -> bool {
        let reach = Vec2::splat(radius + EDGE_H * 0.5);
        let low = ((at - reach) / self.cell_h).as_uvec2();
        let high = ((at + reach) / self.cell_h).as_uvec2().min(self.size - 1);
        let mut changed = false;
        for y in low.y..=high.y {
            for x in low.x..=high.x {
                let center = (UVec2::new(x, y).as_vec2() + 0.5) * self.cell_h;
                let coverage = (0.5 + (radius - center.distance(at)) / EDGE_H).clamp(0.0, 1.0);
                let level = u8::try_from((coverage * 255.0) as i32)
                    .expect("mask coverage fits in one byte");
                if let Some(cell) = self.cells.get_mut((y * self.size.x + x) as usize)
                    && level > *cell
                {
                    *cell = level;
                    changed = true;
                }
            }
        }
        changed
    }

    pub(super) fn alive_at(&self, at: Vec2) -> bool {
        let p = (at / self.cell_h).as_uvec2().min(self.size - 1);
        self.cells
            .get((p.y * self.size.x + p.x) as usize)
            .is_some_and(|level| *level >= 128)
    }

    #[cfg(test)]
    pub(super) fn is_full(&self) -> bool {
        self.full && self.cells.iter().all(|cell| *cell == 255)
    }
}

/// At rest the plants are ordinary sprites with no growth update.
#[derive(Component)]
pub(super) struct Sprouting {
    mature: Vec2,
    age: f32,
}

#[derive(Component)]
struct WindPlant {
    phase: f32,
    strength: f32,
}

fn sway_plants(clock: Res<Time<Virtual>>, mut plants: Query<(&mut Transform, &WindPlant)>) {
    if clock.is_paused() {
        return;
    }
    let t = clock.elapsed_secs();
    for (mut transform, plant) in &mut plants {
        let gust = (t * 1.8 - transform.translation.x / (4.0 * H_WORLD_UNITS)).sin();
        let flutter = (t * 3.3 + plant.phase).sin();
        transform.rotation = Quat::from_rotation_z(plant.strength * (gust + 0.24 * flutter));
    }
}

#[derive(Component)]
struct PetalBurst {
    velocity: Vec2,
    age: f32,
}

pub(super) fn plant(server: &AssetServer, seed: u32) -> Sprite {
    let path = if seed % 9 < 4 {
        format!("props/bloom/flower_{}.png", seed as usize / 9 % FLOWERS)
    } else {
        "props/bloom/grass.png".to_owned()
    };
    Sprite::from_image(server.load(path))
}

pub(super) fn sow(
    commands: &mut Commands,
    server: &AssetServer,
    room_id: u16,
    from: Vec2,
    to: Vec2,
    z: f32,
) {
    let length = from.distance(to);
    let direction = (to - from).normalize_or_zero();
    let mut along = 0.14;
    while along < length - 0.08 {
        let at = from + direction * along;
        let position = (at * 64.0).as_uvec2();
        let seed =
            hash(position.x ^ position.y.rotate_left(12) ^ u32::from(room_id).rotate_left(23));
        let height = (0.17 + (seed % 19) as f32 * 0.01) * H_WORLD_UNITS;
        commands.spawn((
            plant(server, seed),
            Anchor::BOTTOM_CENTER,
            Transform::from_translation((at * H_WORLD_UNITS).extend(z)),
            Visibility::Hidden,
            Sprouting {
                mature: Vec2::new(height * 0.75, height),
                age: 0.0,
            },
            WindPlant {
                phase: (seed % 89) as f32 * 0.07,
                strength: 0.07 + (seed % 9) as f32 * 0.008,
            },
            RoomEntity,
        ));
        along += 0.20 + (seed % 34) as f32 * 0.01;
    }
}

fn hash(mut seed: u32) -> u32 {
    seed = (seed ^ (seed >> 16)).wrapping_mul(0x7feb_352d);
    seed = (seed ^ (seed >> 15)).wrapping_mul(0x846c_a68b);
    seed ^ (seed >> 16)
}

type Plants<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Transform,
        &'static mut Sprite,
        &'static mut Visibility,
        &'static mut Sprouting,
    ),
    Without<PetalBurst>,
>;
type Bursts<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Transform,
        &'static mut Sprite,
        &'static mut PetalBurst,
    ),
    (Without<Sprouting>, Without<PlayerBody>),
>;

#[derive(SystemParam)]
struct Growth<'w, 's> {
    images: ResMut<'w, Assets<Image>>,
    server: Res<'w, AssetServer>,
    plants: Plants<'w, 's>,
    bursts: Bursts<'w, 's>,
    impacts: MessageReader<'w, 's, BloomImpact>,
}

fn grow(
    mut commands: Commands,
    clock: Res<Time<Virtual>>,
    real: Res<Time<Real>>,
    session: Res<RunSession>,
    mut rooms: Query<&mut BloomRoom>,
    hero: Query<&Transform, With<PlayerBody>>,
    mut art: Growth,
) {
    let (Ok(mut room), Ok(hero)) = (rooms.single_mut(), hero.single()) else {
        return;
    };
    // A room shot holds the opening state with the virtual clock paused.
    if clock.is_paused() {
        return;
    }
    let at = hero.translation.truncate() / H_WORLD_UNITS;
    let dt = clock.delta_secs();
    let mut changed = false;
    if !room.full && at != room.previous_hero {
        let from = room.previous_hero;
        let radius = room.config.trail_radius_h;
        let steps = ((at.distance(from) / (radius * 0.5).max(room.cell_h)).ceil() as i32).max(1);
        for step in 1..=steps {
            changed |= room.stamp(from.lerp(at, step as f32 / steps as f32), radius);
        }
        room.previous_hero = at;
    }
    for hit in art.impacts.read() {
        if matches!(hit.kind, BloomImpactKind::Kill) && !room.full {
            let radius = room.config.kill_radius_h;
            changed |= room.stamp(hit.at / H_WORLD_UNITS, radius);
        }
        if matches!(hit.kind, BloomImpactKind::Hit) {
            for index in 0..5 {
                let mut sprite =
                    Sprite::from_image(art.server.load(format!("props/bloom/flower_{index}.png")));
                sprite.custom_size = Some(Vec2::new(0.14, 0.19) * H_WORLD_UNITS);
                commands.spawn((
                    sprite,
                    Transform::from_translation(hit.at.extend(5.1)),
                    lighting::Unlit,
                    PetalBurst {
                        velocity: Vec2::new(index as f32 - 2.0, 2.1 + (index % 2) as f32)
                            * H_WORLD_UNITS,
                        age: 0.0,
                    },
                    RoomEntity,
                ));
            }
        }
    }
    if session.room_cleared && !room.full {
        let (origin, elapsed) = room.spread.get_or_insert((at, 0.0));
        *elapsed += real.delta_secs();
        let (origin, elapsed) = (*origin, *elapsed);
        let progress = elapsed / room.config.clear_spread_s;
        if progress >= 1.0 {
            room.cells.fill(255);
            room.full = true;
            changed = true;
        } else {
            let offset = origin.max(room.size_h - origin);
            changed |= room.stamp(origin, (offset.length() + EDGE_H) * progress);
        }
    }
    if changed && let Some(mut image) = art.images.get_mut(&room.image) {
        image
            .data
            .as_mut()
            .expect("the mask is writable")
            .copy_from_slice(&room.cells);
    }
    for (entity, transform, mut sprite, mut visibility, mut plant) in &mut art.plants {
        if plant.age == 0.0 && !room.alive_at(transform.translation.truncate() / H_WORLD_UNITS) {
            continue;
        }
        plant.age += dt;
        let growth = (plant.age / room.config.growth_s * 5.0)
            .ceil()
            .clamp(1.0, 5.0)
            / 5.0;
        sprite.custom_size = Some(plant.mature * Vec2::new(0.65 + 0.35 * growth, growth));
        *visibility = Visibility::Inherited;
        if growth >= 1.0 {
            commands.entity(entity).remove::<Sprouting>();
        }
    }
    for (entity, mut transform, mut sprite, mut burst) in &mut art.bursts {
        burst.age += dt;
        if burst.age >= 0.44 {
            commands.entity(entity).despawn();
        } else {
            transform.translation += (burst.velocity * dt).extend(0.0);
            burst.velocity.y -= dt * 13.0 * H_WORLD_UNITS;
            sprite.color.set_alpha(((0.44 - burst.age) * 8.0).min(1.0));
        }
    }
}
