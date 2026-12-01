use super::super::{SpriteSheetSpec, UVec2};
use crate::data::PlayerAnimations;

/// Every clip's sheet, and for a clip drawn with the face bare too, that one
/// under `player_bare_` in place of `player_` (`mask.rs` swaps it in).
pub(super) fn sprites(animations: &PlayerAnimations) -> Vec<SpriteSheetSpec> {
    animations
        .keyed()
        .into_iter()
        .flat_map(|(key, clip)| {
            let bare = clip.bare_sheet().map(|path| {
                (
                    key.replacen("player_", crate::game::mask::BARE_PREFIX, 1),
                    path,
                )
            });
            [(key, clip.sheet.clone())]
                .into_iter()
                .chain(bare)
                .map(move |(key, path)| SpriteSheetSpec {
                    key,
                    path,
                    frame_width: animations.frame_size_px.width,
                    frame_height: animations.frame_size_px.height,
                    frames: clip.frames,
                    fps: clip.fps,
                    first_cell: UVec2::new(clip.first_frame, clip.row),
                })
        })
        .collect()
}
