use serde::{Deserialize, Serialize};

use super::object::ObjectId;

pub const EFFECTS_ID: ObjectId = ObjectId::MAX - 1;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SceneEffects {
    pub fade: f32,
    pub fade_color: [f32; 3],
    pub flash: f32,
    pub flash_color: [f32; 3],
}

impl Default for SceneEffects {
    fn default() -> Self {
        Self {
            fade: 0.0,
            fade_color: [0.0, 0.0, 0.0],
            flash: 0.0,
            flash_color: [1.0, 1.0, 1.0],
        }
    }
}

impl SceneEffects {
    pub fn fade_overlay(&self) -> Option<[f32; 4]> {
        overlay(self.fade_color, self.fade)
    }

    pub fn flash_overlay(&self) -> Option<[f32; 4]> {
        overlay(self.flash_color, self.flash)
    }
}

fn overlay(color: [f32; 3], amount: f32) -> Option<[f32; 4]> {
    let alpha = amount.clamp(0.0, 1.0);
    if alpha <= 0.0 || amount.is_nan() {
        None
    } else {
        Some([color[0], color[1], color[2], alpha])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_show_nothing() {
        let effects = SceneEffects::default();
        assert_eq!(effects.fade_overlay(), None);
        assert_eq!(effects.flash_overlay(), None);
    }

    #[test]
    fn overlay_uses_color_and_amount() {
        let mut effects = SceneEffects::default();
        effects.fade = 0.5;
        effects.flash = 1.0;
        assert_eq!(effects.fade_overlay(), Some([0.0, 0.0, 0.0, 0.5]));
        assert_eq!(effects.flash_overlay(), Some([1.0, 1.0, 1.0, 1.0]));
    }

    #[test]
    fn overlay_amount_is_clamped() {
        let mut effects = SceneEffects::default();
        effects.fade = 4.0;
        effects.flash = -2.0;
        assert_eq!(effects.fade_overlay().map(|c| c[3]), Some(1.0));
        assert_eq!(effects.flash_overlay(), None);
    }

    #[test]
    fn nan_amount_shows_nothing() {
        let mut effects = SceneEffects::default();
        effects.fade = f32::NAN;
        assert_eq!(effects.fade_overlay(), None);
    }

    #[test]
    fn effects_id_differs_from_camera() {
        assert_ne!(EFFECTS_ID, crate::core::camera::CAMERA_ID);
    }
}