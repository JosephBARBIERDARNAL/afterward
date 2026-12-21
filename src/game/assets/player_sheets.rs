use super::super::{SpriteSheetSpec, UVec2};
use crate::data::{PlayerAnimations, VEIN_STAGES};
use crate::game::player::vein_key;

/// Every player clip's sprite sheet, and those of the veins laid over it.
pub(super) fn sprites(animations: &PlayerAnimations) -> Vec<SpriteSheetSpec> {
    animations
        .keyed()
        .into_iter()
        .flat_map(|(key, clip)| {
            let spec = |key, path, row| SpriteSheetSpec {
                key,
                path,
                frame_width: animations.frame_size_px.width,
                frame_height: animations.frame_size_px.height,
                frames: clip.frames,
                fps: clip.fps,
                first_cell: UVec2::new(clip.first_frame, row),
            };
            let veins = clip
                .veins()
                .into_iter()
                .flat_map(|path| (1..=VEIN_STAGES).map(move |stage| (stage, path.clone())));
            let mut specs = veins
                .map(|(stage, path)| spec(vein_key(&key, stage), path, u32::from(stage) - 1))
                .collect::<Vec<_>>();
            specs.push(spec(key, clip.sheet.clone(), clip.row));
            specs
        })
        .collect()
}
