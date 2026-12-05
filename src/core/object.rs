use serde::{Deserialize, Serialize};

use super::body::PhysicsProps;
use super::particles::Emitter;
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
}

impl Object {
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