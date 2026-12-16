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
/// How long ground that has just woken stays fresh: its colour runs in and
/// its glow fades over this long.
const FRESH_S: f32 = 1.0;
/// The art of the ground and its plants, in pixels to the H.
const ART_PX_PER_H: f32 = 32.0;
/// The plants' sheets (`art/bloom/plants.py`): a row per plant, a column per
/// stage from dead to alive.
const STAGES: u32 = 6;
const STANDING_PX: UVec2 = UVec2::new(24, 32);
const HANGING_PX: UVec2 = UVec2::new(16, 48);
const PETAL_PX: UVec2 = UVec2::new(5, 5);
/// The rows of the sheets, and how often each is planted out of the total.
const STANDING: [(Plant, u32); 10] = [
    (Plant::Grass, 22),
    (Plant::Flower(PINK_WHITE), 10),
    (Plant::Flower(PINK), 10),
    (Plant::Flower(LILAC), 7),
    (Plant::Flower(CREAM), 7),
    (Plant::Leaves, 9),
    (Plant::Grass, 16),
    (Plant::Flower(LILAC), 7),
    (Plant::Leaves, 8),
    (Plant::Stone, 2),
];
const HANGING: [(Plant, u32); 6] = [
    (Plant::Flower(LILAC), 12),
    (Plant::Leaves, 8),
    (Plant::Flower(PINK_WHITE), 7),
    (Plant::Leaves, 6),
    (Plant::Flower(LILAC), 9),
    (Plant::Stone, 2),
];
const PINK_WHITE: [u8; 3] = [246, 236, 240];
const PINK: [u8; 3] = [240, 196, 210];
const LILAC: [u8; 3] = [214, 198, 240];
const CREAM: [u8; 3] = [244, 236, 204];
/// Petals let go at once, at most: past this a flower keeps its own.
const PETALS_AT_MOST: usize = 140;
/// How the ground's pieces are drawn by `shaders/bloom.wesl`.
const KIND_SCENERY: f32 = 0.0;
const KIND_GROUND: f32 = 1.0;
const KIND_TURF: f32 = 2.0;
const KIND_SKY: f32 = 3.0;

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
            (
                preview.run_if(resource_exists::<BloomPreview>),
                (grow, sway_plants, drift_petals).run_if(in_state(GameScreen::Playing)),
                wake_the_sky,
            )
                .chain()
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

/// For a picture of a room: wake it as far as a clear spreading from the
/// hero gets in this share of its time, all at once.
#[derive(Resource, Clone, Copy)]
pub(crate) struct BloomPreview {
    pub(crate) share: f32,
    pub(crate) done: bool,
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
    /// x: what is drawn (`KIND_*`), y: the share of the texture's height
    /// shown, from its top, z: world units to one art pixel.
    #[uniform(0)]
    effect: Vec4,
    /// For the sky: where the clear spreads from, how far it has reached
    /// and how wide its fresh band is, in world units; a negative reach
    /// while it has not started.
    #[uniform(0)]
    spread: Vec4,
    /// For a layer of the backdrop playing frames, as `LayerFrames` lays
    /// them; how many one stride takes is `effect.w`.
    #[uniform(0)]
    frames: Vec4,
    #[uniform(0)]
    region: Vec4,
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
        "shaders/bloom.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// A layer of the backdrop: it wakes with the clear alone, not the trail.
#[derive(Component)]
pub(super) struct BloomSky;

/// What the room's art needs to draw the garden.
#[derive(Clone)]
pub(super) struct BloomMask {
    image: Handle<Image>,
    cell_h: f32,
    standing: Handle<TextureAtlasLayout>,
    hanging: Handle<TextureAtlasLayout>,
}

impl BloomMask {
    fn material(&self, alive: Handle<Image>, ash: Handle<Image>, opacity: f32) -> BloomMaterial {
        BloomMaterial {
            cell_size: self.cell_h * H_WORLD_UNITS,
            opacity,
            texture_scale: Vec2::ZERO,
            wind: Vec4::ZERO,
            effect: Vec4::new(KIND_SCENERY, 1.0, H_WORLD_UNITS / ART_PX_PER_H, 0.0),
            spread: Vec4::new(0.0, 0.0, -1.0, 1.0),
            frames: Vec4::ZERO,
            region: Vec4::new(0.0, 0.0, 1.0, 1.0),
            alive,
            ash,
            mask: self.image.clone(),
        }
    }

