use std::f32::consts::PI;

use rapier2d::prelude::*;

use crate::core::body::BodyType;
use crate::core::object::{Object, ObjectId, Shape};
use crate::core::scene::Scene;
use crate::core::timeline::{ControlSource, Property, Timeline};

pub const PIXELS_PER_METER: f32 = 100.0;
pub const FIXED_DT: f32 = 1.0 / 60.0;

const PPM: f32 = PIXELS_PER_METER;

pub struct PhysicsWorld {
    gravity: Vector<Real>,
    params: IntegrationParameters,
    pipeline: PhysicsPipeline,
    islands: IslandManager,
    broad_phase: DefaultBroadPhase,
    narrow_phase: NarrowPhase,
    bodies: RigidBodySet,
    colliders: ColliderSet,
    impulse_joints: ImpulseJointSet,
    multibody_joints: MultibodyJointSet,
    ccd: CCDSolver,
    handles: Vec<(ObjectId, RigidBodyHandle)>,
    driven: Vec<(ObjectId, RigidBodyHandle)>,
}

fn keyed_value(
    timeline: &Timeline,
    object: ObjectId,
    property: Property,
    time: f32,
) -> Option<f32> {
    timeline
        .track(object, property)
        .filter(|t| t.visible && t.source == ControlSource::Keyframes)
        .and_then(|t| t.curve.evaluate(time))
}

impl PhysicsWorld {
    pub fn new(scene: &Scene) -> Self {
        let mut params = IntegrationParameters::default();
        params.dt = FIXED_DT;

        let mut world = Self {
            gravity: vector![scene.gravity[0] / PPM, scene.gravity[1] / PPM],
            params,
            pipeline: PhysicsPipeline::new(),
            islands: IslandManager::new(),
            broad_phase: DefaultBroadPhase::new(),
            narrow_phase: NarrowPhase::new(),
            bodies: RigidBodySet::new(),
            colliders: ColliderSet::new(),
            impulse_joints: ImpulseJointSet::new(),
            multibody_joints: MultibodyJointSet::new(),
            ccd: CCDSolver::new(),
            handles: Vec::new(),
            driven: Vec::new(),
        };

        for obj in &scene.objects {
            let driven = scene.timeline.drives_transform(obj.id);
            world.add_object(obj, driven);
        }

        world
    }

    fn add_object(&mut self, obj: &Object, driven: bool) {
        let p = &obj.physics;
        let t = &obj.transform;
        let visual_only = obj.is_visual_only();

        let body_type = if visual_only && p.body_type == BodyType::Dynamic {
            BodyType::Static
        } else {
            p.body_type
        };

        let builder = match (body_type, driven) {
            (BodyType::Dynamic, _) => RigidBodyBuilder::dynamic(),
            (BodyType::Kinematic, _) | (BodyType::Static, true) => {
                RigidBodyBuilder::kinematic_velocity_based()
            }
            (BodyType::Static, false) => RigidBodyBuilder::fixed(),
        };

        let body = builder
            .translation(vector![t.position[0] / PPM, t.position[1] / PPM])
            .rotation(t.rotation.to_radians())
            .linvel(vector![p.linear_velocity[0] / PPM, p.linear_velocity[1] / PPM])
            .angvel(p.angular_velocity.to_radians())
            .gravity_scale(p.gravity_scale)
            .linear_damping(p.linear_damping.max(0.0))
            .angular_damping(p.angular_damping.max(0.0))
            .ccd_enabled(true)
            .build();

        let shape_builder = match obj.shape {
            Shape::Rectangle { width, height } => ColliderBuilder::cuboid(
                (width * t.scale[0].abs() * 0.5 / PPM).max(0.001),
                (height * t.scale[1].abs() * 0.5 / PPM).max(0.001),
            ),
            Shape::Circle { radius } => {
                ColliderBuilder::ball((radius * t.scale[0].abs() / PPM).max(0.001))
            }
        };

        let collider = shape_builder
            .mass(p.mass.max(0.001))
            .friction(p.friction.max(0.0))
            .restitution(p.restitution.max(0.0))
            .sensor(visual_only)
            .build();

        let handle = self.bodies.insert(body);
        self.colliders
            .insert_with_parent(collider, handle, &mut self.bodies);
        self.handles.push((obj.id, handle));
        if driven {
            self.driven.push((obj.id, handle));
        }
    }

