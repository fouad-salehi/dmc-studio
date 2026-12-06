use serde::{Deserialize, Serialize};

use super::camera::{SceneCamera, CAMERA_ID};
use super::effects::{SceneEffects, EFFECTS_ID};
use super::lighting::{SceneLighting, LIGHTING_ID};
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
    CameraX,
    CameraY,
    CameraZoom,
    CameraRotation,
    CameraShake,
    Fade,
    Flash,
    ShadowOpacity,
    ShadowAngle,
    ShadowDistance,
    ShadowSoftness,
    GlowBoost,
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

    pub const CAMERA: [Property; 5] = [
        Property::CameraX,
        Property::CameraY,
        Property::CameraZoom,
        Property::CameraRotation,
        Property::CameraShake,
    ];

    pub const EFFECTS: [Property; 2] = [Property::Fade, Property::Flash];

    pub const LIGHTING: [Property; 5] = [
        Property::ShadowOpacity,
        Property::ShadowAngle,
        Property::ShadowDistance,
        Property::ShadowSoftness,
        Property::GlowBoost,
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
            Property::CameraX => "Camera X",
            Property::CameraY => "Camera Y",
            Property::CameraZoom => "Camera Zoom",
            Property::CameraRotation => "Camera Rotation",
            Property::CameraShake => "Camera Shake",
            Property::Fade => "Fade",
            Property::Flash => "Flash",
            Property::ShadowOpacity => "Shadow Opacity",
            Property::ShadowAngle => "Shadow Angle",
            Property::ShadowDistance => "Shadow Distance",
            Property::ShadowSoftness => "Shadow Softness",
            Property::GlowBoost => "Glow Boost",
        }
    }

    pub fn is_camera(self) -> bool {
        matches!(
            self,
            Property::CameraX
                | Property::CameraY
                | Property::CameraZoom
                | Property::CameraRotation
                | Property::CameraShake
        )
    }

    pub fn is_effects(self) -> bool {
        matches!(self, Property::Fade | Property::Flash)
    }

    pub fn is_lighting(self) -> bool {
        matches!(
            self,
            Property::ShadowOpacity
                | Property::ShadowAngle
                | Property::ShadowDistance
                | Property::ShadowSoftness
                | Property::GlowBoost
        )
    }

    pub fn affects_physics(self) -> bool {
        matches!(
            self,
            Property::PositionX
                | Property::PositionY
                | Property::Rotation
                | Property::ScaleX
                | Property::ScaleY
        )
    }

    pub fn drives_body(self) -> bool {
        matches!(
            self,
            Property::PositionX | Property::PositionY | Property::Rotation
        )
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
            Property::CameraX
            | Property::CameraY
            | Property::CameraZoom
            | Property::CameraRotation
            | Property::CameraShake
            | Property::Fade
            | Property::Flash
            | Property::ShadowOpacity
            | Property::ShadowAngle
            | Property::ShadowDistance
            | Property::ShadowSoftness
            | Property::GlowBoost => 0.0,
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
            Property::CameraX
            | Property::CameraY
            | Property::CameraZoom
            | Property::CameraRotation
            | Property::CameraShake
            | Property::Fade
            | Property::Flash
            | Property::ShadowOpacity
            | Property::ShadowAngle
            | Property::ShadowDistance
            | Property::ShadowSoftness
            | Property::GlowBoost => {}
        }
    }

    pub fn read_camera(self, camera: &SceneCamera) -> f32 {
        match self {
            Property::CameraX => camera.position[0],
            Property::CameraY => camera.position[1],
            Property::CameraZoom => camera.zoom,
            Property::CameraRotation => camera.rotation,
            Property::CameraShake => camera.shake,
            _ => 0.0,
        }
    }

    pub fn write_camera(self, camera: &mut SceneCamera, value: f32) {
        match self {
            Property::CameraX => camera.position[0] = value,
            Property::CameraY => camera.position[1] = value,
            Property::CameraZoom => camera.zoom = value.clamp(0.05, 20.0),
            Property::CameraRotation => camera.rotation = value,
            Property::CameraShake => camera.shake = value.max(0.0),
            _ => {}
        }
    }

    pub fn read_effects(self, effects: &SceneEffects) -> f32 {
        match self {
            Property::Fade => effects.fade,
            Property::Flash => effects.flash,
            _ => 0.0,
        }
    }

    pub fn write_effects(self, effects: &mut SceneEffects, value: f32) {
        match self {
            Property::Fade => effects.fade = value.clamp(0.0, 1.0),
            Property::Flash => effects.flash = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    pub fn read_lighting(self, lighting: &SceneLighting) -> f32 {
        match self {
            Property::ShadowOpacity => lighting.shadow_opacity,
            Property::ShadowAngle => lighting.shadow_angle,
            Property::ShadowDistance => lighting.shadow_distance,
            Property::ShadowSoftness => lighting.shadow_softness,
            Property::GlowBoost => lighting.glow_boost,
            _ => 0.0,
        }
    }

    pub fn write_lighting(self, lighting: &mut SceneLighting, value: f32) {
        match self {
            Property::ShadowOpacity => lighting.shadow_opacity = value.clamp(0.0, 1.0),
            Property::ShadowAngle => lighting.shadow_angle = value,
            Property::ShadowDistance => lighting.shadow_distance = value.clamp(0.0, 500.0),
            Property::ShadowSoftness => lighting.shadow_softness = value.clamp(0.0, 200.0),
            Property::GlowBoost => lighting.glow_boost = value.clamp(0.0, 3.0),
            _ => {}
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControlSource {
    #[default]
    Keyframes,
    Physics,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Track {
    pub object: ObjectId,
    pub property: Property,
    pub curve: Curve,
    pub visible: bool,
    pub locked: bool,
    pub source: ControlSource,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImpulseEvent {
    pub time: f32,
    pub target: Option<ObjectId>,
    pub impulse: [f32; 2],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Timeline {
    pub fps: u32,
    pub duration: f32,
    pub tracks: Vec<Track>,
    pub impulses: Vec<ImpulseEvent>,
}

impl Default for Timeline {
    fn default() -> Self {
        Self {
            fps: 30,
            duration: 5.0,
            tracks: Vec::new(),
            impulses: Vec::new(),
        }
    }
}

fn is_special(id: ObjectId) -> bool {
    id == CAMERA_ID || id == EFFECTS_ID || id == LIGHTING_ID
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
                    source: ControlSource::Keyframes,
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
        self.impulses.retain(|e| e.target != Some(object));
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

    pub fn drives_transform(&self, object: ObjectId) -> bool {
        self.tracks.iter().any(|t| {
            t.object == object
                && t.visible
                && t.source == ControlSource::Keyframes
                && t.property.drives_body()
                && !t.curve.is_empty()
        })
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

    pub fn set_easing(
        &mut self,
        object: ObjectId,
        property: Property,
        index: usize,
        easing: Easing,
    ) -> bool {
        match self.track_mut(object, property) {
            Some(track) if !track.locked => track.curve.set_easing(index, easing),
            _ => false,
        }
    }

    pub fn add_impulse(&mut self, time: f32, target: Option<ObjectId>, impulse: [f32; 2]) -> bool {
        if !time.is_finite() || !impulse[0].is_finite() || !impulse[1].is_finite() {
            return false;
        }
        let time = self.snap(time.max(0.0));
        let index = self.impulses.partition_point(|e| e.time <= time);
        self.impulses.insert(
            index,
            ImpulseEvent {
                time,
                target,
                impulse,
            },
        );
        true
    }

    pub fn remove_impulse(&mut self, index: usize) -> bool {
        if index < self.impulses.len() {
            self.impulses.remove(index);
            true
        } else {
            false
        }
    }

    pub fn impulses_in(&self, from: f32, to: f32) -> impl Iterator<Item = &ImpulseEvent> + '_ {
        self.impulses
            .iter()
            .filter(move |e| e.time >= from && e.time < to)
    }

    pub fn apply(&self, objects: &mut [Object], time: f32) {
        self.apply_where(objects, time, |_| true);
    }

    pub fn apply_visual(&self, objects: &mut [Object], time: f32) {
        self.apply_where(objects, time, |property| !property.affects_physics());
    }

    pub fn apply_camera(&self, camera: &mut SceneCamera, time: f32) {
        for track in self
            .tracks
            .iter()
            .filter(|t| t.visible && t.object == CAMERA_ID)
        {
            if let Some(value) = track.curve.evaluate(time) {
                track.property.write_camera(camera, value);
            }
        }
    }

    pub fn apply_effects(&self, effects: &mut SceneEffects, time: f32) {
        for track in self
            .tracks
            .iter()
            .filter(|t| t.visible && t.object == EFFECTS_ID)
        {
            if let Some(value) = track.curve.evaluate(time) {
                track.property.write_effects(effects, value);
            }
        }
    }

    pub fn apply_lighting(&self, lighting: &mut SceneLighting, time: f32) {
        for track in self
            .tracks
            .iter()
            .filter(|t| t.visible && t.object == LIGHTING_ID)
        {
            if let Some(value) = track.curve.evaluate(time) {
                track.property.write_lighting(lighting, value);
            }
        }
    }

    fn apply_where(&self, objects: &mut [Object], time: f32, include: impl Fn(Property) -> bool) {
        for track in self
            .tracks
            .iter()
            .filter(|t| t.visible && !is_special(t.object) && include(t.property))
        {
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
        assert!(!scene
            .timeline
            .set_easing(id, Property::PositionX, 0, Easing::Bounce));
        let track = scene.timeline.track(id, Property::PositionX).unwrap();
        assert_eq!(track.curve.len(), 1);
        assert_eq!(track.curve.keys()[0].time, 0.0);
        assert_eq!(track.curve.keys()[0].easing, Easing::Linear);
    }

    #[test]
    fn set_easing_changes_unlocked_key() {
        let (mut scene, id) = scene_with_cube();
        scene
            .timeline
            .set_key(id, Property::PositionX, 0.0, 1.0, Easing::Linear);
        assert!(scene
            .timeline
            .set_easing(id, Property::PositionX, 0, Easing::Bounce));
        let track = scene.timeline.track(id, Property::PositionX).unwrap();
        assert_eq!(track.curve.keys()[0].easing, Easing::Bounce);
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

    #[test]
    fn visual_apply_skips_physics_properties() {
        let (mut scene, id) = scene_with_cube();
        scene
            .timeline
            .set_key(id, Property::PositionX, 0.0, 100.0, Easing::Linear);
        scene
            .timeline
            .set_key(id, Property::Opacity, 0.0, 0.25, Easing::Linear);
        scene.apply_timeline_visual(0.0);
        let object = scene.get(id).unwrap();
        assert_eq!(object.transform.position[0], 0.0);
        assert_eq!(object.color[3], 0.25);
    }

    #[test]
    fn physics_properties_are_classified() {
        assert!(Property::PositionX.affects_physics());
        assert!(Property::Rotation.affects_physics());
        assert!(Property::ScaleY.affects_physics());
        assert!(!Property::Opacity.affects_physics());
        assert!(!Property::ColorR.affects_physics());
        assert!(Property::PositionY.drives_body());
        assert!(!Property::ScaleX.drives_body());
    }

    #[test]
    fn impulses_fire_in_half_open_windows() {
        let mut timeline = Timeline::default();
        timeline.add_impulse(0.0, None, [1.0, 0.0]);
        timeline.add_impulse(1.0, None, [2.0, 0.0]);
        let first: Vec<f32> = timeline
            .impulses_in(0.0, 1.0)
            .map(|e| e.impulse[0])
            .collect();
        let second: Vec<f32> = timeline
            .impulses_in(1.0, 2.0)
            .map(|e| e.impulse[0])
            .collect();
        assert_eq!(first, vec![1.0]);
        assert_eq!(second, vec![2.0]);
    }

    #[test]
    fn impulses_stay_sorted_and_snapped() {
        let mut timeline = Timeline::default();
        timeline.add_impulse(2.0, None, [0.0, 0.0]);
        timeline.add_impulse(0.52, None, [0.0, 0.0]);
        assert!(close(timeline.impulses[0].time, 16.0 / 30.0));
        assert!(close(timeline.impulses[1].time, 2.0));
        assert!(!timeline.add_impulse(f32::NAN, None, [0.0, 0.0]));
        assert!(timeline.remove_impulse(0));
        assert!(!timeline.remove_impulse(5));
    }

    #[test]
    fn removing_object_removes_its_impulses() {
        let (mut scene, id) = scene_with_cube();
        scene.timeline.add_impulse(0.0, Some(id), [1.0, 0.0]);
        scene.timeline.add_impulse(0.0, None, [1.0, 0.0]);
        scene.remove(id);
        assert_eq!(scene.timeline.impulses.len(), 1);
        assert_eq!(scene.timeline.impulses[0].target, None);
    }

    #[test]
    fn only_visible_keyframed_body_tracks_drive_the_transform() {
        let (mut scene, id) = scene_with_cube();
        assert!(!scene.timeline.drives_transform(id));

        scene
            .timeline
            .set_key(id, Property::Opacity, 0.0, 1.0, Easing::Linear);
        assert!(!scene.timeline.drives_transform(id));

        scene
            .timeline
            .set_key(id, Property::PositionX, 0.0, 1.0, Easing::Linear);
        assert!(scene.timeline.drives_transform(id));

        scene.timeline.track_mut(id, Property::PositionX).unwrap().source = ControlSource::Physics;
        assert!(!scene.timeline.drives_transform(id));

        let track = scene.timeline.track_mut(id, Property::PositionX).unwrap();
        track.source = ControlSource::Keyframes;
        track.visible = false;
        assert!(!scene.timeline.drives_transform(id));
    }

    #[test]
    fn camera_tracks_drive_the_scene_camera() {
        let (mut scene, _) = scene_with_cube();
        scene
            .timeline
            .set_key(CAMERA_ID, Property::CameraX, 0.0, 0.0, Easing::Linear);
        scene
            .timeline
            .set_key(CAMERA_ID, Property::CameraX, 1.0, 100.0, Easing::Linear);
        scene.apply_timeline(0.5);
        assert!(close(scene.camera.position[0], 50.0));
    }

    #[test]
    fn camera_values_are_clamped() {
        let (mut scene, _) = scene_with_cube();
        scene
            .timeline
            .set_key(CAMERA_ID, Property::CameraZoom, 0.0, 100.0, Easing::Linear);
        scene
            .timeline
            .set_key(CAMERA_ID, Property::CameraShake, 0.0, -5.0, Easing::Linear);
        scene.apply_timeline_visual(0.0);
        assert_eq!(scene.camera.zoom, 20.0);
        assert_eq!(scene.camera.shake, 0.0);
    }

    #[test]
    fn camera_tracks_do_not_touch_objects() {
        let (mut scene, id) = scene_with_cube();
        scene
            .timeline
            .set_key(CAMERA_ID, Property::CameraY, 0.0, 500.0, Easing::Linear);
        scene.apply_timeline(0.0);
        assert_eq!(scene.get(id).unwrap().transform.position, [0.0, 0.0]);
    }

    #[test]
    fn hidden_camera_track_is_skipped() {
        let (mut scene, _) = scene_with_cube();
        scene
            .timeline
            .set_key(CAMERA_ID, Property::CameraX, 0.0, 80.0, Easing::Linear);
        scene
            .timeline
            .track_mut(CAMERA_ID, Property::CameraX)
            .unwrap()
            .visible = false;
        scene.apply_timeline(0.0);
        assert_eq!(scene.camera.position[0], 0.0);
    }

    #[test]
    fn camera_cannot_be_removed() {
        let (mut scene, _) = scene_with_cube();
        scene
            .timeline
            .set_key(CAMERA_ID, Property::CameraX, 0.0, 1.0, Easing::Linear);
        scene.remove(CAMERA_ID);
        assert_eq!(scene.timeline.tracks.len(), 1);
    }

    #[test]
    fn removing_followed_object_clears_follow() {
        let (mut scene, id) = scene_with_cube();
        scene.camera.follow = Some(id);
        scene.remove(id);
        assert_eq!(scene.camera.follow, None);
    }

    #[test]
    fn read_property_covers_objects_and_camera() {
        let (mut scene, id) = scene_with_cube();
        scene.camera.zoom = 2.0;
        assert_eq!(scene.read_property(CAMERA_ID, Property::CameraZoom), Some(2.0));
        assert_eq!(scene.read_property(id, Property::PositionX), Some(0.0));
        assert_eq!(scene.read_property(999, Property::PositionX), None);
    }

    #[test]
    fn camera_properties_are_classified() {
        for property in Property::CAMERA {
            assert!(property.is_camera());
            assert!(!property.is_effects());
            assert!(!property.is_lighting());
            assert!(!property.affects_physics());
            assert!(!property.drives_body());
        }
        for property in Property::ALL {
            assert!(!property.is_camera());
            assert!(!property.is_effects());
            assert!(!property.is_lighting());
        }
    }

    #[test]
    fn effects_tracks_drive_the_scene_effects() {
        let (mut scene, _) = scene_with_cube();
        scene
            .timeline
            .set_key(EFFECTS_ID, Property::Fade, 0.0, 1.0, Easing::Linear);
        scene
            .timeline
            .set_key(EFFECTS_ID, Property::Fade, 1.0, 0.0, Easing::Linear);
        scene.apply_timeline_visual(0.5);
        assert!(close(scene.effects.fade, 0.5));
    }

    #[test]
    fn effects_values_are_clamped() {
        let (mut scene, _) = scene_with_cube();
        scene
            .timeline
            .set_key(EFFECTS_ID, Property::Flash, 0.0, 7.0, Easing::Linear);
        scene
            .timeline
            .set_key(EFFECTS_ID, Property::Fade, 0.0, -3.0, Easing::Linear);
        scene.apply_timeline(0.0);
        assert_eq!(scene.effects.flash, 1.0);
        assert_eq!(scene.effects.fade, 0.0);
    }

    #[test]
    fn effects_tracks_do_not_touch_objects_or_camera() {
        let (mut scene, id) = scene_with_cube();
        scene
            .timeline
            .set_key(EFFECTS_ID, Property::Flash, 0.0, 1.0, Easing::Linear);
        scene.apply_timeline(0.0);
        assert_eq!(scene.get(id).unwrap().color[3], 1.0);
        assert_eq!(scene.camera.shake, 0.0);
    }

    #[test]
    fn hidden_effects_track_is_skipped() {
        let (mut scene, _) = scene_with_cube();
        scene
            .timeline
            .set_key(EFFECTS_ID, Property::Fade, 0.0, 1.0, Easing::Linear);
        scene
            .timeline
            .track_mut(EFFECTS_ID, Property::Fade)
            .unwrap()
            .visible = false;
        scene.apply_timeline(0.0);
        assert_eq!(scene.effects.fade, 0.0);
    }

    #[test]
    fn effects_entry_cannot_be_removed() {
        let (mut scene, _) = scene_with_cube();
        scene
            .timeline
            .set_key(EFFECTS_ID, Property::Fade, 0.0, 1.0, Easing::Linear);
        scene.remove(EFFECTS_ID);
        assert_eq!(scene.timeline.tracks.len(), 1);
    }

    #[test]
    fn read_property_covers_effects() {
        let (mut scene, _) = scene_with_cube();
        scene.effects.flash = 0.75;
        assert_eq!(scene.read_property(EFFECTS_ID, Property::Flash), Some(0.75));
        assert_eq!(scene.read_property(EFFECTS_ID, Property::Fade), Some(0.0));
    }

    #[test]
    fn effects_properties_are_classified() {
        for property in Property::EFFECTS {
            assert!(property.is_effects());
            assert!(!property.is_camera());
            assert!(!property.is_lighting());
            assert!(!property.affects_physics());
            assert!(!property.drives_body());
        }
    }

    #[test]
    fn lighting_tracks_drive_the_scene_lighting() {
        let (mut scene, _) = scene_with_cube();
        scene
            .timeline
            .set_key(LIGHTING_ID, Property::ShadowAngle, 0.0, 0.0, Easing::Linear);
        scene
            .timeline
            .set_key(LIGHTING_ID, Property::ShadowAngle, 1.0, 90.0, Easing::Linear);
        scene.apply_timeline_visual(0.5);
        assert!(close(scene.lighting.shadow_angle, 45.0));
    }

    #[test]
    fn lighting_values_are_clamped() {
        let (mut scene, _) = scene_with_cube();
        scene
            .timeline
            .set_key(LIGHTING_ID, Property::ShadowOpacity, 0.0, 5.0, Easing::Linear);
        scene
            .timeline
            .set_key(LIGHTING_ID, Property::GlowBoost, 0.0, 100.0, Easing::Linear);
        scene
            .timeline
            .set_key(LIGHTING_ID, Property::ShadowSoftness, 0.0, -4.0, Easing::Linear);
        scene.apply_timeline(0.0);
        assert_eq!(scene.lighting.shadow_opacity, 1.0);
        assert_eq!(scene.lighting.glow_boost, 3.0);
        assert_eq!(scene.lighting.shadow_softness, 0.0);
    }

    #[test]
    fn lighting_tracks_do_not_touch_other_parts() {
        let (mut scene, id) = scene_with_cube();
        scene
            .timeline
            .set_key(LIGHTING_ID, Property::ShadowDistance, 0.0, 99.0, Easing::Linear);
        scene.apply_timeline(0.0);
        assert_eq!(scene.get(id).unwrap().transform.position, [0.0, 0.0]);
        assert_eq!(scene.camera.position, [0.0, 0.0]);
        assert_eq!(scene.effects.fade, 0.0);
    }

    #[test]
    fn hidden_lighting_track_is_skipped() {
        let (mut scene, _) = scene_with_cube();
        scene
            .timeline
            .set_key(LIGHTING_ID, Property::ShadowOpacity, 0.0, 0.9, Easing::Linear);
        scene
            .timeline
            .track_mut(LIGHTING_ID, Property::ShadowOpacity)
            .unwrap()
            .visible = false;
        scene.apply_timeline(0.0);
        assert_eq!(scene.lighting.shadow_opacity, 0.5);
    }

    #[test]
    fn lighting_entry_cannot_be_removed() {
        let (mut scene, _) = scene_with_cube();
        scene
            .timeline
            .set_key(LIGHTING_ID, Property::GlowBoost, 0.0, 2.0, Easing::Linear);
        scene.remove(LIGHTING_ID);
        assert_eq!(scene.timeline.tracks.len(), 1);
    }

    #[test]
    fn read_property_covers_lighting() {
        let (mut scene, _) = scene_with_cube();
        scene.lighting.glow_boost = 2.0;
        assert_eq!(scene.read_property(LIGHTING_ID, Property::GlowBoost), Some(2.0));
        assert_eq!(scene.read_property(LIGHTING_ID, Property::ShadowOpacity), Some(0.5));
    }

    #[test]
    fn lighting_properties_are_classified() {
        for property in Property::LIGHTING {
            assert!(property.is_lighting());
            assert!(!property.is_camera());
            assert!(!property.is_effects());
            assert!(!property.affects_physics());
            assert!(!property.drives_body());
        }
    }
}