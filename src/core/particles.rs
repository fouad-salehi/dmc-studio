use serde::{Deserialize, Serialize};

use super::object::Object;
use super::timeline::{ControlSource, Property, Timeline};

const MAX_PARTICLES: usize = 4000;
const MAX_RATE: f32 = 2000.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Preset {
    #[default]
    Dust,
    Sparks,
    Explosion,
    Smoke,
    Debris,
    Custom,
}

impl Preset {
    pub const ALL: [Preset; 6] = [
        Preset::Dust,
        Preset::Sparks,
        Preset::Explosion,
        Preset::Smoke,
        Preset::Debris,
        Preset::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Preset::Dust => "Dust",
            Preset::Sparks => "Sparks",
            Preset::Explosion => "Explosion",
            Preset::Smoke => "Smoke",
            Preset::Debris => "Debris",
            Preset::Custom => "Custom",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum EmitMode {
    #[default]
    Stream,
    Burst,
}

impl EmitMode {
    pub const ALL: [EmitMode; 2] = [EmitMode::Stream, EmitMode::Burst];

    pub fn label(self) -> &'static str {
        match self {
            EmitMode::Stream => "Stream",
            EmitMode::Burst => "Burst",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParticleShape {
    #[default]
    Circle,
    Square,
}

impl ParticleShape {
    pub const ALL: [ParticleShape; 2] = [ParticleShape::Circle, ParticleShape::Square];

    pub fn label(self) -> &'static str {
        match self {
            ParticleShape::Circle => "Circle",
            ParticleShape::Square => "Square",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle {
    pub position: [f32; 2],
    pub size: f32,
    pub rotation: f32,
    pub color: [f32; 4],
    pub shape: ParticleShape,
    pub glow: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Emitter {
    pub preset: Preset,
    pub mode: EmitMode,
    pub start: f32,
    pub duration: f32,
    pub rate: f32,
    pub count: u32,
    pub lifetime: f32,
    pub lifetime_variation: f32,
    pub speed: f32,
    pub speed_variation: f32,
    pub angle: f32,
    pub spread: f32,
    pub gravity: f32,
    pub drag: f32,
    pub size_start: f32,
    pub size_end: f32,
    pub size_variation: f32,
    pub spin: f32,
    pub shape: ParticleShape,
    pub color_start: [f32; 4],
    pub color_end: [f32; 4],
    pub glow: f32,
    pub seed: u32,
}

impl Default for Emitter {
    fn default() -> Self {
        Self::from_preset(Preset::Dust)
    }
}

fn unit(seed: u32, index: u32, channel: u32) -> f32 {
    let mut x = seed as u64 ^ ((index as u64) << 20) ^ ((channel as u64) << 52) ^ 0x9E37_79B9_7F4A_7C15;
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    x ^= x >> 33;
    (x >> 40) as f32 / (1u64 << 24) as f32
}

impl Emitter {
    pub fn from_preset(preset: Preset) -> Self {
        let base = Emitter {
            preset,
            mode: EmitMode::Stream,
            start: 0.0,
            duration: 0.0,
            rate: 30.0,
            count: 40,
            lifetime: 1.5,
            lifetime_variation: 0.3,
            speed: 150.0,
            speed_variation: 0.4,
            angle: -90.0,
            spread: 60.0,
            gravity: 0.0,
            drag: 0.0,
            size_start: 10.0,
            size_end: 2.0,
            size_variation: 0.0,
            spin: 0.0,
            shape: ParticleShape::Circle,
            color_start: [1.0, 1.0, 1.0, 1.0],
            color_end: [1.0, 1.0, 1.0, 0.0],
            glow: 0.0,
            seed: 1,
        };
        match preset {
            Preset::Custom => base,
            Preset::Dust => Emitter {
                mode: EmitMode::Stream,
                rate: 40.0,
                lifetime: 1.6,
                lifetime_variation: 0.5,
                speed: 40.0,
                speed_variation: 0.7,
                spread: 120.0,
                gravity: -20.0,
                drag: 1.5,
                size_start: 6.0,
                size_end: 14.0,
                size_variation: 0.5,
                color_start: [0.75, 0.7, 0.6, 0.35],
                color_end: [0.75, 0.7, 0.6, 0.0],
                ..base
            },
            Preset::Sparks => Emitter {
                mode: EmitMode::Burst,
                count: 60,
                lifetime: 0.7,
                lifetime_variation: 0.5,
                speed: 500.0,
                speed_variation: 0.6,
                spread: 140.0,
                gravity: 900.0,
                drag: 0.6,
                size_start: 4.0,
                size_end: 1.0,
                size_variation: 0.4,
                shape: ParticleShape::Square,
                color_start: [1.0, 0.85, 0.4, 1.0],
                color_end: [1.0, 0.3, 0.05, 0.0],
                glow: 1.0,
                ..base
            },
            Preset::Explosion => Emitter {
                mode: EmitMode::Burst,
                count: 120,
                lifetime: 1.1,
                lifetime_variation: 0.6,
                speed: 650.0,
                speed_variation: 0.8,
                spread: 360.0,
                gravity: 200.0,
                drag: 2.5,
                size_start: 16.0,
                size_end: 2.0,
                size_variation: 0.5,
                color_start: [1.0, 0.8, 0.3, 1.0],
                color_end: [0.9, 0.15, 0.05, 0.0],
                glow: 1.2,
                ..base
            },
            Preset::Smoke => Emitter {
                mode: EmitMode::Stream,
                rate: 25.0,
                lifetime: 3.0,
                lifetime_variation: 0.4,
                speed: 60.0,
                speed_variation: 0.5,
                spread: 30.0,
                gravity: -40.0,
                drag: 0.8,
                size_start: 20.0,
                size_end: 90.0,
                size_variation: 0.4,
                color_start: [0.35, 0.35, 0.35, 0.5],
                color_end: [0.2, 0.2, 0.2, 0.0],
                ..base
            },
            Preset::Debris => Emitter {
                mode: EmitMode::Burst,
                count: 24,
                lifetime: 2.2,
                lifetime_variation: 0.4,
                speed: 450.0,
                speed_variation: 0.7,
                spread: 160.0,
                gravity: 1100.0,
                drag: 0.1,
                size_start: 14.0,
                size_end: 10.0,
                size_variation: 0.6,
                spin: 360.0,
                shape: ParticleShape::Square,
                color_start: [0.85, 0.85, 0.85, 1.0],
                color_end: [0.5, 0.5, 0.5, 0.0],
                ..base
            },
        }
    }

    pub fn apply_preset(&mut self, preset: Preset) {
        let start = self.start;
        let seed = self.seed;
        *self = Emitter::from_preset(preset);
        self.start = start;
        self.seed = seed;
    }

    pub fn sanitize(&mut self) {
        self.start = self.start.max(0.0);
        self.duration = self.duration.max(0.0);
        self.rate = self.rate.clamp(0.0, MAX_RATE);
        self.count = self.count.min(MAX_PARTICLES as u32);
        self.lifetime = self.lifetime.clamp(0.05, 30.0);
        self.lifetime_variation = self.lifetime_variation.clamp(0.0, 1.0);
        self.speed = self.speed.max(0.0);
        self.speed_variation = self.speed_variation.clamp(0.0, 1.0);
        self.spread = self.spread.clamp(0.0, 360.0);
        self.drag = self.drag.max(0.0);
        self.size_start = self.size_start.max(0.0);
        self.size_end = self.size_end.max(0.0);
        self.size_variation = self.size_variation.clamp(0.0, 1.0);
        self.glow = self.glow.clamp(0.0, 2.0);
        for channel in self
            .color_start
            .iter_mut()
            .chain(self.color_end.iter_mut())
        {
            *channel = channel.clamp(0.0, 1.0);
        }
    }

    pub fn particles(&self, time: f32, pose: &dyn Fn(f32) -> ([f32; 2], f32)) -> Vec<Particle> {
        let mut out = Vec::new();
        if !time.is_finite() {
            return out;
        }
        let elapsed = time - self.start;
        if elapsed < 0.0 || self.lifetime <= 0.0 {
            return out;
        }

        let (first, last, interval) = match self.mode {
            EmitMode::Burst => {
                if self.count == 0 {
                    return out;
                }
                (0u32, self.count.min(MAX_PARTICLES as u32) - 1, 0.0_f32)
            }
            EmitMode::Stream => {
                let rate = self.rate.clamp(0.0, MAX_RATE);
                if rate <= 0.0 {
                    return out;
                }
                let total = if self.duration > 0.0 {
                    ((self.duration * rate).floor() as u32).max(1)
                } else {
                    u32::MAX
                };
                let newest = ((elapsed * rate).floor() as u32).min(total - 1);
                let oldest = ((elapsed - self.lifetime) * rate).floor().max(0.0) as u32;
                if oldest > newest {
                    return out;
                }
                let oldest = oldest.max(newest.saturating_sub(MAX_PARTICLES as u32 - 1));
                (oldest, newest, 1.0 / rate)
            }
        };

        for index in first..=last {
            let emitted_at = self.start + index as f32 * interval;
            let age = time - emitted_at;
            if age < 0.0 {
                continue;
            }
            let life = self.lifetime * (1.0 - self.lifetime_variation * unit(self.seed, index, 0));
            if life <= 0.0 || age >= life {
                continue;
            }
            out.push(self.particle(index, age, life, pose(emitted_at)));
        }
        out
    }

    fn particle(&self, index: u32, age: f32, life: f32, pose: ([f32; 2], f32)) -> Particle {
        let (origin, rotation) = pose;
        let angle = (rotation + self.angle + (unit(self.seed, index, 1) - 0.5) * self.spread)
            .to_radians();
        let speed = self.speed * (1.0 - self.speed_variation * unit(self.seed, index, 2));
        let vx = angle.cos() * speed;
        let vy = angle.sin() * speed;
        let g = self.gravity;
        let k = self.drag.max(0.0);

        let (dx, dy) = if k < 1e-3 {
            (vx * age, vy * age + 0.5 * g * age * age)
        } else {
            let decay = (1.0 - (-k * age).exp()) / k;
            let gk = g / k;
            (vx * decay, gk * age + (vy - gk) * decay)
        };

        let u = (age / life).clamp(0.0, 1.0);
        let size_factor = 1.0 - self.size_variation * unit(self.seed, index, 3);
        let size = (self.size_start + (self.size_end - self.size_start) * u) * size_factor;

        let mut color = [0.0_f32; 4];
        for i in 0..4 {
            color[i] = self.color_start[i] + (self.color_end[i] - self.color_start[i]) * u;
        }

        Particle {
            position: [origin[0] + dx, origin[1] + dy],
            size: size.max(0.0),
            rotation: unit(self.seed, index, 4) * 360.0 + self.spin * age,
            color,
            shape: self.shape,
            glow: self.glow,
        }
    }
}

pub fn pose_at(timeline: &Timeline, object: &Object, time: f32) -> ([f32; 2], f32) {
    let value = |property: Property, fallback: f32| -> f32 {
        timeline
            .track(object.id, property)
            .filter(|t| t.visible && t.source == ControlSource::Keyframes)
            .and_then(|t| t.curve.evaluate(time))
            .unwrap_or(fallback)
    };
    (
        [
            value(Property::PositionX, object.transform.position[0]),
            value(Property::PositionY, object.transform.position[1]),
        ],
        value(Property::Rotation, object.transform.rotation),
    )
}

pub fn collect(objects: &[Object], timeline: &Timeline, time: f32) -> Vec<Particle> {
    let mut all = Vec::new();
    for object in objects {
        if let Some(emitter) = &object.emitter {
            let pose = |t: f32| pose_at(timeline, object, t);
            all.extend(emitter.particles(time, &pose));
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation::Easing;
    use crate::core::object::Shape;
    use crate::core::scene::Scene;

    fn origin(_: f32) -> ([f32; 2], f32) {
        ([0.0, 0.0], 0.0)
    }

    fn plain_stream() -> Emitter {
        Emitter {
            mode: EmitMode::Stream,
            rate: 10.0,
            lifetime: 1.0,
            lifetime_variation: 0.0,
            duration: 0.0,
            ..Emitter::from_preset(Preset::Custom)
        }
    }

    fn plain_burst(count: u32) -> Emitter {
        Emitter {
            mode: EmitMode::Burst,
            count,
            lifetime: 1.0,
            lifetime_variation: 0.0,
            ..Emitter::from_preset(Preset::Custom)
        }
    }

    #[test]
    fn nothing_before_start() {
        let mut emitter = plain_stream();
        emitter.start = 1.0;
        assert!(emitter.particles(0.5, &origin).is_empty());
        assert_eq!(emitter.particles(1.0, &origin).len(), 1);
    }

    #[test]
    fn stream_count_matches_rate_and_lifetime() {
        let emitter = plain_stream();
        assert_eq!(emitter.particles(5.05, &origin).len(), 10);
    }

    #[test]
    fn burst_emits_all_at_once_and_expires() {
        let mut emitter = plain_burst(30);
        emitter.start = 2.0;
        assert_eq!(emitter.particles(1.9, &origin).len(), 0);
        assert_eq!(emitter.particles(2.0, &origin).len(), 30);
        assert_eq!(emitter.particles(2.5, &origin).len(), 30);
        assert_eq!(emitter.particles(3.0, &origin).len(), 0);
    }

    #[test]
    fn duration_limits_a_stream() {
        let mut emitter = plain_stream();
        emitter.lifetime = 5.0;
        emitter.duration = 1.0;
        emitter.start = 1.0;
        assert_eq!(emitter.particles(1.99, &origin).len(), 10);
        assert_eq!(emitter.particles(4.0, &origin).len(), 10);
        assert_eq!(emitter.particles(7.0, &origin).len(), 0);
    }

    #[test]
    fn same_inputs_give_identical_particles() {
        let emitter = Emitter::from_preset(Preset::Explosion);
        assert_eq!(emitter.particles(0.4, &origin), emitter.particles(0.4, &origin));
    }

    #[test]
    fn different_seeds_give_different_particles() {
        let a = Emitter::from_preset(Preset::Explosion);
        let mut b = a;
        b.seed = 2;
        assert_ne!(a.particles(0.4, &origin), b.particles(0.4, &origin));
    }

    #[test]
    fn drag_matches_numeric_integration() {
        let emitter = Emitter {
            mode: EmitMode::Burst,
            count: 1,
            lifetime: 3.0,
            lifetime_variation: 0.0,
            speed: 300.0,
            speed_variation: 0.0,
            angle: 0.0,
            spread: 0.0,
            gravity: 500.0,
            drag: 1.2,
            ..Emitter::from_preset(Preset::Custom)
        };
        let particles = emitter.particles(1.0, &origin);
        assert_eq!(particles.len(), 1);

        let dt = 1e-4_f64;
        let (mut x, mut y, mut vx, mut vy) = (0.0_f64, 0.0_f64, 300.0_f64, 0.0_f64);
        for _ in 0..10000 {
            vx += -1.2 * vx * dt;
            vy += (500.0 - 1.2 * vy) * dt;
            x += vx * dt;
            y += vy * dt;
        }
        let position = particles[0].position;
        assert!((position[0] as f64 - x).abs() < 0.5, "x {} vs {}", position[0], x);
        assert!((position[1] as f64 - y).abs() < 0.5, "y {} vs {}", position[1], y);
    }

    #[test]
    fn without_drag_motion_is_ballistic() {
        let emitter = Emitter {
            mode: EmitMode::Burst,
            count: 1,
            lifetime: 3.0,
            lifetime_variation: 0.0,
            speed: 100.0,
            speed_variation: 0.0,
            angle: -90.0,
            spread: 0.0,
            gravity: 200.0,
            drag: 0.0,
            ..Emitter::from_preset(Preset::Custom)
        };
        let position = emitter.particles(1.0, &origin)[0].position;
        assert!(position[0].abs() < 1e-3, "x = {}", position[0]);
        assert!(position[1].abs() < 1e-3, "y = {}", position[1]);
    }

    #[test]
    fn alive_particles_are_capped() {
        let mut emitter = plain_stream();
        emitter.rate = 2000.0;
        emitter.lifetime = 5.0;
        assert_eq!(emitter.particles(100.00025, &origin).len(), MAX_PARTICLES);
    }

    #[test]
    fn every_preset_produces_particles() {
        for preset in Preset::ALL {
            let emitter = Emitter::from_preset(preset);
            assert!(emitter.lifetime > 0.0, "{preset:?}");
            assert!(
                !emitter.particles(0.2, &origin).is_empty(),
                "{preset:?} gave no particles"
            );
        }
    }

    #[test]
    fn origin_follows_the_pose_at_emission_time() {
        let emitter = Emitter {
            mode: EmitMode::Burst,
            count: 3,
            start: 1.0,
            lifetime: 2.0,
            lifetime_variation: 0.0,
            speed: 0.0,
            gravity: 0.0,
            drag: 0.0,
            ..Emitter::from_preset(Preset::Custom)
        };
        let moving = |t: f32| ([t * 100.0, 0.0], 0.0);
        for particle in emitter.particles(2.0, &moving) {
            assert!((particle.position[0] - 100.0).abs() < 1e-3);
        }
    }

    #[test]
    fn apply_preset_keeps_start_and_seed() {
        let mut emitter = Emitter::from_preset(Preset::Dust);
        emitter.start = 2.5;
        emitter.seed = 77;
        emitter.apply_preset(Preset::Explosion);
        assert_eq!(emitter.preset, Preset::Explosion);
        assert_eq!(emitter.mode, EmitMode::Burst);
        assert_eq!(emitter.start, 2.5);
        assert_eq!(emitter.seed, 77);
    }

    #[test]
    fn sanitize_clamps_values() {
        let mut emitter = Emitter::from_preset(Preset::Custom);
        emitter.rate = 1.0e9;
        emitter.count = 1_000_000;
        emitter.lifetime = -4.0;
        emitter.spread = 900.0;
        emitter.drag = -1.0;
        emitter.glow = 9.0;
        emitter.color_start = [2.0, -1.0, 0.5, 9.0];
        emitter.sanitize();
        assert_eq!(emitter.rate, MAX_RATE);
        assert_eq!(emitter.count, MAX_PARTICLES as u32);
        assert_eq!(emitter.lifetime, 0.05);
        assert_eq!(emitter.spread, 360.0);
        assert_eq!(emitter.drag, 0.0);
        assert_eq!(emitter.glow, 2.0);
        assert_eq!(emitter.color_start, [1.0, 0.0, 0.5, 1.0]);
    }

    #[test]
    fn glow_is_carried_to_particles() {
        let mut emitter = plain_burst(3);
        emitter.glow = 1.5;
        let particles = emitter.particles(0.2, &origin);
        assert_eq!(particles.len(), 3);
        for particle in particles {
            assert_eq!(particle.glow, 1.5);
        }
    }

    #[test]
    fn bright_presets_glow_and_soft_ones_do_not() {
        assert!(Emitter::from_preset(Preset::Sparks).glow > 0.0);
        assert!(Emitter::from_preset(Preset::Explosion).glow > 0.0);
        assert_eq!(Emitter::from_preset(Preset::Smoke).glow, 0.0);
        assert_eq!(Emitter::from_preset(Preset::Dust).glow, 0.0);
    }

    #[test]
    fn pose_prefers_visible_keyframed_tracks() {
        let mut scene = Scene::new();
        let id = scene.add("E", Shape::Circle { radius: 10.0 }, [5.0, 6.0]);
        scene
            .timeline
            .set_key(id, Property::PositionX, 0.0, 0.0, Easing::Linear);
        scene
            .timeline
            .set_key(id, Property::PositionX, 1.0, 300.0, Easing::Linear);

        let object = scene.get(id).unwrap().clone();
        let (position, _) = pose_at(&scene.timeline, &object, 0.5);
        assert!((position[0] - 150.0).abs() < 1e-3);
        assert_eq!(position[1], 6.0);

        scene
            .timeline
            .track_mut(id, Property::PositionX)
            .unwrap()
            .source = ControlSource::Physics;
        let (position, _) = pose_at(&scene.timeline, &object, 0.5);
        assert_eq!(position[0], 5.0);
    }

    #[test]
    fn collect_only_reads_emitter_objects() {
        let mut scene = Scene::new();
        scene.add("Cube", Shape::Rectangle { width: 10.0, height: 10.0 }, [0.0, 0.0]);
        assert!(collect(&scene.objects, &scene.timeline, 0.3).is_empty());

        let id = scene.add_emitter(Preset::Explosion, [0.0, 0.0]);
        let object = scene.get(id).unwrap();
        assert!(object.emitter.is_some());
        assert!(!collect(&scene.objects, &scene.timeline, 0.3).is_empty());
    }
}