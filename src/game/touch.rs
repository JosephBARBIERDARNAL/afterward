//! Pointer coordinates in the letterboxed UI.

use super::*;

/// Turns where a pointer says it is — window pixels, measured from the
/// window's own corner — into where the UI has that spot, which starts at the
/// letterboxed viewport's corner instead. The two agree only on a window that
/// happens to be exactly 16:9.
#[derive(SystemParam)]
pub(in crate::game) struct UiPointer<'w, 's> {
    cameras: Query<'w, 's, &'static Camera, With<ScreenCamera>>,
    ui_scale: Res<'w, UiScale>,
}

impl UiPointer<'_, '_> {
    pub(in crate::game) fn at(&self, reported: Vec2) -> Vec2 {
        // The interface's pixels are the window's divided by `UiScale`.
        let ui_scale = self.ui_scale.0.max(f32::EPSILON);
        let Ok(camera) = self.cameras.single() else {
            return reported / ui_scale;
        };
        let Some(viewport) = camera.viewport.as_ref() else {
            return reported / ui_scale;
        };
        let scale = camera.target_scaling_factor().unwrap_or(1.0);
        (reported - viewport.physical_position.as_vec2() / scale.max(f32::EPSILON)) / ui_scale
    }
}
