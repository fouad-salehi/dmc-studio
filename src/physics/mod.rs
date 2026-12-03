use rapier2d::prelude::*;

use crate::core::body::BodyType;
use crate::core::object::{Object, ObjectId, Shape};
use crate::core::scene::Scene;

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
        };

        for obj in &scene.objects {
            world.add_object(obj);
        }

        world
    }

    fn add_object(&mut self, obj: &Object) {
        let p = &obj.physics;
        let t = &obj.transform;

        let builder = match p.body_type {
            BodyType::Static => RigidBodyBuilder::fixed(),
            BodyType::Dynamic => RigidBodyBuilder::dynamic(),
            BodyType::Kinematic => RigidBodyBuilder::kinematic_velocity_based(),
        };

        let body = builder
            .translation(vector![t.position[0] / PPM, t.position[1] / PPM])
            .rotation(t.rotation.to_radians())
            .linvel(vector![p.linear_velocity[0] / PPM, p.linear_velocity[1] / PPM])
            .angvel(p.angular_velocity.to_radians())
            .gravity_scale(p.gravity_scale)
            .linear_damping(p.linear_damping.max(0.0))
            .angular_damping(p.angular_damping.max(0.0))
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
            .build();

        let handle = self.bodies.insert(body);
        self.colliders
            .insert_with_parent(collider, handle, &mut self.bodies);
        self.handles.push((obj.id, handle));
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
}

    // Fix tunneling: enable CCD and thicken the ground - 12/3/2026 11:23 PM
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