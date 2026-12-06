use serde::{Deserialize, Serialize};

use super::object::ObjectId;

pub const LIGHTING_ID: ObjectId = ObjectId::MAX - 2;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SceneLighting {
    pub shadow_opacity: f32,
    pub shadow_angle: f32,
    pub shadow_distance: f32,
    pub shadow_softness: f32,
    pub glow_boost: f32,
}

impl Default for SceneLighting {
    fn default() -> Self {
        Self {
            shadow_opacity: 0.5,
            shadow_angle: 70.0,
            shadow_distance: 18.0,
            shadow_softness: 14.0,
            glow_boost: 1.0,
        }
    }
}

impl SceneLighting {
    pub fn shadow_offset(&self) -> [f32; 2] {
        let (s, c) = self.shadow_angle.to_radians().sin_cos();
        [c * self.shadow_distance, s * self.shadow_distance]
    }

    pub fn sanitize(&mut self) {
        self.shadow_opacity = self.shadow_opacity.clamp(0.0, 1.0);
        self.shadow_distance = self.shadow_distance.clamp(0.0, 500.0);
        self.shadow_softness = self.shadow_softness.clamp(0.0, 200.0);
        self.glow_boost = self.glow_boost.clamp(0.0, 3.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::camera::CAMERA_ID;
    use crate::core::effects::EFFECTS_ID;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn default_shadow_falls_down_and_slightly_right() {
        let offset = SceneLighting::default().shadow_offset();
        assert!(offset[0] > 0.0 && offset[0] < 10.0, "x = {}", offset[0]);
        assert!(offset[1] > 15.0 && offset[1] < 18.0, "y = {}", offset[1]);
    }

    #[test]
    fn angle_zero_points_right_and_ninety_points_down() {
        let mut lighting = SceneLighting::default();
        lighting.shadow_distance = 20.0;
        lighting.shadow_angle = 0.0;
        let right = lighting.shadow_offset();
        assert!(close(right[0], 20.0) && close(right[1], 0.0));
        lighting.shadow_angle = 90.0;
        let down = lighting.shadow_offset();
        assert!(close(down[0], 0.0) && close(down[1], 20.0));
    }

    #[test]
    fn sanitize_clamps_values() {
        let mut lighting = SceneLighting::default();
        lighting.shadow_opacity = 4.0;
        lighting.shadow_distance = -5.0;
        lighting.shadow_softness = 9999.0;
        lighting.glow_boost = 50.0;
        lighting.sanitize();
        assert_eq!(lighting.shadow_opacity, 1.0);
        assert_eq!(lighting.shadow_distance, 0.0);
        assert_eq!(lighting.shadow_softness, 200.0);
        assert_eq!(lighting.glow_boost, 3.0);
    }

    #[test]
    fn special_ids_are_distinct() {
        assert_ne!(LIGHTING_ID, CAMERA_ID);
        assert_ne!(LIGHTING_ID, EFFECTS_ID);
    }
}