    pub fn drive(&mut self, timeline: &Timeline, time: f32) {
        for (id, handle) in &self.driven {
            let Some(body) = self.bodies.get_mut(*handle) else {
                continue;
            };
            let position = *body.translation();
            let angle = body.rotation().angle();
            let mut velocity = *body.linvel();
            let mut spin = body.angvel();

            if let Some(x) = keyed_value(timeline, *id, Property::PositionX, time) {
                velocity.x = (x / PPM - position.x) / FIXED_DT;
            }
            if let Some(y) = keyed_value(timeline, *id, Property::PositionY, time) {
                velocity.y = (y / PPM - position.y) / FIXED_DT;
            }
            if let Some(degrees) = keyed_value(timeline, *id, Property::Rotation, time) {
                let difference = degrees.to_radians() - angle;
                let wrapped = (difference + PI).rem_euclid(2.0 * PI) - PI;
                spin = wrapped / FIXED_DT;
            }

            body.set_linvel(velocity, true);
            body.set_angvel(spin, true);
        }
    }

    pub fn step(&mut self) {
        self.pipeline.step(
            &self.gravity,
            &self.params,
            &mut self.islands,
            &mut self.broad_phase,
            &mut self.narrow_phase,
            &mut self.bodies,
            &mut self.colliders,
            &mut self.impulse_joints,
            &mut self.multibody_joints,
            &mut self.ccd,
            None,
            &(),
            &(),
        );
    }

    pub fn write_back(&self, scene: &mut Scene) {
        for (id, handle) in &self.handles {
            let Some(body) = self.bodies.get(*handle) else { continue };
            let Some(obj) = scene.get_mut(*id) else { continue };

            let pos = body.translation();
            obj.transform.position = [pos.x * PPM, pos.y * PPM];
            obj.transform.rotation = body.rotation().angle().to_degrees();

            let lv = body.linvel();
            obj.physics.linear_velocity = [lv.x * PPM, lv.y * PPM];
            obj.physics.angular_velocity = body.angvel().to_degrees();
        }
    }

    pub fn apply_impulse(&mut self, target: Option<ObjectId>, impulse: [f32; 2]) {
        for (id, handle) in &self.handles {
            if target.is_some() && target != Some(*id) {
                continue;
            }
            if let Some(body) = self.bodies.get_mut(*handle) {
                if body.is_dynamic() {
                    body.apply_impulse(vector![impulse[0] / PPM, impulse[1] / PPM], true);
                }
            }
        }
    }

