use serde::{Deserialize, Serialize};

use super::body::PhysicsProps;
use super::object::{Object, ObjectId, Shape};
use super::transform::Transform;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub objects: Vec<Object>,
    pub gravity: [f32; 2],
    next_id: ObjectId,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            objects: Vec::new(),
            gravity: [0.0, 980.0],
            next_id: 0,
        }
    }
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, name: &str, shape: Shape, position: [f32; 2]) -> ObjectId {
        let id = self.next_id;
        self.next_id += 1;
        self.objects.push(Object {
            id,
            name: name.to_owned(),
            transform: Transform {
                position,
                ..Default::default()
            },
            shape,
            color: [0.9, 0.9, 0.9, 1.0],
            visible: true,
            physics: PhysicsProps::default(),
        });
        id
    }

    pub fn remove(&mut self, id: ObjectId) {
        self.objects.retain(|o| o.id != id);
    }

    pub fn get(&self, id: ObjectId) -> Option<&Object> {
        self.objects.iter().find(|o| o.id == id)
    }

    pub fn get_mut(&mut self, id: ObjectId) -> Option<&mut Object> {
        self.objects.iter_mut().find(|o| o.id == id)
    }

    pub fn duplicate(&mut self, id: ObjectId) -> Option<ObjectId> {
        let mut copy = self.get(id)?.clone();
        copy.id = self.next_id;
        self.next_id += 1;
        copy.name = format!("{}_copy", copy.name);
        copy.transform.position[0] += 20.0;
        copy.transform.position[1] += 20.0;
        let new_id = copy.id;
        self.objects.push(copy);
        Some(new_id)
    }
}