    pub(super) fn scenery(&self, server: &AssetServer, path: &str, opacity: f32) -> BloomMaterial {
        let ash = path.strip_suffix(".png").unwrap_or(path);
        self.material(
            ui_style::load_pixel_art(server, path.to_owned()),
            ui_style::load_pixel_art(server, format!("{ash}_ash.png")),
            opacity,
        )
    }

    /// A layer of the backdrop, `px_per_h` of its pixels to the H, playing
    /// its frames if it has any; its ash image is laid out as its alive one.
    pub(super) fn sky(
        &self,
        server: &AssetServer,
        path: &str,
        opacity: f32,
        px_per_h: f32,
        frames: Option<LayerFrames>,
    ) -> BloomMaterial {
        let mut material = self.scenery(server, path, opacity);
        material.effect = Vec4::new(KIND_SKY, 1.0, H_WORLD_UNITS / px_per_h, 0.0);
        if let Some(played) = frames {
            material.effect.w = played.stride_frames;
            material.frames = played.frames;
            material.region = played.region;
        }
        material
    }

    pub(super) fn tree(&self, server: &AssetServer) -> BloomMaterial {
        BloomMaterial {
            wind: Vec4::new(0.03, 0.01, 0.0, 0.0),
            ..self.scenery(server, "props/bloom/tree.png", 1.0)
        }
    }

