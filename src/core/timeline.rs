use serde::{Deserialize, Serialize};

use super::object::{Object, ObjectId};
use crate::animation::{Curve, Easing};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Property {
    PositionX,
    PositionY,
    Rotation,
    ScaleX,
    ScaleY,
    Opacity,
    ColorR,
    ColorG,
    ColorB,
}

impl Property {
    pub const ALL: [Property; 9] = [
        Property::PositionX,
        Property::PositionY,
        Property::Rotation,
        Property::ScaleX,
        Property::ScaleY,
        Property::Opacity,
        Property::ColorR,
        Property::ColorG,
        Property::ColorB,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Property::PositionX => "Position X",
            Property::PositionY => "Position Y",
            Property::Rotation => "Rotation",
            Property::ScaleX => "Scale X",
            Property::ScaleY => "Scale Y",
            Property::Opacity => "Opacity",
            Property::ColorR => "Color R",
            Property::ColorG => "Color G",
            Property::ColorB => "Color B",
        }
    }

    pub fn read(self, object: &Object) -> f32 {
        match self {
            Property::PositionX => object.transform.position[0],
            Property::PositionY => object.transform.position[1],
            Property::Rotation => object.transform.rotation,
            Property::ScaleX => object.transform.scale[0],
            Property::ScaleY => object.transform.scale[1],
            Property::Opacity => object.color[3],
            Property::ColorR => object.color[0],
            Property::ColorG => object.color[1],
            Property::ColorB => object.color[2],
        }
    }

    pub fn write(self, object: &mut Object, value: f32) {
        match self {
            Property::PositionX => object.transform.position[0] = value,
            Property::PositionY => object.transform.position[1] = value,
            Property::Rotation => object.transform.rotation = value,
            Property::ScaleX => object.transform.scale[0] = value,
            Property::ScaleY => object.transform.scale[1] = value,
            Property::Opacity => object.color[3] = value.clamp(0.0, 1.0),
            Property::ColorR => object.color[0] = value.clamp(0.0, 1.0),
            Property::ColorG => object.color[1] = value.clamp(0.0, 1.0),
            Property::ColorB => object.color[2] = value.clamp(0.0, 1.0),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Track {
    pub object: ObjectId,
    pub property: Property,
    pub curve: Curve,
    pub visible: bool,
    pub locked: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Timeline {
    pub fps: u32,
    pub duration: f32,
    pub tracks: Vec<Track>,
}

impl Default for Timeline {
    fn default() -> Self {
        Self {
            fps: 30,
            duration: 5.0,
            tracks: Vec::new(),
        }
    }
}

impl Timeline {
    pub fn set_fps(&mut self, fps: u32) {
        self.fps = fps.clamp(1, 240);
    }

    pub fn set_duration(&mut self, seconds: f32) {
        if seconds.is_finite() {
            self.duration = seconds.max(0.1);
        }
    }

    pub fn frame_duration(&self) -> f32 {
        1.0 / self.fps.max(1) as f32
    }

    pub fn total_frames(&self) -> u32 {
        (self.duration * self.fps as f32).round().max(0.0) as u32
    }

    pub fn frame_to_time(&self, frame: u32) -> f32 {
        frame as f32 * self.frame_duration()
    }

    pub fn time_to_frame(&self, time: f32) -> u32 {
        (time * self.fps as f32).round().max(0.0) as u32
    }

    pub fn snap(&self, time: f32) -> f32 {
        self.frame_to_time(self.time_to_frame(time))
    }

    pub fn track(&self, object: ObjectId, property: Property) -> Option<&Track> {
        self.tracks
            .iter()
            .find(|t| t.object == object && t.property == property)
    }

    pub fn track_mut(&mut self, object: ObjectId, property: Property) -> Option<&mut Track> {
        self.tracks
            .iter_mut()
            .find(|t| t.object == object && t.property == property)
    }

    pub fn ensure_track(&mut self, object: ObjectId, property: Property) -> &mut Track {
        let existing = self
            .tracks
            .iter()
            .position(|t| t.object == object && t.property == property);
        let index = match existing {
            Some(index) => index,
            None => {
                self.tracks.push(Track {
                    object,
                    property,
                    curve: Curve::default(),
                    visible: true,
                    locked: false,
                });
                self.tracks.len() - 1
            }
        };
        &mut self.tracks[index]
    }

    pub fn remove_track(&mut self, object: ObjectId, property: Property) {
        self.tracks
            .retain(|t| !(t.object == object && t.property == property));
    }

    pub fn remove_object(&mut self, object: ObjectId) {
        self.tracks.retain(|t| t.object != object);
    }

    pub fn copy_object_tracks(&mut self, from: ObjectId, to: ObjectId) {
        let copies: Vec<Track> = self
            .tracks
            .iter()
            .filter(|t| t.object == from)
            .cloned()
            .map(|mut t| {
                t.object = to;
                t
            })
            .collect();
        self.tracks.extend(copies);
    }

    pub fn set_key(
        &mut self,
        object: ObjectId,
        property: Property,
        time: f32,
        value: f32,
        easing: Easing,
    ) -> Option<usize> {
        if !time.is_finite() || !value.is_finite() {
            return None;
        }
        let time = self.snap(time);
        let track = self.ensure_track(object, property);
        if track.locked {
            return None;
        }
        track.curve.set_key(time, value, easing)
    }

    pub fn remove_key(&mut self, object: ObjectId, property: Property, index: usize) -> bool {
        match self.track_mut(object, property) {
            Some(track) if !track.locked => track.curve.remove_key(index).is_some(),
            _ => false,
        }
    }

    pub fn move_key(
        &mut self,
        object: ObjectId,
        property: Property,
        index: usize,
        new_time: f32,
    ) -> Option<usize> {
        if !new_time.is_finite() {
            return None;
        }
        let new_time = self.snap(new_time);
        match self.track_mut(object, property) {
            Some(track) if !track.locked => track.curve.move_key(index, new_time),
            _ => None,
        }
    }

    pub fn apply(&self, objects: &mut [Object], time: f32) {
        for track in self.tracks.iter().filter(|t| t.visible) {
            let Some(value) = track.curve.evaluate(time) else {
                continue;
            };
            if let Some(object) = objects.iter_mut().find(|o| o.id == track.object) {
                track.property.write(object, value);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::object::Shape;
    use crate::core::scene::Scene;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    fn scene_with_cube() -> (Scene, ObjectId) {
        let mut scene = Scene::new();
        let id = scene.add(
            "Cube",
            Shape::Rectangle {
                width: 100.0,
                height: 100.0,
            },
            [0.0, 0.0],
        );
        (scene, id)
    }

    #[test]
    fn keys_are_snapped_to_frames() {
        let (mut scene, id) = scene_with_cube();
        scene
            .timeline
            .set_key(id, Property::PositionX, 0.52, 1.0, Easing::Linear);
        let track = scene.timeline.track(id, Property::PositionX).unwrap();
        assert!(close(track.curve.keys()[0].time, 16.0 / 30.0));
    }

    #[test]
    fn apply_interpolates_position() {
        let (mut scene, id) = scene_with_cube();
        scene
            .timeline
            .set_key(id, Property::PositionX, 0.0, 0.0, Easing::Linear);
        scene
            .timeline
            .set_key(id, Property::PositionX, 1.0, 300.0, Easing::Linear);
        scene.apply_timeline(0.5);
        assert!(close(scene.get(id).unwrap().transform.position[0], 150.0));
    }

    #[test]
    fn opacity_and_color_are_clamped() {
        let (mut scene, id) = scene_with_cube();
        scene
            .timeline
            .set_key(id, Property::Opacity, 0.0, 2.0, Easing::Linear);
        scene
            .timeline
            .set_key(id, Property::ColorR, 0.0, -1.0, Easing::Linear);
        scene.apply_timeline(0.0);
        let object = scene.get(id).unwrap();
        assert_eq!(object.color[3], 1.0);
        assert_eq!(object.color[0], 0.0);
    }

    #[test]
    fn hidden_track_is_skipped() {
        let (mut scene, id) = scene_with_cube();
        scene
            .timeline
            .set_key(id, Property::PositionY, 0.0, 50.0, Easing::Linear);
        scene
            .timeline
            .track_mut(id, Property::PositionY)
            .unwrap()
            .visible = false;
        scene.apply_timeline(0.0);
        assert_eq!(scene.get(id).unwrap().transform.position[1], 0.0);
    }

    #[test]
    fn locked_track_rejects_edits() {
        let (mut scene, id) = scene_with_cube();
        scene
            .timeline
            .set_key(id, Property::PositionX, 0.0, 1.0, Easing::Linear);
        scene.timeline.track_mut(id, Property::PositionX).unwrap().locked = true;

        assert_eq!(
            scene
                .timeline
                .set_key(id, Property::PositionX, 1.0, 2.0, Easing::Linear),
            None
        );
        assert!(!scene.timeline.remove_key(id, Property::PositionX, 0));
        assert_eq!(scene.timeline.move_key(id, Property::PositionX, 0, 1.0), None);
        let track = scene.timeline.track(id, Property::PositionX).unwrap();
        assert_eq!(track.curve.len(), 1);
        assert_eq!(track.curve.keys()[0].time, 0.0);
    }

    #[test]
    fn removing_object_removes_its_tracks() {
        let (mut scene, id) = scene_with_cube();
        scene
            .timeline
            .set_key(id, Property::PositionX, 0.0, 1.0, Easing::Linear);
        scene
            .timeline
            .set_key(id, Property::Opacity, 0.0, 1.0, Easing::Linear);
        scene.remove(id);
        assert!(scene.timeline.tracks.is_empty());
    }

    #[test]
    fn duplicating_object_copies_its_tracks() {
        let (mut scene, id) = scene_with_cube();
        scene
            .timeline
            .set_key(id, Property::PositionX, 0.0, 1.0, Easing::Linear);
        let copy = scene.duplicate(id).unwrap();
        assert_eq!(scene.timeline.tracks.len(), 2);
        assert!(scene.timeline.track(copy, Property::PositionX).is_some());
        assert!(scene.timeline.track(id, Property::PositionX).is_some());
    }

    #[test]
    fn frame_conversion_follows_fps() {
        let mut timeline = Timeline::default();
        timeline.set_fps(24);
        assert!(close(timeline.frame_to_time(24), 1.0));
        assert_eq!(timeline.time_to_frame(0.5), 12);
        assert_eq!(timeline.total_frames(), 120);
        timeline.set_fps(0);
        assert_eq!(timeline.fps, 1);
        timeline.set_fps(1000);
        assert_eq!(timeline.fps, 240);
    }

    #[test]
    fn move_key_snaps_to_frames() {
        let (mut scene, id) = scene_with_cube();
        scene
            .timeline
            .set_key(id, Property::PositionX, 0.0, 1.0, Easing::Linear);
        let index = scene
            .timeline
            .move_key(id, Property::PositionX, 0, 0.52)
            .unwrap();
        let track = scene.timeline.track(id, Property::PositionX).unwrap();
        assert!(close(track.curve.keys()[index].time, 16.0 / 30.0));
    }

    #[test]
    fn non_finite_value_creates_no_track() {
        let (mut scene, id) = scene_with_cube();
        assert_eq!(
            scene
                .timeline
                .set_key(id, Property::Rotation, 0.0, f32::NAN, Easing::Linear),
            None
        );
        assert!(scene.timeline.tracks.is_empty());
    }
}
