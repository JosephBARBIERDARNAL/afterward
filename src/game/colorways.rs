//! The art redrawn in each colorway of `surfaces/colorways.yaml`: every image
//! a material, a prop or a device is drawn with, recolored once as the game
//! starts so that a room naming a colorway draws on its first frame.

use super::*;
use crate::data::{CROSSING_ART, ColorwayId, PropId};
use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageSamplerDescriptor, ImageType},
    platform::collections::HashMap as FastHashMap,
    render::render_resource::TextureFormat,
};
use std::collections::HashMap;

/// Each image's copy in each colorway, by its path under the asset root.
#[derive(Resource, Default)]
pub(crate) struct ColorwayImages {
    images: HashMap<(String, ColorwayId), Handle<Image>>,
    prop_layouts: HashMap<(PropId, ColorwayId), Handle<TextureAtlasLayout>>,
}

impl ColorwayImages {
    /// The image at `path` in `colorway`, else the image itself, repeating
    /// and crisp.
    pub(crate) fn texture(
        &self,
        asset_server: &AssetServer,
        path: &str,
        colorway: Option<&ColorwayId>,
    ) -> Handle<Image> {
        colorway
            .and_then(|colorway| self.images.get(&(path.to_string(), colorway.clone())))
            .cloned()
            .unwrap_or_else(|| room_art::load_texture(asset_server, path))
    }

    pub(crate) fn prop_layout(
        &self,
        prop: &PropId,
        colorway: Option<&ColorwayId>,
        original: &Handle<TextureAtlasLayout>,
    ) -> Handle<TextureAtlasLayout> {
        colorway
            .and_then(|id| self.prop_layouts.get(&(prop.clone(), id.clone())))
            .unwrap_or(original)
            .clone()
    }
}

/// Reads every image a room's items are drawn with and adds its copy in
/// each colorway. An image that cannot be read is drawn in its own colors.
pub(super) fn paint_colorways(
    mut commands: Commands,
    data: Res<GameData>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let paths = data
        .surfaces
        .materials
        .values()
        .map(|material| material.texture.clone())
        .chain(data.props.props.values().map(|prop| prop.sprite.clone()))
        .chain(data.devices.kinds.values().map(|kind| kind.sheet.clone()))
        .chain(CROSSING_ART.map(String::from))
        .collect::<BTreeSet<_>>();
    let decode = |path: &str| {
        std::fs::read(data.asset_root.join(path))
            .map_err(|error| error.to_string())
            .and_then(|bytes| {
                Image::from_buffer(
                    &bytes,
                    ImageType::Extension("png"),
                    CompressedImageFormats::NONE,
                    true,
                    ImageSampler::Default,
                    RenderAssetUsages::default(),
                )
                .map_err(|error| error.to_string())
            })
            .and_then(|image| {
                image
                    .convert(TextureFormat::Rgba8UnormSrgb)
                    .ok_or_else(|| String::from("not convertible to RGBA"))
            })
            // Set once converted, which would drop it: repeating, as a
            // material tiles, and crisp.
            .map(|mut image| {
                image.sampler = room_art::repeating(ImageSamplerDescriptor::nearest());
                image
            })
    };
    let mut painted = HashMap::new();
    for path in paths {
        let source = match decode(&path) {
            Ok(source) => source,
            Err(error) => {
                warn!("{path} is drawn in its own colors in every colorway: {error}");
                continue;
            }
        };
        for (id, colorway) in &data.colorways.colorways {
            if let Some(replacement) = colorway.texture_overrides.get(&path) {
                match decode(replacement) {
                    Ok(mut image) => {
                        if colorway.prop_sheet_scale.keys().any(|prop| {
                            data.props
                                .props
                                .get(prop)
                                .is_some_and(|sprite| sprite.sprite == path)
                        }) {
                            image.sampler = ImageSampler::linear();
                        } else if colorway.surface_pixels_per_h.is_some()
                            && path.starts_with("surfaces/")
                        {
                            image.sampler = room_art::repeating(ImageSamplerDescriptor::linear());
                        }
                        painted.insert((path.clone(), id.clone()), images.add(image));
                    }
                    Err(error) => warn!("{replacement} could not replace {path}: {error}"),
                }
                continue;
            }
            let mut image = source.clone();
            // The art is drawn in few colors, so each is worked out once, and
            // runs of one color reuse the pixel before.
            let mut recolored = FastHashMap::<[u8; 4], [u8; 4]>::new();
            let mut last: Option<([u8; 4], [u8; 4])> = None;
            if let Some(pixels) = image.data.as_mut() {
                for pixel in pixels.as_chunks_mut::<4>().0 {
                    let from = *pixel;
                    let [red, green, blue, alpha] = from;
                    if alpha == 0 {
                        continue;
                    }
                    let to = match last {
                        Some((before, to)) if before == from => to,
                        _ => {
                            let to = *recolored.entry(from).or_insert_with(|| {
                                colorway
                                    .recolor(Srgba::rgba_u8(red, green, blue, alpha))
                                    .to_u8_array()
                            });
                            last = Some((from, to));
                            to
                        }
                    };
                    *pixel = to;
                }
            }
            painted.insert((path.clone(), id.clone()), images.add(image));
        }
    }
    let mut prop_layouts = HashMap::new();
    for (id, colorway) in &data.colorways.colorways {
        for (prop, scale) in &colorway.prop_sheet_scale {
            let Some(sprite) = data.props.props.get(prop) else {
                continue;
            };
            let frames = sprite
                .animation
                .as_ref()
                .map_or(1, |animation| animation.frames);
            let cell = UVec2::from_array(sprite.size_px) * *scale;
            prop_layouts.insert(
                (prop.clone(), id.clone()),
                layouts.add(TextureAtlasLayout::from_grid(
                    cell,
                    frames as u32,
                    1,
                    None,
                    None,
                )),
            );
        }
    }
    commands.insert_resource(ColorwayImages {
        images: painted,
        prop_layouts,
    });
}