    /// One of the ground's surfaces (`surfaces/bloom/`), repeated every
    /// `period_h` along the axes it is given on and stretched across the
    /// others; `shown` of its height from the top where it is cut short.
    pub(super) fn surface(
        &self,
        server: &AssetServer,
        name: &str,
        opacity: f32,
        period_h: Vec2,
        shown: f32,
    ) -> BloomMaterial {
        let repeat = Vec2::new(
            if period_h.x > 0.0 {
                1.0 / period_h.x
            } else {
                0.0
            },
            if period_h.y > 0.0 {
                1.0 / period_h.y
            } else {
                0.0
            },
        );
        let mut material = self.material(
            room_art::load_texture(server, &format!("surfaces/bloom/{name}.png")),
            room_art::load_texture(server, &format!("surfaces/bloom/{name}_ash.png")),
            opacity,
        );
        material.texture_scale = repeat / H_WORLD_UNITS;
        let kind = if name == "top" {
            KIND_TURF
        } else {
            KIND_GROUND
        };
        material.effect.x = kind;
        material.effect.y = shown;
        material
    }
}

#[derive(SystemParam)]
pub(super) struct BloomArt<'w> {
    pub(super) materials: ResMut<'w, Assets<BloomMaterial>>,
    enemy_palettes: ResMut<'w, Assets<EnemyPalette>>,
    images: ResMut<'w, Assets<Image>>,
    layouts: ResMut<'w, Assets<TextureAtlasLayout>>,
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
        let count = (size.x * size.y) as usize;
        let mut state = BloomRoom {
            config,
            size,
            size_h,
            cell_h,
            cells: vec![0; count],
            fresh: vec![0; count],
            freshening: Vec::new(),
            fading: 0.0,
            image: Handle::default(),
            enemy_palette: Handle::default(),
            previous_hero: Vec2::new(room.spawn().x_h, room.spawn().y_h + 0.5),
            spread: None,
            forced: false,
            full: false,
            petals: 0,
            petal_layout: self
                .layouts
                .add(TextureAtlasLayout::from_grid(PETAL_PX, 4, 1, None, None)),
        };
        state.stamp(state.previous_hero, config.trail_radius_h);
        let mut image = Image::new_fill(
            Extent3d {
                width: size.x,
                height: size.y,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &[0, 0],
            TextureFormat::Rg8Unorm,
            RenderAssetUsages::default(),
        );
        image.sampler = ImageSampler::linear();
        state.write(&mut image);
        state.image = self.images.add(image);
        state.enemy_palette = self.enemy_palettes.add(EnemyPalette {
            cell_size: cell_h * H_WORLD_UNITS,
            mask: state.image.clone(),
        });
        let mut layout = |cell: UVec2, rows: usize| {
            self.layouts.add(TextureAtlasLayout::from_grid(
                cell,
                STAGES,
                rows as u32,
                None,
                None,
            ))
        };
        let mask = BloomMask {
            image: state.image.clone(),
            cell_h,
            standing: layout(STANDING_PX, STANDING.len()),
            hanging: layout(HANGING_PX, HANGING.len()),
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
    /// How much of each cell is alive, 0 to 255.
    cells: Vec<u8>,
    /// How recently each cell woke: 255 as it does, down to 0 over `FRESH_S`.
    fresh: Vec<u8>,
    /// The cells still fresh, by index.
    freshening: Vec<u32>,
    /// Freshness owed to the cells, short of a whole step.
    fading: f32,
    image: Handle<Image>,
    enemy_palette: Handle<EnemyPalette>,
    previous_hero: Vec2,
    /// Where the clear spreads from, and for how long it has.
    spread: Option<(Vec2, f32)>,
    /// The clear spreads without the room being cleared, for a picture.
    forced: bool,
    full: bool,
    /// Petals in the air.
    petals: usize,
    petal_layout: Handle<TextureAtlasLayout>,
}

impl BloomRoom {
    fn stamp(&mut self, at: Vec2, radius: f32) -> bool {
        let reach = Vec2::splat(radius + EDGE_H * 0.5);
        let low = ((at - reach) / self.cell_h).max(Vec2::ZERO).as_uvec2();
        let high = ((at + reach) / self.cell_h).as_uvec2().min(self.size - 1);
        let mut changed = false;
        for y in low.y..=high.y {
            for x in low.x..=high.x {
                let center = (UVec2::new(x, y).as_vec2() + 0.5) * self.cell_h;
                let coverage = (0.5 + (radius - center.distance(at)) / EDGE_H).clamp(0.0, 1.0);
                let level = u8::try_from((coverage * 255.0) as i32)
                    .expect("mask coverage fits in one byte");
                let index = (y * self.size.x + x) as usize;
                if let Some(cell) = self.cells.get_mut(index)
                    && level > *cell
                {
                    if *cell == 0
                        && let Some(fresh) = self.fresh.get_mut(index)
                    {
                        *fresh = 255;
                        self.freshening.push(index as u32);
                    }
                    *cell = level;
                    changed = true;
                }
            }
        }
        changed
    }

    /// Brings every cell alive at once, those that were not fresh.
    fn fill(&mut self) {
        for (index, (cell, fresh)) in self.cells.iter_mut().zip(&mut self.fresh).enumerate() {
            if *cell == 0 {
                *fresh = 255;
                self.freshening.push(index as u32);
            }
            *cell = 255;
        }
    }

    /// Lets the fresh cells age by `dt`; whether any changed.
    fn age(&mut self, dt: f32) -> bool {
        if self.freshening.is_empty() {
            return false;
        }
        self.fading += dt * 255.0 / FRESH_S;
        let step = u8::try_from(self.fading.floor().min(255.0) as i32).unwrap_or(u8::MAX);
        if step == 0 {
            return false;
        }
        self.fading -= f32::from(step);
        let fresh = &mut self.fresh;
        self.freshening.retain(|&index| {
            let Some(cell) = fresh.get_mut(index as usize) else {
                return false;
            };
            *cell = cell.saturating_sub(step);
            *cell > 0
        });
        true
    }

    fn write(&self, image: &mut Image) {
        let data = image.data.get_or_insert_with(Vec::new);
        data.clear();
        data.extend(
            self.cells
                .iter()
                .zip(&self.fresh)
                .flat_map(|(&life, &fresh)| [life, fresh]),
        );
    }

    /// Spreads the clear on by `dt`, from where it started.
    fn spread_on(&mut self, dt: f32) -> bool {
        let Some((origin, elapsed)) = self.spread.as_mut() else {
            return false;
        };
        *elapsed += dt;
        let (origin, elapsed) = (*origin, *elapsed);
        let progress = elapsed / self.config.clear_spread_s;
        if progress >= 1.0 {
            self.fill();
            self.full = true;
            true
        } else {
            let radius = self.spread_radius(origin, progress);
            self.stamp(origin, radius)
        }
    }

    fn spread_radius(&self, origin: Vec2, progress: f32) -> f32 {
        let offset = origin.max(self.size_h - origin);
        (offset.length() + EDGE_H) * progress
    }

    /// How far the clear has reached, from where, in world units, for the
    /// sky; `None` before it starts.
    fn sky_front(&self) -> Option<(Vec2, f32)> {
        if self.full {
            return Some((Vec2::ZERO, f32::MAX));
        }
        let (origin, elapsed) = self.spread?;
        let progress = elapsed / self.config.clear_spread_s;
        Some((
            origin * H_WORLD_UNITS,
            self.spread_radius(origin, progress) * H_WORLD_UNITS,
        ))
    }

    fn cell(&self, at: Vec2) -> usize {
        let p = (at / self.cell_h)
            .max(Vec2::ZERO)
            .as_uvec2()
            .min(self.size - 1);
        (p.y * self.size.x + p.x) as usize
    }

    pub(super) fn alive_at(&self, at: Vec2) -> bool {
        self.cells
            .get(self.cell(at))
            .is_some_and(|level| *level >= 128)
    }

    #[cfg(test)]
    pub(super) fn is_full(&self) -> bool {
        self.full && self.cells.iter().all(|cell| *cell == 255)
    }
}

/// A plant on the ground's edge: dead until the ground under it wakes, then
/// played through its sheet's stages over `growth_s`.
#[derive(Component)]
pub(super) struct Sprouting {
    /// Where its root is, in H, for the mask.
    root: Vec2,
    row: u32,
    age: f32,
    petal: Option<[u8; 3]>,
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

#[derive(Clone, Copy, PartialEq)]
enum Plant {
    Grass,
    Leaves,
    Stone,
    /// It flowers, and lets petals of this colour go.
    Flower([u8; 3]),
}

impl Plant {
    fn pick(table: &[(Plant, u32)], seed: u32) -> (u32, Plant) {
        let total: u32 = table.iter().map(|(_, weight)| weight).sum();
        let mut roll = seed % total;
        for (row, &(plant, weight)) in table.iter().enumerate() {
            if roll < weight {
                return (row as u32, plant);
            }
            roll -= weight;
        }
        (0, table.first().map_or(Plant::Grass, |(plant, _)| *plant))
    }
}

/// Lays plants along an edge of the ground from `from` to `to` (in H):
/// standing on a floor, or `hanging` under one.
pub(super) fn sow(
    commands: &mut Commands,
    server: &AssetServer,
    mask: &BloomMask,
    room_id: u16,
    (from, to): (Vec2, Vec2),
    hanging: bool,
    z: f32,
) {
    let length = from.distance(to);
    let direction = (to - from).normalize_or_zero();
    let (table, cell, layout, sheet, spacing): (&[(Plant, u32)], _, _, _, (f32, f32)) = if hanging {
        (
            &HANGING,
            HANGING_PX,
            &mask.hanging,
            "props/bloom/hanging.png",
            (0.9, 1.7),
        )
    } else {
        (
            &STANDING,
            STANDING_PX,
            &mask.standing,
            "props/bloom/standing.png",
            (0.32, 0.9),
        )
    };
    let image = ui_style::load_pixel_art(server, sheet.to_owned());
    let size = cell.as_vec2() / ART_PX_PER_H * H_WORLD_UNITS;
    let mut along = 0.25;
    while along < length - 0.25 {
        let at = from + direction * along;
        let position = (at * 64.0).as_uvec2();
        let seed = hash(
            position.x
                ^ position.y.rotate_left(12)
                ^ u32::from(room_id).rotate_left(23)
                ^ u32::from(hanging),
        );
        let (row, plant) = Plant::pick(table, seed >> 8);
        let scale = 0.85 + (seed % 7) as f32 * 0.05;
        let root = if hanging {
            at - Vec2::Y * 0.1
        } else {
            at + Vec2::Y * 0.1
        };
        commands.spawn((
            Sprite {
                custom_size: Some(size * scale),
                flip_x: seed & 1 == 0,
                ..Sprite::from_atlas_image(
                    image.clone(),
                    TextureAtlas {
                        layout: layout.clone(),
                        index: (row * STAGES) as usize,
                    },
                )
            },
            if hanging {
                Anchor::TOP_CENTER
            } else {
                Anchor::BOTTOM_CENTER
            },
            Transform::from_translation((at * H_WORLD_UNITS).extend(z)),
            Sprouting {
                root,
                row,
                age: 0.0,
                petal: match plant {
                    Plant::Flower(color) => Some(color),
                    _ => None,
                },
            },
            WindPlant {
                phase: (seed % 89) as f32 * 0.07,
                strength: if matches!(plant, Plant::Stone) {
                    0.0
                } else {
                    0.012
                },
            },
            RoomEntity,
        ));
        along += spacing.0 + (seed % 97) as f32 / 96.0 * (spacing.1 - spacing.0);
    }
}

fn hash(mut seed: u32) -> u32 {
    seed = (seed ^ (seed >> 16)).wrapping_mul(0x7feb_352d);
    seed = (seed ^ (seed >> 15)).wrapping_mul(0x846c_a68b);
    seed ^ (seed >> 16)
}

/// A petal let go: by a flower as it opens, or knocked off by a blow.
#[derive(Component)]
struct Petal {
    velocity: Vec2,
    age: f32,
    life: f32,
    spin: f32,
}

fn petal(server: &AssetServer, room: &BloomRoom, color: [u8; 3], seed: u32) -> Sprite {
    let mut sprite = Sprite::from_atlas_image(
        ui_style::load_pixel_art(server, "props/bloom/petal.png".to_owned()),
        TextureAtlas {
            layout: room.petal_layout.clone(),
            index: (seed % 4) as usize,
        },
    );
    sprite.custom_size = Some(PETAL_PX.as_vec2() / ART_PX_PER_H * H_WORLD_UNITS);
    sprite.color = Color::srgb_u8(color[0], color[1], color[2]);
    sprite
}

type Plants<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Sprite,
        &'static mut Sprouting,
        &'static mut WindPlant,
        &'static Transform,
    ),
    Without<Petal>,
>;

#[derive(SystemParam)]
struct Growth<'w, 's> {
    images: ResMut<'w, Assets<Image>>,
    server: Res<'w, AssetServer>,
    plants: Plants<'w, 's>,
    impacts: MessageReader<'w, 's, BloomImpact>,
}

/// Plays a plant on to its stage for its age, once the ground under it is
/// alive; lets petals go as a flower opens. Whether it is grown.
fn ripen(
    commands: &mut Commands,
    room: &mut BloomRoom,
    (entity, sprite, plant, wind, transform): (
        Entity,
        &mut Sprite,
        &mut Sprouting,
        &mut WindPlant,
        &Transform,
    ),
    dt: f32,
    server: &AssetServer,
) {
    if plant.age == 0.0 && !room.alive_at(plant.root) {
        return;
    }
    plant.age += dt;
    let stage =
        u32::try_from((plant.age / room.config.growth_s * (STAGES - 1) as f32).ceil() as i32)
            .unwrap_or(1)
            .clamp(1, STAGES - 1);
    if let Some(atlas) = sprite.texture_atlas.as_mut() {
        atlas.index = (plant.row * STAGES + stage) as usize;
    }
    if stage < STAGES - 1 {
        return;
    }
    wind.strength *= 4.5;
    commands.entity(entity).remove::<Sprouting>();
    let Some(color) = plant.petal else {
        return;
    };
    let seed = hash(transform.translation.x.to_bits() ^ transform.translation.y.to_bits());
    if room.petals >= PETALS_AT_MOST || seed % 3 != 0 {
        return;
    }
    room.petals += 1;
    let top = transform.translation + Vec3::Y * 0.5 * H_WORLD_UNITS;
    commands.spawn((
        petal(server, room, color, seed),
        Transform::from_translation(top.truncate().extend(5.2)),
        Petal {
            velocity: Vec2::new(((seed >> 4) % 9) as f32 / 8.0 - 0.5, 0.9) * 0.6 * H_WORLD_UNITS,
            age: 0.0,
            life: 2.2 + ((seed >> 9) % 7) as f32 * 0.15,
            spin: 0.0,
        },
        RoomEntity,
    ));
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
    if clock.is_paused() {
        return;
    }
    let at = hero.translation.truncate() / H_WORLD_UNITS;
    let dt = clock.delta_secs();
    let mut changed = room.age(dt);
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
            for index in 0..6u32 {
                let seed = hash(hit.at.x.to_bits() ^ index.rotate_left(7));
                let color = match index % 3 {
                    0 => PINK,
                    1 => PINK_WHITE,
                    _ => LILAC,
                };
                let angle = 0.35 + index as f32 * 0.45 + (seed % 10) as f32 * 0.03;
                commands.spawn((
                    petal(&art.server, &room, color, seed),
                    Transform::from_translation(hit.at.extend(5.2)),
                    Petal {
                        velocity: Vec2::from_angle(angle) * 2.4 * H_WORLD_UNITS,
                        age: 0.0,
                        life: 0.9,
                        spin: 0.0,
                    },
                    RoomEntity,
                ));
            }
        }
    }
    if (session.room_cleared || room.forced) && !room.full {
        room.spread.get_or_insert((at, 0.0));
        changed |= room.spread_on(real.delta_secs());
    }
    if changed && let Some(mut image) = art.images.get_mut(&room.image) {
        room.write(&mut image);
    }
    for (entity, mut sprite, mut plant, mut wind, transform) in &mut art.plants {
        ripen(
            &mut commands,
            &mut room,
            (entity, &mut sprite, &mut plant, &mut wind, transform),
            dt,
            &art.server,
        );
    }
}