    pub fn contact_points(&self) -> Vec<[f32; 2]> {
        let mut points = Vec::new();
        for pair in self.narrow_phase.contact_pairs() {
            let Some(collider) = self.colliders.get(pair.collider1) else { continue };
            for manifold in &pair.manifolds {
                for point in &manifold.points {
                    if point.dist <= 0.01 {
                        let world = collider.position() * point.local_p1;
                        points.push([world.x * PPM, world.y * PPM]);
                    }
                }
            }
        }
        points
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation::Easing;
    use crate::core::particles::Preset;

    #[test]
    fn dynamic_box_comes_to_rest_on_static_ground() {
        let mut scene = Scene::new();
        let ground = scene.add(
            "Ground",
            Shape::Rectangle { width: 1600.0, height: 40.0 },
            [0.0, 300.0],
        );
        scene.get_mut(ground).unwrap().physics.body_type = BodyType::Static;
        let cube = scene.add(
            "Cube",
            Shape::Rectangle { width: 100.0, height: 100.0 },
            [0.0, 0.0],
        );

        let mut world = PhysicsWorld::new(&scene);
        for _ in 0..300 {
            world.step();
        }
        world.write_back(&mut scene);

        let y = scene.get(cube).unwrap().transform.position[1];
        assert!((y - 230.0).abs() < 3.0, "cube y = {y}");
    }

    #[test]
    fn heavy_box_does_not_pass_through_ground() {
        let mut scene = Scene::new();
        let ground = scene.add(
            "Ground",
            Shape::Rectangle { width: 1600.0, height: 40.0 },
            [0.0, 300.0],
        );
        scene.get_mut(ground).unwrap().physics.body_type = BodyType::Static;
        let cube = scene.add(
            "Cube",
            Shape::Rectangle { width: 100.0, height: 100.0 },
            [0.0, -500.0],
        );
        scene.get_mut(cube).unwrap().physics.mass = 100.0;

        let mut world = PhysicsWorld::new(&scene);
        for _ in 0..600 {
            world.step();
        }
        world.write_back(&mut scene);

        let y = scene.get(cube).unwrap().transform.position[1];
        assert!(y < 240.0, "cube y = {y}");
    }

    #[test]
    fn mass_sweep_never_tunnels() {
        let mut failures = Vec::new();
        for mass in 1..=200 {
            let mut scene = Scene::new();
            let ground = scene.add(
                "Ground",
                Shape::Rectangle { width: 1600.0, height: 40.0 },
                [0.0, 300.0],
            );
            scene.get_mut(ground).unwrap().physics.body_type = BodyType::Static;
            let cube = scene.add(
                "Cube",
                Shape::Rectangle { width: 100.0, height: 100.0 },
                [0.0, -500.0],
            );
            scene.get_mut(cube).unwrap().physics.mass = mass as f32;

            let mut world = PhysicsWorld::new(&scene);
            for _ in 0..600 {
                world.step();
            }
            world.write_back(&mut scene);

            if scene.get(cube).unwrap().transform.position[1] >= 240.0 {
                failures.push(mass);
            }
        }
        assert!(failures.is_empty(), "tunneled at masses: {failures:?}");
    }

    fn keyed_cube(gravity: [f32; 2]) -> (Scene, ObjectId) {
        let mut scene = Scene::new();
        scene.gravity = gravity;
        let id = scene.add(
            "Cube",
            Shape::Rectangle { width: 100.0, height: 100.0 },
            [0.0, 0.0],
        );
        scene
            .timeline
            .set_key(id, Property::PositionX, 0.0, 0.0, Easing::Linear);
        scene
            .timeline
            .set_key(id, Property::PositionX, 1.0, 300.0, Easing::Linear);
        (scene, id)
    }

    fn run(scene: &mut Scene, steps: u32) {
        let mut world = PhysicsWorld::new(scene);
        for i in 1..=steps {
            world.drive(&scene.timeline, i as f32 * FIXED_DT);
            world.step();
        }
        world.write_back(scene);
    }

    #[test]
    fn keyframed_x_moves_body_without_gravity() {
        let (mut scene, id) = keyed_cube([0.0, 0.0]);
        run(&mut scene, 60);
        let position = scene.get(id).unwrap().transform.position;
        assert!((position[0] - 300.0).abs() < 3.0, "x = {}", position[0]);
        assert!(position[1].abs() < 1.0, "y = {}", position[1]);
    }

    #[test]
    fn keyframed_x_keeps_physics_on_y() {
        let (mut scene, id) = keyed_cube([0.0, 980.0]);
        run(&mut scene, 60);
        let position = scene.get(id).unwrap().transform.position;
        assert!((position[0] - 300.0).abs() < 3.0, "x = {}", position[0]);
        assert!(position[1] > 400.0, "y = {}", position[1]);
    }

    #[test]
    fn static_body_moves_when_keyframed() {
        let (mut scene, id) = keyed_cube([0.0, 980.0]);
        scene.get_mut(id).unwrap().physics.body_type = BodyType::Static;
        run(&mut scene, 60);
        let position = scene.get(id).unwrap().transform.position;
        assert!((position[0] - 300.0).abs() < 3.0, "x = {}", position[0]);
        assert!(position[1].abs() < 1.0, "y = {}", position[1]);
    }

    #[test]
    fn physics_source_track_is_ignored_while_playing() {
        let (mut scene, id) = keyed_cube([0.0, 0.0]);
        scene
            .timeline
            .track_mut(id, Property::PositionX)
            .unwrap()
            .source = ControlSource::Physics;
        run(&mut scene, 60);
        let position = scene.get(id).unwrap().transform.position;
        assert!(position[0].abs() < 1.0, "x = {}", position[0]);
    }

    #[test]
    fn emitter_stays_put_and_does_not_push_bodies() {
        let mut scene = Scene::new();
        let emitter = scene.add_emitter(Preset::Smoke, [0.0, 0.0]);
        scene.get_mut(emitter).unwrap().physics.body_type = BodyType::Dynamic;
        let cube = scene.add(
            "Cube",
            Shape::Rectangle { width: 100.0, height: 100.0 },
            [0.0, 0.0],
        );
        scene.get_mut(cube).unwrap().physics.gravity_scale = 0.0;

        run(&mut scene, 60);

        let emitter_position = scene.get(emitter).unwrap().transform.position;
        let cube_position = scene.get(cube).unwrap().transform.position;
        assert!(emitter_position[1].abs() < 1.0, "emitter y = {}", emitter_position[1]);
        assert!(cube_position[0].abs() < 1.0, "cube x = {}", cube_position[0]);
        assert!(cube_position[1].abs() < 1.0, "cube y = {}", cube_position[1]);
    }

    #[test]
    fn text_stays_put_and_does_not_push_bodies() {
        let mut scene = Scene::new();
        let text = scene.add_text([0.0, 0.0]);
        scene.get_mut(text).unwrap().physics.body_type = BodyType::Dynamic;
        let cube = scene.add(
            "Cube",
            Shape::Rectangle { width: 100.0, height: 100.0 },
            [0.0, 0.0],
        );
        scene.get_mut(cube).unwrap().physics.gravity_scale = 0.0;

        run(&mut scene, 60);

        let text_position = scene.get(text).unwrap().transform.position;
        let cube_position = scene.get(cube).unwrap().transform.position;
        assert!(text_position[1].abs() < 1.0, "text y = {}", text_position[1]);
        assert!(cube_position[0].abs() < 1.0, "cube x = {}", cube_position[0]);
        assert!(cube_position[1].abs() < 1.0, "cube y = {}", cube_position[1]);
    }
}