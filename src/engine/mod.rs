use crate::core::object::ObjectId;
use crate::core::scene::Scene;
use crate::physics::{PhysicsWorld, FIXED_DT};

const MAX_STEPS_PER_FRAME: u32 = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PlayMode {
    #[default]
    Stopped,
    Playing,
    Paused,
}

#[derive(Default)]
pub struct Playback {
    mode: PlayMode,
    snapshot: Option<Scene>,
    world: Option<PhysicsWorld>,
    accumulator: f32,
    steps: u64,
}

impl Playback {
    pub fn mode(&self) -> PlayMode {
        self.mode
    }

    pub fn time(&self) -> f32 {
        self.steps as f32 * FIXED_DT
    }

    pub fn play(&mut self, scene: &mut Scene) {
        match self.mode {
            PlayMode::Stopped => {
                self.snapshot = Some(scene.clone());
                scene.apply_timeline(0.0);
                self.world = Some(PhysicsWorld::new(scene));
                self.accumulator = 0.0;
                self.steps = 0;
                self.mode = PlayMode::Playing;
            }
            PlayMode::Paused => self.mode = PlayMode::Playing,
            PlayMode::Playing => {}
        }
    }

    pub fn pause(&mut self) {
        if self.mode == PlayMode::Playing {
            self.mode = PlayMode::Paused;
        }
    }

    pub fn stop(&mut self, scene: &mut Scene) {
        if let Some(snapshot) = self.snapshot.take() {
            *scene = snapshot;
        }
        self.world = None;
        self.mode = PlayMode::Stopped;
        self.accumulator = 0.0;
        self.steps = 0;
    }

    pub fn step_once(&mut self, scene: &mut Scene) {
        if self.mode == PlayMode::Stopped {
            self.play(scene);
            self.mode = PlayMode::Paused;
        }
        if self.mode == PlayMode::Paused {
            self.advance(scene);
        }
    }

    pub fn update(&mut self, scene: &mut Scene, frame_dt: f32) {
        if self.mode != PlayMode::Playing {
            return;
        }
        self.accumulator += frame_dt.min(0.25);
        let mut done = 0;
        while self.accumulator >= FIXED_DT && done < MAX_STEPS_PER_FRAME {
            self.advance(scene);
            self.accumulator -= FIXED_DT;
            done += 1;
        }
        if done == MAX_STEPS_PER_FRAME {
            self.accumulator = 0.0;
        }
    }

    pub fn apply_impulse(&mut self, id: ObjectId, impulse: [f32; 2]) {
        if let Some(world) = self.world.as_mut() {
            world.apply_impulse(Some(id), impulse);
        }
    }

    pub fn apply_impulse_all(&mut self, impulse: [f32; 2]) {
        if let Some(world) = self.world.as_mut() {
            world.apply_impulse(None, impulse);
        }
    }

    pub fn contact_points(&self) -> Vec<[f32; 2]> {
        self.world
            .as_ref()
            .map(|w| w.contact_points())
            .unwrap_or_default()
    }

    fn advance(&mut self, scene: &mut Scene) {
        let Some(world) = self.world.as_mut() else {
            return;
        };
        let from = self.steps as f32 * FIXED_DT;
        let to = (self.steps + 1) as f32 * FIXED_DT;

        for event in scene.timeline.impulses_in(from, to) {
            world.apply_impulse(event.target, event.impulse);
        }
        world.drive(&scene.timeline, to);
        world.step();
        world.write_back(scene);

        self.steps += 1;
        scene.apply_timeline_visual(to);
    }
}