/// A petal in the air, as it drifts.
type DriftingPetal = (Entity, &'static mut Transform, &'static mut Petal);

/// Petals rise on the air a moment, then drift down, turning, and fade.
fn drift_petals(
    mut commands: Commands,
    clock: Res<Time<Virtual>>,
    mut rooms: Query<&mut BloomRoom>,
    mut petals: Query<DriftingPetal, (Without<Sprouting>, Without<PlayerBody>)>,
) {
    if clock.is_paused() {
        return;
    }
    let dt = clock.delta_secs();
    let t = clock.elapsed_secs();
    let mut room = rooms.single_mut().ok();
    for (entity, mut transform, mut petal) in &mut petals {
        petal.age += dt;
        if petal.age >= petal.life {
            commands.entity(entity).despawn();
            if let Some(room) = room.as_mut() {
                room.petals = room.petals.saturating_sub(1);
            }
            continue;
        }
        let sway = (t * 2.1 + transform.translation.y * 0.05).sin() * 0.35 * H_WORLD_UNITS;
        transform.translation += (petal.velocity + Vec2::X * sway).extend(0.0) * dt;
        // Air holds a petal up: it slows, then sinks at its own pace.
        petal.velocity *= 1.0 - (2.2 * dt).min(1.0);
        petal.velocity.y -= 0.35 * H_WORLD_UNITS * dt;
        petal.spin += dt * 7.0;
        // A sprite is drawn by a material of its own look, so a petal turns
        // and fades by its transform alone, its sprite left as it was made.
        let left = petal.life - petal.age;
        let size = (left * 2.5).min(1.0).min(petal.age * 12.0);
        transform.rotation = Quat::from_rotation_z(petal.spin);
        transform.scale = Vec3::new(size, size * (0.55 + 0.45 * petal.spin.cos().abs()), 1.0);
    }
}

