use serde::{Deserialize, Serialize};

use super::body::PhysicsProps;
use super::particles::Emitter;
use super::text::TextSettings;
use super::transform::Transform;

pub type ObjectId = u64;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Shape {
    Rectangle { width: f32, height: f32 },
    Circle { radius: f32 },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Object {
    pub id: ObjectId,
    pub name: String,
    pub transform: Transform,
    pub shape: Shape,
    pub color: [f32; 4],
    pub visible: bool,
    pub physics: PhysicsProps,
    pub emitter: Option<Emitter>,
    pub text: Option<TextSettings>,
    pub glow: f32,
    pub shadow: bool,
}

impl Object {
    pub fn is_visual_only(&self) -> bool {
        self.emitter.is_some() || self.text.is_some()
    }

    pub fn world_corners(&self) -> Option<[[f32; 2]; 4]> {
        match self.shape {
            Shape::Rectangle { width, height } => {
                let hw = width * self.transform.scale[0] * 0.5;
                let hh = height * self.transform.scale[1] * 0.5;
                let (s, c) = self.transform.rotation.to_radians().sin_cos();
                let p = self.transform.position;
                let local = [[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]];
                Some(local.map(|[x, y]| [p[0] + x * c - y * s, p[1] + x * s + y * c]))
            }
            Shape::Circle { .. } => None,
        }
    }

    pub fn grown_corners(&self, offset: [f32; 2], grow: f32) -> Option<[[f32; 2]; 4]> {
        match self.shape {
            Shape::Rectangle { width, height } => {
                let hw = width * self.transform.scale[0].abs() * 0.5 + grow;
                let hh = height * self.transform.scale[1].abs() * 0.5 + grow;
                let (s, c) = self.transform.rotation.to_radians().sin_cos();
                let p = [
                    self.transform.position[0] + offset[0],
                    self.transform.position[1] + offset[1],
                ];
                let local = [[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]];
                Some(local.map(|[x, y]| [p[0] + x * c - y * s, p[1] + x * s + y * c]))
            }
            Shape::Circle { .. } => None,
        }
    }

    pub fn grown_radius(&self, grow: f32) -> Option<f32> {
        match self.shape {
            Shape::Circle { radius } => Some(radius * self.transform.scale[0].abs() + grow),
            Shape::Rectangle { .. } => None,
        }
    }

    pub fn contains_point(&self, point: [f32; 2]) -> bool {
        let dx = point[0] - self.transform.position[0];
        let dy = point[1] - self.transform.position[1];
        let sx = self.transform.scale[0].abs();
        let sy = self.transform.scale[1].abs();
        match self.shape {
            Shape::Rectangle { width, height } => {
                let (s, c) = self.transform.rotation.to_radians().sin_cos();
                let lx = dx * c + dy * s;
                let ly = -dx * s + dy * c;
                lx.abs() <= width * sx * 0.5 && ly.abs() <= height * sy * 0.5
            }
            Shape::Circle { radius } => (dx * dx + dy * dy).sqrt() <= radius * sx,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::body::BodyType;
    use crate::core::particles::Preset;
    use crate::core::scene::Scene;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn new_objects_have_no_glow_and_cast_shadows() {
        let mut scene = Scene::new();
        let id = scene.add("Cube", Shape::Rectangle { width: 10.0, height: 10.0 }, [0.0, 0.0]);
        let object = scene.get(id).unwrap();
        assert_eq!(object.glow, 0.0);
        assert!(object.shadow);
        assert!(object.text.is_none());
        assert!(!object.is_visual_only());
    }

    #[test]
    fn grown_rectangle_expands_in_every_direction() {
        let mut scene = Scene::new();
        let id = scene.add("Cube", Shape::Rectangle { width: 100.0, height: 100.0 }, [0.0, 0.0]);
        let object = scene.get(id).unwrap();
        let corners = object.grown_corners([0.0, 0.0], 10.0).unwrap();
        assert!(close(corners[0][0], -60.0) && close(corners[0][1], -60.0));
        assert!(close(corners[2][0], 60.0) && close(corners[2][1], 60.0));
    }

    #[test]
    fn grown_rectangle_follows_the_offset() {
        let mut scene = Scene::new();
        let id = scene.add("Cube", Shape::Rectangle { width: 100.0, height: 100.0 }, [0.0, 0.0]);
        let object = scene.get(id).unwrap();
        let corners = object.grown_corners([5.0, 7.0], 0.0).unwrap();
        assert!(close(corners[0][0], -45.0) && close(corners[0][1], -43.0));
    }

    #[test]
    fn grown_radius_only_exists_for_circles() {
        let mut scene = Scene::new();
        let ball = scene.add("Ball", Shape::Circle { radius: 50.0 }, [0.0, 0.0]);
        let cube = scene.add("Cube", Shape::Rectangle { width: 10.0, height: 10.0 }, [0.0, 0.0]);
        assert!(close(scene.get(ball).unwrap().grown_radius(10.0).unwrap(), 60.0));
        assert!(scene.get(ball).unwrap().grown_corners([0.0, 0.0], 10.0).is_none());
        assert!(scene.get(cube).unwrap().grown_radius(10.0).is_none());
    }

    #[test]
    fn text_and_emitter_objects_are_visual_only() {
        let mut scene = Scene::new();
        let text = scene.add_text([0.0, 0.0]);
        let emitter = scene.add_emitter(Preset::Dust, [0.0, 0.0]);
        assert!(scene.get(text).unwrap().is_visual_only());
        assert!(scene.get(emitter).unwrap().is_visual_only());
    }

    #[test]
    fn new_text_is_static_without_shadow_and_sized_to_its_content() {
        let mut scene = Scene::new();
        let id = scene.add_text([10.0, 20.0]);
        let object = scene.get(id).unwrap();
        assert_eq!(object.physics.body_type, BodyType::Static);
        assert!(!object.shadow);
        assert_eq!(object.transform.position, [10.0, 20.0]);
        let expected = object.text.as_ref().unwrap().estimated_size();
        match object.shape {
            Shape::Rectangle { width, height } => {
                assert!(close(width, expected[0]));
                assert!(close(height, expected[1]));
            }
            Shape::Circle { .. } => panic!("text should use a rectangle"),
        }
    }

    #[test]
    fn duplicating_text_copies_its_settings() {
        let mut scene = Scene::new();
        let id = scene.add_text([0.0, 0.0]);
        scene.get_mut(id).unwrap().text.as_mut().unwrap().content = "Copy me".to_owned();
        let copy = scene.duplicate(id).unwrap();
        assert_eq!(scene.get(copy).unwrap().text.as_ref().unwrap().content, "Copy me");
    }
}