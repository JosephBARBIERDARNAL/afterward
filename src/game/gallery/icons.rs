//! The gallery's icons, drawn here in dots: `#` is one.

use super::*;
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

#[derive(Clone, Copy, Debug)]
pub(super) enum Icon {
    Play,
    Pause,
    Hitboxes,
    Shield,
    Stronger,
    Copy,
    Done,
    Zoom,
    Sound,
}

const SIDE: usize = 11;

const ICONS: [[&str; SIDE]; 9] = [
    [
        "...........",
        "..##.......",
        "..####.....",
        "..######...",
        "..########.",
        "..#########",
        "..########.",
        "..######...",
        "..####.....",
        "..##.......",
        "...........",
    ],
    [
        "...........",
        ".###...###.",
        ".###...###.",
        ".###...###.",
        ".###...###.",
        ".###...###.",
        ".###...###.",
        ".###...###.",
        ".###...###.",
        ".###...###.",
        "...........",
    ],
    [
        "####...####",
        "#.........#",
        "#.........#",
        "#...###...#",
        "....###....",
        "....###....",
        "....###....",
        "#...###...#",
        "#.........#",
        "#.........#",
        "####...####",
    ],
    [
        ".#########.",
        ".#########.",
        ".#########.",
        ".#########.",
        ".#########.",
        ".#########.",
        "..#######..",
        "..#######..",
        "...#####...",
        "....###....",
        ".....#.....",
    ],
    [
        ".....#.....",
        "....###....",
        "...##.##...",
        "..##...##..",
        ".##..#..##.",
        "....###....",
        "...##.##...",
        "..##...##..",
        ".##..#..##.",
        "....###....",
        "...##.##...",
    ],
    [
        "...########",
        "...#......#",
        "...#......#",
        "########..#",
        "#......#..#",
        "#......#..#",
        "#......#..#",
        "#......####",
        "#......#...",
        "#......#...",
        "########...",
    ],
    [
        "...........",
        "..........#",
        ".........##",
        "........##.",
        ".......##..",
        "#.....##...",
        "##...##....",
        ".##.##.....",
        "..###......",
        "...#.......",
        "...........",
    ],
    [
        "..####.....",
        ".##..##....",
        "##....##...",
        "#......#...",
        "#......#...",
        "##....##...",
        ".##..##....",
        "..######...",
        "......###..",
        ".......###.",
        "........##.",
    ],
    [
        "....#######",
        "....#######",
        "....#.....#",
        "....#.....#",
        "....#.....#",
        "....#.....#",
        "....#..####",
        ".####.#####",
        "#####.#####",
        "#####..###.",
        ".###.......",
    ],
];

#[derive(Resource)]
pub(super) struct Icons(Vec<Handle<Image>>);

impl FromWorld for Icons {
    fn from_world(world: &mut World) -> Self {
        let mut images = world.resource_mut::<Assets<Image>>();
        Self(
            ICONS
                .iter()
                .map(|rows| {
                    let dots = rows
                        .iter()
                        .flat_map(|row| row.bytes())
                        .flat_map(|dot| [255, 255, 255, if dot == b'#' { 255 } else { 0 }])
                        .collect();
                    let mut image = Image::new(
                        Extent3d {
                            width: SIDE as u32,
                            height: SIDE as u32,
                            depth_or_array_layers: 1,
                        },
                        TextureDimension::D2,
                        dots,
                        TextureFormat::Rgba8UnormSrgb,
                        RenderAssetUsages::default(),
                    );
                    image.sampler = ImageSampler::nearest();
                    images.add(image)
                })
                .collect(),
        )
    }
}

impl Icons {
    pub(super) fn image(&self, icon: Icon, color: Color) -> ImageNode {
        ImageNode {
            image: self.0.get(icon as usize).cloned().unwrap_or_default(),
            color,
            ..default()
        }
    }

    /// `icon` in `color`, two pixels a dot.
    pub(super) fn draw(&self, icon: Icon, color: Color) -> impl Bundle {
        (
            Node {
                width: px(2 * SIDE as u32),
                height: px(2 * SIDE as u32),
                ..default()
            },
            self.image(icon, color),
            Pickable::IGNORE,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_square() {
        for rows in ICONS {
            assert!(rows.iter().all(|row| row.len() == SIDE), "{rows:?}");
        }
    }
}