/// Gives the backdrop's layers how far the clear has reached.
fn wake_the_sky(
    rooms: Query<&BloomRoom>,
    skies: Query<&MeshMaterial2d<BloomMaterial>, With<BloomSky>>,
    mut materials: ResMut<Assets<BloomMaterial>>,
) {
    let Ok(room) = rooms.single() else {
        return;
    };
    let front = match room.sky_front() {
        Some((origin, reach)) => {
            Vec4::new(origin.x, origin.y, reach.min(1.0e7), 4.0 * H_WORLD_UNITS)
        }
        None => Vec4::new(0.0, 0.0, -1.0, 4.0 * H_WORLD_UNITS),
    };
    let mut seen = Vec::new();
    for material in &skies {
        if seen.contains(&material.0.id()) {
            continue;
        }
        seen.push(material.0.id());
        if materials
            .get(&material.0)
            .is_some_and(|sky| sky.spread != front)
            && let Some(mut sky) = materials.get_mut(&material.0)
        {
            sky.spread = front;
        }
    }
}

/// Wakes the room for its picture: the clear spread from the hero for the
/// share asked of its time, frame by frame as the game would, and every
/// plant on woken ground grown as far as it would have.
fn preview(
    mut commands: Commands,
    mut asked: ResMut<BloomPreview>,
    mut rooms: Query<&mut BloomRoom>,
    hero: Query<&Transform, With<PlayerBody>>,
    mut art: Growth,
    mut waited: Local<u32>,
) {
    let (Ok(mut room), Ok(hero)) = (rooms.single_mut(), hero.single()) else {
        return;
    };
    // The hero is stood where the picture asks a frame after the room opens.
    *waited += 1;
    if asked.done || *waited < 3 {
        return;
    }
    asked.done = true;
    let at = hero.translation.truncate() / H_WORLD_UNITS;
    room.previous_hero = at;
    let radius = room.config.trail_radius_h;
    room.stamp(at, radius);
    // The trail woke long enough ago to have settled.
    room.age(FRESH_S);
    if asked.share > 0.0 {
        room.forced = true;
        room.spread = Some((at, 0.0));
        let frame = 1.0 / 60.0;
        let mut elapsed = 0.0;
        while elapsed < asked.share * room.config.clear_spread_s && !room.full {
            room.spread_on(frame);
            room.age(frame);
            elapsed += frame;
        }
        if asked.share >= 1.0 {
            room.fill();
            room.full = true;
            room.fresh.fill(0);
            room.freshening.clear();
        }
    }
    if let Some(mut image) = art.images.get_mut(&room.image) {
        room.write(&mut image);
    }
    for (entity, mut sprite, mut plant, mut wind, transform) in &mut art.plants {
        let index = room.cell(plant.root);
        if !room.alive_at(plant.root) {
            continue;
        }
        let fresh = room.fresh.get(index).copied().unwrap_or(0);
        let woke_s = (1.0 - f32::from(fresh) / 255.0) * FRESH_S;
        ripen(
            &mut commands,
            &mut room,
            (entity, &mut sprite, &mut plant, &mut wind, transform),
            woke_s.max(0.001),
            &art.server,
        );
    }
}
