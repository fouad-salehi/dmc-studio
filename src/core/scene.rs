use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::body::{BodyType, PhysicsProps};
use super::camera::{SceneCamera, CAMERA_ID};
use super::effects::{SceneEffects, EFFECTS_ID};
use super::lighting::{SceneLighting, LIGHTING_ID};
use super::object::{Object, ObjectId, Shape};
use super::particles::{Emitter, Preset};
use super::text::TextSettings;
use super::timeline::{Property, Timeline};
use super::transform::Transform;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub objects: Vec<Object>,
    pub gravity: [f32; 2],
    pub timeline: Timeline,
    pub camera: SceneCamera,
    pub effects: SceneEffects,
    pub lighting: SceneLighting,
    next_id: ObjectId,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            objects: Vec::new(),
            gravity: [0.0, 980.0],
            timeline: Timeline::default(),
            camera: SceneCamera::default(),
            effects: SceneEffects::default(),
            lighting: SceneLighting::default(),
            next_id: 0,
        }
    }
}

fn is_special(id: ObjectId) -> bool {
    id == CAMERA_ID || id == EFFECTS_ID || id == LIGHTING_ID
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
            emitter: None,
            text: None,
            glow: 0.0,
            shadow: true,
        });
        id
    }

    pub fn add_emitter(&mut self, preset: Preset, position: [f32; 2]) -> ObjectId {
        let id = self.add(preset.label(), Shape::Circle { radius: 14.0 }, position);
        if let Some(object) = self.get_mut(id) {
            object.color = [1.0, 0.6, 0.2, 1.0];
            object.physics.body_type = BodyType::Static;
            object.physics.angular_damping = 0.0;
            object.shadow = false;
            object.emitter = Some(Emitter::from_preset(preset));
        }
        id
    }

    pub fn add_text(&mut self, position: [f32; 2]) -> ObjectId {
        let settings = TextSettings::default();
        let [width, height] = settings.estimated_size();
        let id = self.add("Text", Shape::Rectangle { width, height }, position);
        if let Some(object) = self.get_mut(id) {
            object.physics.body_type = BodyType::Static;
            object.shadow = false;
            object.text = Some(settings);
        }
        id
    }

    pub fn remove(&mut self, id: ObjectId) {
        if is_special(id) {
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

    pub fn effects_parts(&mut self) -> (&mut SceneEffects, &mut Timeline) {
        (&mut self.effects, &mut self.timeline)
    }

    pub fn lighting_parts(&mut self) -> (&mut SceneLighting, &mut Timeline) {
        (&mut self.lighting, &mut self.timeline)
    }

    pub fn read_property(&self, id: ObjectId, property: Property) -> Option<f32> {
        if id == CAMERA_ID {
            Some(property.read_camera(&self.camera))
        } else if id == EFFECTS_ID {
            Some(property.read_effects(&self.effects))
        } else if id == LIGHTING_ID {
            Some(property.read_lighting(&self.lighting))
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
        self.timeline.apply_effects(&mut self.effects, time);
        self.timeline.apply_lighting(&mut self.lighting, time);
    }

    pub fn apply_timeline_visual(&mut self, time: f32) {
        self.timeline.apply_visual(&mut self.objects, time);
        self.timeline.apply_camera(&mut self.camera, time);
        self.timeline.apply_effects(&mut self.effects, time);
        self.timeline.apply_lighting(&mut self.lighting, time);
    }

    pub fn repair(&mut self) -> usize {
        let mut fixes = 0;

        let required = self
            .objects
            .iter()
            .filter(|o| !is_special(o.id))
            .map(|o| o.id.saturating_add(1))
            .max()
            .unwrap_or(0);
        if self.next_id < required {
            self.next_id = required;
            fixes += 1;
        }

        let mut seen: HashSet<ObjectId> = HashSet::new();
        for object in self.objects.iter_mut() {
            if is_special(object.id) || !seen.insert(object.id) {
                object.id = self.next_id;
                self.next_id += 1;
                seen.insert(object.id);
                fixes += 1;
            }
        }

        let ids: HashSet<ObjectId> = self.objects.iter().map(|o| o.id).collect();

        let before = self.timeline.tracks.len();
        self.timeline
            .tracks
            .retain(|t| is_special(t.object) || ids.contains(&t.object));
        fixes += before - self.timeline.tracks.len();

        let before = self.timeline.impulses.len();
        self.timeline
            .impulses
            .retain(|e| e.target.map_or(true, |id| ids.contains(&id)));
        fixes += before - self.timeline.impulses.len();

        if let Some(id) = self.camera.follow {
            if !ids.contains(&id) {
                self.camera.follow = None;
                fixes += 1;
            }
        }

        let fps = self.timeline.fps;
        self.timeline.set_fps(fps);
        let duration = self.timeline.duration;
        self.timeline.set_duration(duration);

        self.camera.zoom = self.camera.zoom.clamp(0.05, 20.0);
        self.camera.shake = self.camera.shake.max(0.0);
        self.camera.shake_frequency = self.camera.shake_frequency.clamp(0.1, 60.0);
        self.camera.follow_smoothing = self.camera.follow_smoothing.max(0.0);
        self.effects.fade = self.effects.fade.clamp(0.0, 1.0);
        self.effects.flash = self.effects.flash.clamp(0.0, 1.0);
        self.lighting.sanitize();

        for object in self.objects.iter_mut() {
            for channel in object.color.iter_mut() {
                *channel = channel.clamp(0.0, 1.0);
            }
            object.glow = object.glow.clamp(0.0, 2.0);
            if let Some(emitter) = object.emitter.as_mut() {
                emitter.sanitize();
            }
            if let Some(text) = object.text.as_mut() {
                text.sanitize();
            }
        }

        fixes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation::Easing;

    fn sample() -> Scene {
        let mut scene = Scene::new();
        scene.add("Cube", Shape::Rectangle { width: 10.0, height: 10.0 }, [0.0, 0.0]);
        scene.add_emitter(Preset::Dust, [5.0, 5.0]);
        scene.add_text([0.0, 50.0]);
        scene
    }

    #[test]
    fn a_healthy_scene_needs_no_repair() {
        let mut scene = sample();
        scene
            .timeline
            .set_key(CAMERA_ID, Property::CameraX, 0.0, 1.0, Easing::Linear);
        assert_eq!(scene.repair(), 0);
    }

    #[test]
    fn duplicate_ids_are_made_unique() {
        let mut scene = sample();
        scene.objects[1].id = scene.objects[0].id;
        assert!(scene.repair() >= 1);
        let ids: HashSet<ObjectId> = scene.objects.iter().map(|o| o.id).collect();
        assert_eq!(ids.len(), scene.objects.len());
        let fresh = scene.add("New", Shape::Circle { radius: 5.0 }, [0.0, 0.0]);
        assert_eq!(scene.objects.iter().filter(|o| o.id == fresh).count(), 1);
    }

    #[test]
    fn a_low_id_counter_is_raised() {
        let mut scene = sample();
        scene.next_id = 0;
        assert!(scene.repair() >= 1);
        assert_eq!(scene.next_id, 3);
    }

    #[test]
    fn tracks_of_missing_objects_are_removed_but_special_tracks_stay() {
        let mut scene = sample();
        scene
            .timeline
            .set_key(99, Property::PositionX, 0.0, 1.0, Easing::Linear);
        scene
            .timeline
            .set_key(CAMERA_ID, Property::CameraX, 0.0, 1.0, Easing::Linear);
        scene
            .timeline
            .set_key(EFFECTS_ID, Property::Fade, 0.0, 1.0, Easing::Linear);
        scene
            .timeline
            .set_key(LIGHTING_ID, Property::GlowBoost, 0.0, 1.0, Easing::Linear);
        assert_eq!(scene.repair(), 1);
        assert_eq!(scene.timeline.tracks.len(), 3);
    }

    #[test]
    fn impulses_aimed_at_missing_objects_are_removed() {
        let mut scene = sample();
        scene.timeline.add_impulse(0.0, Some(99), [1.0, 0.0]);
        scene.timeline.add_impulse(0.0, None, [1.0, 0.0]);
        assert_eq!(scene.repair(), 1);
        assert_eq!(scene.timeline.impulses.len(), 1);
        assert_eq!(scene.timeline.impulses[0].target, None);
    }

    #[test]
    fn a_camera_following_a_missing_object_stops_following() {
        let mut scene = sample();
        scene.camera.follow = Some(99);
        assert_eq!(scene.repair(), 1);
        assert_eq!(scene.camera.follow, None);
    }

    #[test]
    fn out_of_range_values_are_clamped() {
        let mut scene = sample();
        scene.effects.fade = 9.0;
        scene.camera.zoom = 1000.0;
        scene.objects[0].glow = 50.0;
        scene.objects[0].color = [2.0, -1.0, 0.5, 3.0];
        scene.repair();
        assert_eq!(scene.effects.fade, 1.0);
        assert_eq!(scene.camera.zoom, 20.0);
        assert_eq!(scene.objects[0].glow, 2.0);
        assert_eq!(scene.objects[0].color, [1.0, 0.0, 0.5, 1.0]);
    }
}