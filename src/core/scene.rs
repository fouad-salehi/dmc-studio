use serde::{Deserialize, Serialize};

use super::body::PhysicsProps;
use super::camera::{SceneCamera, CAMERA_ID};
use super::object::{Object, ObjectId, Shape};
use super::timeline::{Property, Timeline};
use super::transform::Transform;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub objects: Vec<Object>,
    pub gravity: [f32; 2],
    pub timeline: Timeline,
    pub camera: SceneCamera,
    next_id: ObjectId,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            objects: Vec::new(),
            gravity: [0.0, 980.0],
            timeline: Timeline::default(),
            camera: SceneCamera::default(),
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
        let mut physics = PhysicsProps::default();
        if matches!(shape, Shape::Circle { .. }) {
            physics.angular_damping = 1.5;
        }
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
            physics,
        });
        id
    }

    pub fn remove(&mut self, id: ObjectId) {
        if id == CAMERA_ID {
            return;
        }
        self.objects.retain(|o| o.id != id);
        self.timeline.remove_object(id);
        if self.camera.follow == Some(id) {
            self.camera.follow = None;
        }
    }

    pub fn get(&self, id: ObjectId) -> Option<&Object> {
        self.objects.iter().find(|o| o.id == id)
    }

    pub fn get_mut(&mut self, id: ObjectId) -> Option<&mut Object> {
        self.objects.iter_mut().find(|o| o.id == id)
    }

    pub fn object_with_timeline(&mut self, id: ObjectId) -> Option<(&mut Object, &mut Timeline)> {
        let object = self.objects.iter_mut().find(|o| o.id == id)?;
        Some((object, &mut self.timeline))
    }

    pub fn camera_parts(&mut self) -> (&mut SceneCamera, &mut Timeline, &[Object]) {
        (&mut self.camera, &mut self.timeline, &self.objects)
    }

    pub fn read_property(&self, id: ObjectId, property: Property) -> Option<f32> {
        if id == CAMERA_ID {
            Some(property.read_camera(&self.camera))
        } else {
            self.get(id).map(|o| property.read(o))
        }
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
        self.timeline.copy_object_tracks(id, new_id);
        Some(new_id)
    }

    pub fn apply_timeline(&mut self, time: f32) {
        self.timeline.apply(&mut self.objects, time);
        self.timeline.apply_camera(&mut self.camera, time);
    }

    pub fn apply_timeline_visual(&mut self, time: f32) {
        self.timeline.apply_visual(&mut self.objects, time);
        self.timeline.apply_camera(&mut self.camera, time);
    }
}