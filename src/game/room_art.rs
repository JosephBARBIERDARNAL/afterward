//! Room art: platforms and decoration panels, painted with their
//! material's texture tiled in world space (so neighboring blocks line up) or
//! with a plain color, and outlined and highlighted along every edge no other
//! platform covers; and the room's props, each one sprite at its own size.
//! Drawing only: collision lives in `collision.rs`.

use super::*;
use crate::data::{ChapterConfig, DecorationLayer, Fill, RectH, RoomConfig};
use bevy::image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};

/// Depth of the first platform; later platforms stack slightly above it.
const PLATFORM_Z: f32 = 0.0;
/// Depth step between platforms, so overlaps draw in file order.
const BLOCK_Z_STEP: f32 = 0.0001;
/// Highlights and outlines sit this far above their platform's fill.
const HIGHLIGHT_Z_OFFSET: f32 = 0.03;
const OUTLINE_Z_OFFSET: f32 = 0.04;
const BACKGROUND_DECORATION_Z: f32 = -10.0;
const FOREGROUND_DECORATION_Z: f32 = 6.0;
/// Background props stand over the platforms and behind the bodies;
/// foreground ones over the foreground decorations.
const BACKGROUND_PROP_Z: f32 = 1.0;
const FOREGROUND_PROP_Z: f32 = 7.0;

/// Growth stands over the platforms and behind the props and the bodies.
const GROWTH_Z: f32 = 0.5;

/// A side of a platform, for finding the parts of its edges left uncovered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

impl Side {
    /// The stretches of `rect`'s edge on this side that no rectangle in
    /// `others` touches from outside, as (start, end) along the edge. A
    /// rectangle sharing the edge or overlapping it covers it; `rect` itself
    /// may be among `others`.
    fn uncovered(self, rect: &RectH, others: &[RectH]) -> Vec<(f32, f32)> {
        const PROBE_H: f32 = 0.01;
        let (start, end) = match self {
            Self::Top | Self::Bottom => (rect.x, rect.right()),
            Self::Left | Self::Right => (rect.y, rect.top()),
        };
        let probe = match self {
            Self::Top => rect.top() + PROBE_H,
            Self::Bottom => rect.y - PROBE_H,
            Self::Left => rect.x - PROBE_H,
            Self::Right => rect.right() + PROBE_H,
        };
        let mut covered = others
            .iter()
            .filter_map(|other| {
                let (across, along) = match self {
                    Self::Top | Self::Bottom => ((other.y, other.top()), (other.x, other.right())),
                    Self::Left | Self::Right => ((other.x, other.right()), (other.y, other.top())),
                };
                let span = (along.0.max(start), along.1.min(end));
                (across.0 < probe && probe < across.1 && span.0 < span.1).then_some(span)
            })
            .collect::<Vec<_>>();
        covered.sort_by(|first, second| first.0.total_cmp(&second.0));
        let mut gaps = Vec::new();
        let mut reached = start;
        for (from, to) in covered {
            if from > reached {
                gaps.push((reached, from));
            }
            reached = reached.max(to);
        }
        if reached < end {
            gaps.push((reached, end));
        }
        gaps
    }

    /// The strip `thickness` H deep inside `rect` along this side, limited
    /// to the stretch `from..to` of the edge.
    fn strip(self, rect: &RectH, (from, to): (f32, f32), thickness: f32) -> RectH {
        let thickness = thickness.min(rect.width).min(rect.height);
        match self {
            Self::Top => RectH {
                x: from,
                y: rect.top() - thickness,
                width: to - from,
                height: thickness,
            },
            Self::Bottom => RectH {
                x: from,
                y: rect.y,
                width: to - from,
                height: thickness,
            },
            Self::Left => RectH {
                x: rect.x,
                y: from,
                width: thickness,
                height: to - from,
            },
            Self::Right => RectH {
                x: rect.right() - thickness,
                y: from,
                width: thickness,
                height: to - from,
            },
        }
    }
}

/// Loads a surface texture to repeat across whatever it covers, crisp when
/// scaled up.
pub(super) fn load_texture(asset_server: &AssetServer, path: &str) -> Handle<Image> {
    asset_server
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            settings.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::Repeat,
                address_mode_v: ImageAddressMode::Repeat,
                ..ImageSamplerDescriptor::nearest()
            });
        })
        .load(path.to_string())
}

