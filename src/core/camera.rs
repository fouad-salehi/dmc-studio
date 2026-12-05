use std::f32::consts::TAU;

use serde::{Deserialize, Serialize};

use super::object::ObjectId;

pub const CAMERA_ID: ObjectId = ObjectId::MAX;
pub const FRAME_WIDTH: f32 = 1280.0;
pub const FRAME_HEIGHT: f32 = 720.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SceneCamera {
    pub position: [f32; 2],
    pub zoom: f32,
    pub rotation: f32,
    pub shake: f32,
    pub shake_frequency: f32,
    pub follow: Option<ObjectId>,
    pub follow_smoothing: f32,
}

impl Default for SceneCamera {
    fn default() -> Self {
        Self {
            position: [0.0, 0.0],
            zoom: 1.0,
            rotation: 0.0,
            shake: 0.0,
            shake_frequency: 12.0,
            follow: None,
            follow_smoothing: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraView {
    pub center: [f32; 2],
    pub zoom: f32,
    pub rotation: f32,
}

pub fn shake_offset(time: f32, amplitude: f32, frequency: f32) -> [f32; 2] {
    if amplitude <= 0.0 || frequency <= 0.0 {
        return [0.0, 0.0];
    }
    let w = time * frequency * TAU;
    let x = w.sin() * 0.6 + (w * 2.31 + 1.7).sin() * 0.4;
    let y = (w * 1.13 + 0.9).sin() * 0.6 + (w * 2.77 + 2.4).sin() * 0.4;
    [x * amplitude, y * amplitude]
}

impl SceneCamera {
    pub fn resolve(&self, follow_point: Option<[f32; 2]>, time: f32) -> CameraView {
        let anchor = follow_point.unwrap_or([0.0, 0.0]);
        let shake = shake_offset(time, self.shake, self.shake_frequency);
        CameraView {
            center: [
                anchor[0] + self.position[0] + shake[0],
                anchor[1] + self.position[1] + shake[1],
            ],
            zoom: self.zoom.clamp(0.05, 20.0),
            rotation: self.rotation,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn zero_amplitude_gives_no_shake() {
        assert_eq!(shake_offset(1.234, 0.0, 12.0), [0.0, 0.0]);
        assert_eq!(shake_offset(1.234, 10.0, 0.0), [0.0, 0.0]);
    }

    #[test]
    fn shake_is_deterministic() {
        assert_eq!(shake_offset(0.77, 10.0, 12.0), shake_offset(0.77, 10.0, 12.0));
    }

    #[test]
    fn shake_stays_within_amplitude_and_moves() {
        let mut largest = 0.0_f32;
        for i in 0..2000 {
            let offset = shake_offset(i as f32 * 0.013, 10.0, 12.0);
            assert!(offset[0].abs() <= 10.001, "x = {}", offset[0]);
            assert!(offset[1].abs() <= 10.001, "y = {}", offset[1]);
            largest = largest.max(offset[0].abs()).max(offset[1].abs());
        }
        assert!(largest > 5.0, "largest = {largest}");
    }

    #[test]
    fn resolve_without_follow_uses_position() {
        let mut camera = SceneCamera::default();
        camera.position = [30.0, -20.0];
        let view = camera.resolve(None, 0.0);
        assert!(close(view.center[0], 30.0));
        assert!(close(view.center[1], -20.0));
    }

    #[test]
    fn resolve_with_follow_adds_the_offset() {
        let mut camera = SceneCamera::default();
        camera.position = [30.0, -20.0];
        let view = camera.resolve(Some([100.0, 200.0]), 0.0);
        assert!(close(view.center[0], 130.0));
        assert!(close(view.center[1], 180.0));
    }

    #[test]
    fn zoom_is_clamped() {
        let mut camera = SceneCamera::default();
        camera.zoom = 500.0;
        assert_eq!(camera.resolve(None, 0.0).zoom, 20.0);
        camera.zoom = 0.0;
        assert_eq!(camera.resolve(None, 0.0).zoom, 0.05);
    }
}