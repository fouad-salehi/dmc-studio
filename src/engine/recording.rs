use super::{follow_target, smooth_follow};
use crate::core::object::ObjectId;
use crate::core::scene::Scene;
use crate::physics::{PhysicsWorld, FIXED_DT};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub position: [f32; 2],
    pub rotation: f32,
}

pub struct Recording {
    ids: Vec<ObjectId>,
    poses: Vec<Vec<Pose>>,
    follow: Vec<Option<[f32; 2]>>,
}

fn snapshot(scene: &Scene) -> Vec<Pose> {
    scene
        .objects
        .iter()
        .map(|o| Pose {
            position: o.transform.position,
            rotation: o.transform.rotation,
        })
        .collect()
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn lerp_angle(a: f32, b: f32, t: f32) -> f32 {
    let mut difference = (b - a) % 360.0;
    if difference > 180.0 {
        difference -= 360.0;
    } else if difference < -180.0 {
        difference += 360.0;
    }
    a + difference * t
}

pub fn simulate(scene: &Scene, duration: f32) -> Recording {
    let mut work = scene.clone();
    work.apply_timeline(0.0);
    let mut world = PhysicsWorld::new(&work);
    let steps = (duration.max(0.0) / FIXED_DT).ceil() as usize;
    let ids: Vec<ObjectId> = work.objects.iter().map(|o| o.id).collect();

    let mut poses = vec![snapshot(&work)];
    let mut point = follow_target(&work);
    let mut follow = vec![point];

    for step in 0..steps {
        let from = step as f32 * FIXED_DT;
        let to = (step + 1) as f32 * FIXED_DT;

        for event in work.timeline.impulses_in(from, to) {
            world.apply_impulse(event.target, event.impulse);
        }
        world.drive(&work.timeline, to);
        world.step();
        world.write_back(&mut work);
        work.apply_timeline_visual(to);

        point = smooth_follow(point, follow_target(&work), work.camera.follow_smoothing);
        poses.push(snapshot(&work));
        follow.push(point);
    }

    Recording { ids, poses, follow }
}

impl Recording {
    pub fn duration(&self) -> f32 {
        self.poses.len().saturating_sub(1) as f32 * FIXED_DT
    }

    fn locate(&self, time: f32) -> (usize, f32) {
        let last = self.poses.len().saturating_sub(1);
        let position = if time.is_finite() {
            time.max(0.0) / FIXED_DT
        } else {
            0.0
        };
        let index = (position.floor() as usize).min(last);
        let fraction = if index >= last {
            0.0
        } else {
            (position - index as f32).clamp(0.0, 1.0)
        };
        (index, fraction)
    }

    pub fn apply(&self, scene: &mut Scene, time: f32) {
        if self.poses.is_empty() {
            return;
        }
        let (index, fraction) = self.locate(time);
        let next = (index + 1).min(self.poses.len() - 1);
        let a = &self.poses[index];
        let b = &self.poses[next];

        for (slot, id) in self.ids.iter().enumerate() {
            let Some(object) = scene.get_mut(*id) else {
                continue;
            };
            let from = a[slot];
            let to = b[slot];
            object.transform.position = [
                lerp(from.position[0], to.position[0], fraction),
                lerp(from.position[1], to.position[1], fraction),
            ];
            object.transform.rotation = lerp_angle(from.rotation, to.rotation, fraction);
        }
    }

    pub fn follow_at(&self, time: f32) -> Option<[f32; 2]> {
        if self.follow.is_empty() {
            return None;
        }
        let (index, fraction) = self.locate(time);
        let next = (index + 1).min(self.follow.len() - 1);
        match (self.follow[index], self.follow[next]) {
            (Some(a), Some(b)) => Some([lerp(a[0], b[0], fraction), lerp(a[1], b[1], fraction)]),
            (value, _) => value,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::body::BodyType;
    use crate::core::object::Shape;

    fn close(a: f32, b: f32, tolerance: f32) -> bool {
        (a - b).abs() < tolerance
    }

    fn scene_with_cube() -> (Scene, ObjectId) {
        let mut scene = Scene::new();
        let id = scene.add(
            "Cube",
            Shape::Rectangle { width: 100.0, height: 100.0 },
            [0.0, 0.0],
        );
        (scene, id)
    }

    #[test]
    fn falling_cube_follows_gravity() {
        let (scene, id) = scene_with_cube();
        let recording = simulate(&scene, 1.0);
        let mut at_half = scene.clone();
        recording.apply(&mut at_half, 0.5);
        let y = at_half.get(id).unwrap().transform.position[1];
        assert!(close(y, 122.5, 10.0), "y = {y}");
    }

    #[test]
    fn recording_covers_the_requested_duration() {
        let (scene, _) = scene_with_cube();
        let recording = simulate(&scene, 1.0);
        assert!(recording.poses.len() >= 61);
        assert!(recording.duration() >= 1.0);
    }

    #[test]
    fn static_bodies_do_not_move() {
        let (mut scene, id) = scene_with_cube();
        scene.get_mut(id).unwrap().physics.body_type = BodyType::Static;
        let recording = simulate(&scene, 1.0);
        let mut later = scene.clone();
        recording.apply(&mut later, 0.8);
        assert_eq!(later.get(id).unwrap().transform.position, [0.0, 0.0]);
    }

    #[test]
    fn times_between_steps_are_interpolated() {
        let (scene, id) = scene_with_cube();
        let recording = simulate(&scene, 1.0);
        let slot = 0;
        let a = recording.poses[10][slot].position[1];
        let b = recording.poses[11][slot].position[1];
        let mut sample = scene.clone();
        recording.apply(&mut sample, 10.5 * FIXED_DT);
        let y = sample.get(id).unwrap().transform.position[1];
        assert!(close(y, (a + b) * 0.5, 0.01), "y = {y}");
    }

    #[test]
    fn times_after_the_end_hold_the_last_pose() {
        let (scene, id) = scene_with_cube();
        let recording = simulate(&scene, 0.5);
        let last = recording.poses.last().unwrap()[0].position;
        let mut sample = scene.clone();
        recording.apply(&mut sample, 1000.0);
        assert_eq!(sample.get(id).unwrap().transform.position, last);
    }

    #[test]
    fn simulation_is_deterministic() {
        let (scene, _) = scene_with_cube();
        let a = simulate(&scene, 1.0);
        let b = simulate(&scene, 1.0);
        assert_eq!(a.poses, b.poses);
        assert_eq!(a.follow, b.follow);
    }

    #[test]
    fn timed_impulses_are_replayed() {
        let (mut scene, id) = scene_with_cube();
        scene.gravity = [0.0, 0.0];
        scene.timeline.add_impulse(1.0, None, [100.0, 0.0]);
        let recording = simulate(&scene, 2.0);

        let mut early = scene.clone();
        recording.apply(&mut early, 0.9);
        assert!(early.get(id).unwrap().transform.position[0].abs() < 1.0);

        let mut late = scene.clone();
        recording.apply(&mut late, 2.0);
        let x = late.get(id).unwrap().transform.position[0];
        assert!(close(x, 100.0, 8.0), "x = {x}");
    }

    #[test]
    fn smoothed_follow_trails_the_target() {
        let (mut scene, id) = scene_with_cube();
        scene.gravity = [0.0, 0.0];
        scene.get_mut(id).unwrap().physics.linear_velocity = [100.0, 0.0];
        scene.camera.follow = Some(id);
        scene.camera.follow_smoothing = 0.5;
        let recording = simulate(&scene, 2.0);

        let mut sample = scene.clone();
        recording.apply(&mut sample, 2.0);
        let target = sample.get(id).unwrap().transform.position[0];
        let follow = recording.follow_at(2.0).unwrap()[0];
        assert!(follow > 100.0, "follow = {follow}");
        assert!(follow < target - 5.0, "follow = {follow}, target = {target}");
    }

    #[test]
    fn angles_take_the_short_way_round() {
        let halfway = lerp_angle(179.0, -179.0, 0.5);
        let normalized = ((halfway % 360.0) + 360.0) % 360.0;
        assert!(close(normalized, 180.0, 0.01), "halfway = {halfway}");
    }
}