/// Draws the room's platforms, decoration panels and props, as `chapter`
/// draws them.
pub(super) fn draw(
    commands: &mut Commands,
    room: &RoomConfig,
    chapter: &ChapterConfig,
    data: &GameData,
    textures: (&AssetServer, &SpriteSheets, &ColorwayImages),
    mut bloom: Option<(
        &bloom::BloomMask,
        &Handle<Mesh>,
        &mut Assets<bloom::BloomMaterial>,
    )>,
) {
    let (asset_server, sheets, colorways) = textures;
    let surfaces = &data.surfaces;
    let texel_h = surfaces.texel_h();
    // The colorway the room's look redraws every image in.
    let colorway = room
        .look
        .as_ref()
        .unwrap_or(&chapter.look)
        .colorway
        .as_ref();
    let skin = colorway.and_then(|id| data.colorways.colorways.get(id));
    let mut platforms = room.platforms.clone();
    let mut surface_props = BTreeSet::new();
    for (index, prop) in room.props.iter().enumerate() {
        let Some(material) = skin.and_then(|skin| skin.surface_props.get(&prop.prop)) else {
            continue;
        };
        // Turned props retain their sprite; square structural boxes join the
        // platforms' world-aligned texture and exposed-edge geometry.
        if prop.placement.rotation_deg != 0.0 {
            continue;
        }
        let boxes = data.props.solid_corners_h(prop);
        if boxes.is_empty() {
            continue;
        }
        surface_props.insert(index);
        for corners in boxes {
            let low = corners.into_iter().reduce(Vec2::min).unwrap_or_default();
            let high = corners.into_iter().reduce(Vec2::max).unwrap_or_default();
            platforms.push(crate::data::PlatformConfig {
                fill: Fill::Material(material.clone()),
                rect_h: RectH {
                    x: low.x,
                    y: low.y,
                    width: high.x - low.x,
                    height: high.y - low.y,
                },
                placement: crate::data::Placement {
                    opacity: prop.placement.opacity,
                    ..default()
                },
            });
        }
    }
    // A sprite painted with `fill`: the material's texture (in that colorway)
    // sampled at the rectangle's world position, so every
    // block of one material shares one continuous pattern, or a plain color.
    // `tint` multiplies both.
    let painted = |fill: &Fill, rect: RectH, tint: Color| match fill {
        Fill::Material(material) => match surfaces.materials.get(material) {
            Some(material) => {
                let tile_h = material.tile_h.unwrap_or(surfaces.texture_tile_h);
                let px_per_h = colorway
                    .and_then(|id| data.colorways.colorways.get(id))
                    .and_then(|colorway| colorway.surface_pixels_per_h)
                    .unwrap_or(surfaces.texture_px as f32 / tile_h);
                Sprite {
                    rect: Some(Rect::new(
                        rect.x * px_per_h,
                        -rect.top() * px_per_h,
                        rect.right() * px_per_h,
                        -rect.y * px_per_h,
                    )),
                    color: tint,
                    ..Sprite::from_image(colorways.texture(
                        asset_server,
                        &material.texture,
                        colorway,
                    ))
                }
            }
            None => Sprite::from_color(tint, Vec2::ONE),
        },
        Fill::Color(color) => {
            let (base, tint) = (Srgba::from(Color::from(*color)), Srgba::from(tint));
            let tinted = Srgba {
                red: base.red * tint.red,
                green: base.green * tint.green,
                blue: base.blue * tint.blue,
                alpha: tint.alpha,
            };
            Sprite::from_color(tinted, Vec2::ONE)
        }
    };
    // `sprite` stretched over `rect`, at depth `z`, turned by `turn` radians
    // about `pivot`: the middle of the platform it belongs to.
    let placed = |mut sprite: Sprite, rect: RectH, z: f32, pivot: Vec2, turn: f32| {
        sprite.custom_size = Some(Vec2::new(rect.width, rect.height) * H_WORLD_UNITS);
        let center = Vec2::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
        let center = pivot + Vec2::from_angle(turn).rotate(center - pivot);
        (
            sprite,
            Transform::from_translation((center * H_WORLD_UNITS).extend(z))
                .with_rotation(Quat::from_rotation_z(turn)),
            RoomEntity,
        )
    };

    // Only platforms standing square cover a neighbor's edge: a turned one
    // lies elsewhere than its `rect_h`, and keeps all four of its own edges.
    let occluders = platforms
        .iter()
        .filter(|block| block.placement.rotation_deg == 0.0)
        .map(|block| block.rect_h)
        .collect::<Vec<_>>();
    let edges = colorway
        .and_then(|id| data.colorways.colorways.get(id))
        .and_then(|colorway| colorway.edges.as_ref())
        .unwrap_or(&surfaces.edges);
    let outline = Color::from(edges.outline_color).with_alpha(edges.outline_alpha);
    let highlight = Color::from(edges.highlight_color).with_alpha(edges.highlight_alpha);
    let trees = bloom
        .as_mut()
        .map(|(mask, _, materials)| materials.add(mask.tree(asset_server)));
    for (index, block) in platforms.iter().enumerate() {
        let z = PLATFORM_Z + index as f32 * BLOCK_Z_STEP;
        let rect = block.rect_h;
        let pivot = Vec2::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
        let turn = block.placement.rotation_deg.to_radians();
        let uncovered = |side: Side| {
            if block.placement.rotation_deg == 0.0 {
                side.uncovered(&rect, &occluders)
            } else {
                side.uncovered(&rect, &[])
            }
        };
        let opacity = block.placement.opacity;
        if let (Some((mask, quad, materials)), Some(trees)) = (&mut bloom, &trees) {
            let earth =
                materials.add(mask.surface(asset_server, "soil", opacity, Vec2::splat(1.0 / 2.5)));
            let edge = materials.add(mask.surface(
                asset_server,
                "turf",
                opacity,
                Vec2::new(1.0 / 2.5, 0.0),
            ));
            let mut draw = |rect, z, material| {
                let (sprite, transform, _) = placed(Sprite::default(), rect, z, pivot, turn);
                commands.spawn((
                    Mesh2d((*quad).clone()),
                    MeshMaterial2d(material),
                    transform.with_scale(sprite.custom_size.expect("placed size").extend(1.0)),
                    RoomEntity,
                ));
            };
            draw(rect, z, earth);
            let spans = uncovered(Side::Top);
            for &span in &spans {
                draw(
                    Side::Top.strip(&rect, span, 0.31),
                    z + OUTLINE_Z_OFFSET,
                    edge.clone(),
                );
            }
            for (start, end) in spans {
                let rotate =
                    |x| pivot + Vec2::from_angle(turn).rotate(Vec2::new(x, rect.top()) - pivot);
                if turn.cos() > 0.7 {
                    bloom::sow(
                        commands,
                        asset_server,
                        room.room_id,
                        rotate(start),
                        rotate(end),
                        z + 0.06,
                    );
                }
                // Root the trees on long, low stretches where they frame the
                // arena, and keep their trunks out of the opening patch.
                if turn == 0.0 && rect.top() <= 2.1 && rect.top() > 0.05 {
                    let mut x = start + 5.0 + f32::from(room.room_id % 4) * 0.53;
                    while x < end - 2.0 {
                        if (x - room.spawn().x_h).abs() > 2.2 {
                            let height = 3.6 + (x * 1.8).sin() * 0.25;
                            let width = height * (128.0 / 116.0);
                            commands.spawn((
                                Mesh2d((*quad).clone()),
                                MeshMaterial2d(trees.clone()),
                                Transform::from_xyz(
                                    x * H_WORLD_UNITS,
                                    (rect.top() + height * 0.5) * H_WORLD_UNITS,
                                    -16.0,
                                )
                                .with_scale((Vec2::new(width, height) * H_WORLD_UNITS).extend(1.0)),
                                RoomEntity,
                            ));
                        }
                        x += 8.8;
                    }
                }
            }
            continue;
        }
        let mut fill = painted(&block.fill, rect, Color::WHITE.with_alpha(opacity));
        fill.flip_x = block.placement.mirrored;
        commands.spawn(placed(fill, rect, z, pivot, turn));
        let highlight = highlight.with_alpha(edges.highlight_alpha * opacity);
        let outline = outline.with_alpha(edges.outline_alpha * opacity);
        let below_outline = RectH {
            height: rect.height - edges.outline_px * texel_h,
            ..rect
        };
        for span in uncovered(Side::Top) {
            let strip = Side::Top.strip(&below_outline, span, edges.highlight_px * texel_h);
            commands.spawn(placed(
                Sprite::from_color(highlight, Vec2::ONE),
                strip,
                z + HIGHLIGHT_Z_OFFSET,
                pivot,
                turn,
            ));
        }
        for side in [Side::Top, Side::Bottom, Side::Left, Side::Right] {
            if skin.is_some_and(|skin| skin.surface_relief.is_some()) {
                continue;
            }
            for span in uncovered(side) {
                let strip = side.strip(&rect, span, edges.outline_px * texel_h);
                commands.spawn(placed(
                    Sprite::from_color(outline, Vec2::ONE),
                    strip,
                    z + OUTLINE_Z_OFFSET,
                    pivot,
                    turn,
                ));
            }
        }
        if let Some(growth) = skin.and_then(|skin| skin.surface_growth.as_ref())
            && turn == 0.0
        {
            for (side, sheet) in [
                (Side::Top, &growth.standing),
                (Side::Bottom, &growth.hanging),
            ] {
                let [cell_w, cell_h] = sheet.cell_px.map(|side| side as f32);
                let height_h = sheet.width_h * cell_h / cell_w;
                for (from, to) in uncovered(side) {
                    // Placed by where the edge lies, never by the run's RNG.
                    let mut seed = from.to_bits() ^ rect.y.to_bits().rotate_left(11) ^ side as u32;
                    let mut roll = || {
                        seed = (seed ^ (seed >> 15)).wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
                        ((seed >> 8) & 0xffff) as f32 / 65536.0
                    };
                    let mut left = from + roll() * sheet.spacing_h[0];
                    while left + sheet.width_h <= to {
                        let variant = (roll() * sheet.variants as f32).floor();
                        let y = match side {
                            Side::Top => rect.top(),
                            _ => rect.y - height_h,
                        };
                        // Nothing hangs out of the bottom of the room.
                        if y > -height_h {
                            commands.spawn(placed(
                                Sprite {
                                    rect: Some(Rect::new(
                                        variant * cell_w,
                                        0.0,
                                        (variant + 1.0) * cell_w,
                                        cell_h,
                                    )),
                                    flip_x: roll() < 0.5,
                                    color: Color::WHITE.with_alpha(opacity),
                                    ..Sprite::from_image(load_texture(asset_server, &sheet.texture))
                                },
                                RectH {
                                    x: left,
                                    y,
                                    width: sheet.width_h,
                                    height: height_h,
                                },
                                GROWTH_Z + index as f32 * BLOCK_Z_STEP,
                                pivot,
                                0.0,
                            ));
                        }
                        left +=
                            sheet.spacing_h[0] + roll() * (sheet.spacing_h[1] - sheet.spacing_h[0]);
                    }
                }
            }
        }
        if let Some(relief) = skin.and_then(|skin| skin.surface_relief.as_ref()) {
            // Each exposed edge gets a torn, overlapping paper lip. All art
            // stays inside its solid, including rotated platforms.
            let depth = relief.edge_depth_h.min(rect.height).min(rect.width);
            for side in [Side::Top, Side::Bottom, Side::Left, Side::Right] {
                for (from, to) in uncovered(side) {
                    let strip = side.strip(&rect, (from, to), depth);
                    let center =
                        Vec2::new(strip.x + strip.width / 2.0, strip.y + strip.height / 2.0);
                    let center = pivot + Vec2::from_angle(turn).rotate(center - pivot);
                    let rotation = match side {
                        Side::Top => 0.0,
                        Side::Bottom => std::f32::consts::PI,
                        Side::Left => std::f32::consts::FRAC_PI_2,
                        Side::Right => -std::f32::consts::FRAC_PI_2,
                    };
                    commands.spawn((
                        Sprite {
                            // One authored 8 H strip repeats along long edges.
                            rect: Some(Rect::new(from * 128.0, 0.0, to * 128.0, 64.0)),
                            custom_size: Some(Vec2::new(to - from, depth) * H_WORLD_UNITS),
                            color: Color::WHITE.with_alpha(opacity),
                            ..Sprite::from_image(load_texture(asset_server, &relief.edge_texture))
                        },
                        Transform::from_translation(
                            (center * H_WORLD_UNITS).extend(z + OUTLINE_Z_OFFSET + 0.01),
                        )
                        .with_rotation(Quat::from_rotation_z(turn + rotation)),
                        RoomEntity,
                    ));
                }
            }
            // Repeatable visual variation belongs to the surface, and never
            // consumes the run's gameplay RNG.
            let mut seed = rect.x.to_bits() ^ rect.y.to_bits().rotate_left(11) ^ index as u32;
            seed = seed.wrapping_mul(0x9E37_79B9);
            seed ^= seed >> 16;
            let variation = (seed & 65535) as f32 / 65535.0;
            if rect.width >= 3.0 && rect.height >= 0.5 {
                let width = relief.crease_size_h[0].min(rect.width * 0.72);
                let height = relief.crease_size_h[1].min(rect.height * 0.75);
                commands.spawn(placed(
                    Sprite {
                        color: Color::WHITE.with_alpha(opacity),
                        flip_x: seed & 1 != 0,
                        flip_y: seed & 2 != 0,
                        ..Sprite::from_image(asset_server.load(relief.crease_texture.clone()))
                    },
                    RectH {
                        x: rect.x + (rect.width - width) * (0.15 + 0.7 * variation),
                        y: rect.y + (rect.height - height) * (0.2 + 0.6 * (1.0 - variation)),
                        width,
                        height,
                    },
                    z + OUTLINE_Z_OFFSET + 0.015,
                    pivot,
                    turn,
                ));
            }
            // A broad paper face can lift away from the layers underneath,
            // even where its solid joins the floor. Keep the curl inset.
            if rect.width >= relief.fold_min_size_h[0] && rect.height >= relief.fold_min_size_h[1] {
                let size = (relief.fold_size_h * (0.8 + variation * 0.35))
                    .min(rect.width / 2.0)
                    .min(rect.height / 2.0);
                commands.spawn(placed(
                    Sprite {
                        color: Color::WHITE.with_alpha(opacity),
                        flip_x: seed & 4 != 0,
                        flip_y: seed & 8 != 0,
                        ..Sprite::from_image(asset_server.load(relief.fold_texture.clone()))
                    },
                    RectH {
                        x: if seed & 4 == 0 {
                            rect.right() - size - depth
                        } else {
                            rect.x + depth
                        },
                        y: if seed & 8 == 0 {
                            rect.y + depth
                        } else {
                            rect.top() - size - depth
                        },
                        width: size,
                        height: size,
                    },
                    z + OUTLINE_Z_OFFSET + 0.02,
                    pivot,
                    turn,
                ));
            }
        }
    }

    let layers = &surfaces.decoration_layers;
    for (index, decoration) in room.decorations.iter().enumerate() {
        let (style, base_z) = match decoration.layer {
            DecorationLayer::Background => (&layers.background, BACKGROUND_DECORATION_Z),
            DecorationLayer::Foreground => (&layers.foreground, FOREGROUND_DECORATION_Z),
        };
        let z = base_z + index as f32 * BLOCK_Z_STEP;
        let placement = &decoration.placement;
        let tint = Color::from(style.tint).with_alpha(style.alpha * placement.opacity);
        let rect = decoration.rect_h;
        let mut panel = painted(&decoration.fill, rect, tint);
        panel.flip_x = placement.mirrored;
        commands.spawn(placed(
            panel,
            rect,
            z,
            Vec2::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0),
            placement.rotation_deg.to_radians(),
        ));
    }

    // Each prop is drawn from its sheet, which `animate_sprites` loops while
    // the room is played: a still prop is a sheet of one frame.
    for (index, placed) in room.props.iter().enumerate() {
        if surface_props.contains(&index) {
            continue;
        }
        let key = placed.prop.sheet();
        let (Some(sheet), Some(sprite), Some(size_h)) = (
            sheets.0.get(&key),
            data.props.props.get(&placed.prop),
            data.props.size_h(&placed.prop),
        ) else {
            continue;
        };
        // A silhouette passes in front of everything, in the mood's tint.
        let silhouette = sprite.silhouette.then_some(&chapter.mood.foreground);
        let (base_z, tint) = match (silhouette, placed.layer) {
            (Some(foreground), _) => (
                lighting::SILHOUETTE_Z,
                Color::from(foreground.color).with_alpha(foreground.opacity),
            ),
            (None, DecorationLayer::Background) => (BACKGROUND_PROP_Z, Color::WHITE),
            (None, DecorationLayer::Foreground) => (FOREGROUND_PROP_Z, Color::WHITE),
        };
        let middle = Vec2::new(
            placed.position_h.x_h,
            placed.position_h.y_h + size_h.y / 2.0,
        );
        let placement = &placed.placement;
        if let Some((mask, quad, materials)) = &mut bloom
            && matches!(&*placed.prop, "sci_fi_fan" | "sci_fi_framed_fan")
        {
            let material = materials.add(mask.scenery(
                asset_server,
                "props/bloom/stone_lantern.png",
                placement.opacity,
            ));
            let width = if placement.mirrored { -0.83 } else { 0.83 };
            commands.spawn((
                Mesh2d((*quad).clone()),
                MeshMaterial2d(material),
                Transform::from_translation(
                    (middle * H_WORLD_UNITS).extend(base_z + index as f32 * BLOCK_Z_STEP),
                )
                .with_rotation(Quat::from_rotation_z(placement.rotation_deg.to_radians()))
                .with_scale((size_h * Vec2::new(width, 1.0) * H_WORLD_UNITS).extend(1.0)),
                RoomEntity,
            ));
            continue;
        }
        let mut spawned = commands.spawn((
            Sprite {
                custom_size: Some(size_h * H_WORLD_UNITS),
                flip_x: placement.mirrored,
                color: tint.with_alpha(tint.alpha() * placement.opacity),
                ..Sprite::from_atlas_image(
                    match colorway {
                        Some(colorway) => {
                            colorways.texture(asset_server, &sprite.sprite, Some(colorway))
                        }
                        None => sheet.image.clone(),
                    },
                    TextureAtlas {
                        layout: colorways.prop_layout(&placed.prop, colorway, &sheet.layout),
                        index: 0,
                    },
                )
            },
            AnimatedSprite {
                sheet: key,
                frame: 0,
                frames: sheet.frames,
                timer: Timer::from_seconds(1.0 / sheet.fps, TimerMode::Repeating),
                looping: true,
            },
            Transform::from_translation(
                (middle * H_WORLD_UNITS).extend(base_z + index as f32 * BLOCK_Z_STEP),
            )
            .with_rotation(Quat::from_rotation_z(placement.rotation_deg.to_radians())),
            RoomEntity,
        ));
        if let Some(foreground) = silhouette {
            spawned.insert(lighting::Silhouette::placed(
                middle,
                (
                    Vec2::new(room.size.width_h, room.size.height_h),
                    Vec2::new(
                        data.gameplay.viewport_width_h(),
                        data.gameplay.viewport.height_h,
                    ),
                ),
                foreground,
            ));
        }
        // A lamp lights the room round it, as faint as it is drawn.
        if let Some(preset) = data.gameplay.lighting.props.get(&placed.prop) {
            let mut light = lighting::Light::from(preset).turned(placement.rotation_deg);
            if let Some(colorway) = colorway.and_then(|id| data.colorways.colorways.get(id)) {
                // Its colour shifts as its sprite's does.
                light.color = colorway.prop_light_color.map_or_else(
                    || LinearRgba::from(colorway.recolor(Color::from(preset.color).to_srgba())),
                    |color| LinearRgba::from(Color::from(color)),
                );
            }
            light.intensity *= placement.opacity * placed.light.brightness;
            light.radius_h *= placed.light.reach;
            // A chapter whose backdrop takes no light takes none of a lamp's.
            if chapter.mood.backdrop_light <= 0.0 {
                light.backdrop_share = None;
            }
            spawned.insert(light);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edges_are_outlined_only_where_no_neighbor_touches_them() {
        let rect = |x, y, width, height| RectH {
            x,
            y,
            width,
            height,
        };
        let floor = rect(0.0, 0.0, 10.0, 1.0);
        let step = rect(4.0, 1.0, 2.0, 1.0);
        let wall = rect(10.0, 0.0, 1.0, 5.0);
        let others = [floor, step, wall];

        assert_eq!(
            Side::Top.uncovered(&floor, &others),
            vec![(0.0, 4.0), (6.0, 10.0)],
            "the step covers the middle of the floor's top"
        );
        assert_eq!(Side::Right.uncovered(&floor, &others), vec![]);
        assert_eq!(Side::Bottom.uncovered(&step, &others), vec![]);
        assert_eq!(Side::Top.uncovered(&step, &others), vec![(4.0, 6.0)]);
        assert_eq!(
            Side::Left.uncovered(&wall, &others),
            vec![(1.0, 5.0)],
            "the floor covers the wall's left side up to its own top"
        );
    }
}
