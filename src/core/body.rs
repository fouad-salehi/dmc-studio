use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BodyType {
    Static,
    Dynamic,
    Kinematic,
}

impl BodyType {
    pub fn label(self) -> &'static str {
        match self {
            BodyType::Static => "Static",
            BodyType::Dynamic => "Dynamic",
            BodyType::Kinematic => "Kinematic",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhysicsProps {
    pub body_type: BodyType,
    pub mass: f32,
    pub gravity_scale: f32,
    pub linear_velocity: [f32; 2],
    pub angular_velocity: f32,
    pub friction: f32,
    pub restitution: f32,
    pub linear_damping: f32,
    pub angular_damping: f32,
}

impl Default for PhysicsProps {
    fn default() -> Self {
        Self {
            body_type: BodyType::Dynamic,
            mass: 1.0,
            gravity_scale: 1.0,
            linear_velocity: [0.0, 0.0],
            angular_velocity: 0.0,
            friction: 0.5,
            restitution: 0.2,
            linear_damping: 0.0,
            angular_damping: 0.0,
        }
    }
}