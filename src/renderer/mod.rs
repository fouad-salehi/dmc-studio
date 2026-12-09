use macroquad::prelude::*;

use crate::core::body::BodyType;
use crate::core::effects::SceneEffects;
use crate::core::object::{Object, ObjectId, Shape};
use crate::core::particles::{Particle, ParticleShape};
use crate::core::scene::Scene;
use crate::core::text::TextSettings;

const SHADOW_LAYERS: u32 = 8;
const GLOW_LAYERS: u32 = 6;
const FONT_RESOLUTION: u16 = 64;

#[derive(Clone, Copy, Debug)]
pub struct ViewCamera {
    pub offset: [f32; 2],
    pub zoom: f32,
    pub rotation: f32,
}

impl Default for ViewCamera {
    fn default() -> Self {
        Self {
            offset: [0.0, 0.0],
            zoom: 1.0,
            rotation: 0.0,
        }
    }
}

impl ViewCamera {
    pub fn world_to_screen(&self, w: [f32; 2], center: [f32; 2]) -> [f32; 2] {
        let (s, c) = self.rotation.to_radians().sin_cos();
        let dx = w[0] - self.offset[0];
        let dy = w[1] - self.offset[1];
        let rx = dx * c + dy * s;
        let ry = -dx * s + dy * c;
        [center[0] + rx * self.zoom, center[1] + ry * self.zoom]
    }

    pub fn screen_to_world(&self, s: [f32; 2], center: [f32; 2]) -> [f32; 2] {
        let (sn, c) = self.rotation.to_radians().sin_cos();
        let rx = (s[0] - center[0]) / self.zoom;
        let ry = (s[1] - center[1]) / self.zoom;
        [
            self.offset[0] + rx * c - ry * sn,
            self.offset[1] + rx * sn + ry * c,
        ]
    }
}

fn to_vec2(p: [f32; 2]) -> Vec2 {
    vec2(p[0], p[1])
}

fn draw_grid(camera: &ViewCamera, center: [f32; 2], size: [f32; 2]) {
    let step = 100.0;
    let tl = camera.screen_to_world([center[0] - size[0] * 0.5, center[1] - size[1] * 0.5], center);
    let br = camera.screen_to_world([center[0] + size[0] * 0.5, center[1] + size[1] * 0.5], center);
    let line_color = Color::new(1.0, 1.0, 1.0, 0.07);
    let axis_color = Color::new(1.0, 1.0, 1.0, 0.25);

    let mut x = (tl[0] / step).floor() * step;
    while x <= br[0] {
        let a = camera.world_to_screen([x, tl[1]], center);
        let b = camera.world_to_screen([x, br[1]], center);
        let color = if x == 0.0 { axis_color } else { line_color };
        draw_line(a[0], a[1], b[0], b[1], 1.0, color);
        x += step;
    }

    let mut y = (tl[1] / step).floor() * step;
    while y <= br[1] {
        let a = camera.world_to_screen([tl[0], y], center);
        let b = camera.world_to_screen([br[0], y], center);
        let color = if y == 0.0 { axis_color } else { line_color };
        draw_line(a[0], a[1], b[0], b[1], 1.0, color);
        y += step;
    }
}

fn draw_grown(
    obj: &Object,
    camera: &ViewCamera,
    center: [f32; 2],
    offset: [f32; 2],
    grow: f32,
    color: Color,
) {
    if let Some(corners) = obj.grown_corners(offset, grow) {
        let s: Vec<Vec2> = corners
            .iter()
            .map(|c| to_vec2(camera.world_to_screen(*c, center)))
            .collect();
        draw_triangle(s[0], s[1], s[2], color);
        draw_triangle(s[0], s[2], s[3], color);
    } else if let Some(radius) = obj.grown_radius(grow) {
        let p = camera.world_to_screen(
            [
                obj.transform.position[0] + offset[0],
                obj.transform.position[1] + offset[1],
            ],
            center,
        );
        draw_circle(p[0], p[1], radius * camera.zoom, color);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_text_object(
    obj: &Object,
    text: &TextSettings,
    camera: &ViewCamera,
    center: [f32; 2],
    font: Option<&Font>,
    time: f32,
    scale: f32,
    alpha_mul: f32,
) {
    let letters: Vec<char> = text.content.chars().collect();
    if letters.is_empty() {
        return;
    }
    let alphas = text.letter_alphas(time);
    let world_size = text.size * obj.transform.scale[0].abs() * scale;
    let pixels = (world_size * camera.zoom).max(1.0);
    let font_scale = pixels / FONT_RESOLUTION as f32;

    let full: String = letters.iter().collect();
    let total = measure_text(&full, font, FONT_RESOLUTION, font_scale);
    let angle = (obj.transform.rotation - camera.rotation).to_radians();
    let (s, c) = angle.sin_cos();
    let origin = camera.world_to_screen(obj.transform.position, center);
    let half_width = total.width * 0.5;
    let half_height = total.height * 0.5;

    for (i, letter) in letters.iter().enumerate() {
        let alpha = alphas[i] * obj.color[3] * alpha_mul;
        if alpha <= 0.0 {
            continue;
        }
        let prefix: String = letters[..i].iter().collect();
        let advance = measure_text(&prefix, font, FONT_RESOLUTION, font_scale).width;
        let local_x = advance - half_width;
        let local_y = half_height;
        let x = origin[0] + local_x * c - local_y * s;
        let y = origin[1] + local_x * s + local_y * c;
        draw_text_ex(
            &letter.to_string(),
            x,
            y,
            TextParams {
                font,
                font_size: FONT_RESOLUTION,
                font_scale,
                rotation: angle,
                color: Color::new(obj.color[0], obj.color[1], obj.color[2], alpha.clamp(0.0, 1.0)),
                ..Default::default()
            },
        );
    }
}

pub fn draw_scene(
    scene: &Scene,
    camera: &ViewCamera,
    selected: Option<ObjectId>,
    center: [f32; 2],
    size: [f32; 2],
    editor_view: bool,
    font: Option<&Font>,
    time: f32,
) {
    if editor_view {
        draw_grid(camera, center, size);
    }

    let outline = Color::new(0.2, 0.6, 1.0, 1.0);
    let lighting = &scene.lighting;
    let shadow_offset = lighting.shadow_offset();
    let boost = lighting.glow_boost.clamp(0.0, 3.0);

    for obj in scene
        .objects
        .iter()
        .filter(|o| o.visible && (editor_view || o.emitter.is_none()))
    {
        let color = Color::new(obj.color[0], obj.color[1], obj.color[2], obj.color[3]);
        let is_selected = selected == Some(obj.id);
        let is_emitter = obj.emitter.is_some();
        let glow = obj.glow.clamp(0.0, 2.0) * boost;

        if let Some(text) = &obj.text {
            if glow > 0.0 {
                for k in (1..=3).rev() {
                    let grow = 1.0 + 0.05 * k as f32 * glow;
                    let alpha = 0.12 * glow.min(2.0);
                    draw_text_object(obj, text, camera, center, font, time, grow, alpha);
                }
            }
            draw_text_object(obj, text, camera, center, font, time, 1.0, 1.0);
            if is_selected {
                if let Some(corners) = obj.world_corners() {
                    for i in 0..4 {
                        let a = camera.world_to_screen(corners[i], center);
                        let b = camera.world_to_screen(corners[(i + 1) % 4], center);
                        draw_line(a[0], a[1], b[0], b[1], 2.0, outline);
                    }
                }
            }
            continue;
        }

        let shadow_strength = (lighting.shadow_opacity * obj.color[3]).clamp(0.0, 0.95);
        if !is_emitter && obj.shadow && shadow_strength > 0.0 {
            let layer_alpha = 1.0 - (1.0 - shadow_strength).powf(1.0 / SHADOW_LAYERS as f32);
            let shadow_color = Color::new(0.0, 0.0, 0.0, layer_alpha);
            for k in (1..=SHADOW_LAYERS).rev() {
                let grow = lighting.shadow_softness * k as f32 / SHADOW_LAYERS as f32;
                draw_grown(obj, camera, center, shadow_offset, grow, shadow_color);
            }
        }

        if !is_emitter && glow > 0.0 && obj.color[3] > 0.0 {
            let spread = 40.0 * glow;
            let alpha = (0.10 * glow.min(2.0) * obj.color[3]).clamp(0.0, 0.6);
            let glow_color = Color::new(obj.color[0], obj.color[1], obj.color[2], alpha);
            for k in (1..=GLOW_LAYERS).rev() {
                let grow = spread * k as f32 / GLOW_LAYERS as f32;
                draw_grown(obj, camera, center, [0.0, 0.0], grow, glow_color);
            }
        }

        match obj.shape {
            Shape::Rectangle { .. } => {
                if let Some(corners) = obj.world_corners() {
                    let s: Vec<Vec2> = corners
                        .iter()
                        .map(|c| to_vec2(camera.world_to_screen(*c, center)))
                        .collect();
                    draw_triangle(s[0], s[1], s[2], color);
                    draw_triangle(s[0], s[2], s[3], color);
                    if is_selected {
                        for i in 0..4 {
                            let a = s[i];
                            let b = s[(i + 1) % 4];
                            draw_line(a.x, a.y, b.x, b.y, 2.0, outline);
                        }
                    }
                }
            }
            Shape::Circle { radius } => {
                let c = camera.world_to_screen(obj.transform.position, center);
                let r = radius * obj.transform.scale[0].abs() * camera.zoom;
                draw_circle(c[0], c[1], r, color);
                if is_selected {
                    draw_circle_lines(c[0], c[1], r, 2.0, outline);
                }
            }
        }
    }
}

pub fn draw_particles(
    particles: &[Particle],
    camera: &ViewCamera,
    center: [f32; 2],
    glow_boost: f32,
) {
    let boost = glow_boost.clamp(0.0, 3.0);

    for particle in particles {
        let glow = particle.glow.clamp(0.0, 2.0) * boost;
        let size = particle.size * camera.zoom;
        if glow <= 0.0 || size <= 0.0 {
            continue;
        }
        let c = camera.world_to_screen(particle.position, center);
        let alpha = (0.14 * glow * particle.color[3].clamp(0.0, 1.0)).clamp(0.0, 0.6);
        let halo = Color::new(particle.color[0], particle.color[1], particle.color[2], alpha);
        for k in (1..=3).rev() {
            let radius = size * 0.5 * (1.0 + 0.9 * k as f32 * glow.min(2.0));
            draw_circle(c[0], c[1], radius, halo);
        }
    }

    for particle in particles {
        let size = particle.size * camera.zoom;
        if size <= 0.0 {
            continue;
        }
        let c = camera.world_to_screen(particle.position, center);
        let color = Color::new(
            particle.color[0],
            particle.color[1],
            particle.color[2],
            particle.color[3].clamp(0.0, 1.0),
        );
        match particle.shape {
            ParticleShape::Circle => draw_circle(c[0], c[1], size * 0.5, color),
            ParticleShape::Square => {
                let half = size * 0.5;
                let (s, co) = (particle.rotation - camera.rotation).to_radians().sin_cos();
                let local = [[-half, -half], [half, -half], [half, half], [-half, half]];
                let mut corners = [vec2(0.0, 0.0); 4];
                for (i, p) in local.iter().enumerate() {
                    corners[i] = vec2(c[0] + p[0] * co - p[1] * s, c[1] + p[0] * s + p[1] * co);
                }
                draw_triangle(corners[0], corners[1], corners[2], color);
                draw_triangle(corners[0], corners[2], corners[3], color);
            }
        }
    }
}

pub fn draw_effects(effects: &SceneEffects, center: [f32; 2], frame: [f32; 2]) {
    let left = center[0] - frame[0] * 0.5;
    let top = center[1] - frame[1] * 0.5;

    if let Some(c) = effects.flash_overlay() {
        draw_rectangle(left, top, frame[0], frame[1], Color::new(c[0], c[1], c[2], c[3]));
    }
    if let Some(c) = effects.fade_overlay() {
        draw_rectangle(left, top, frame[0], frame[1], Color::new(c[0], c[1], c[2], c[3]));
    }
}

pub fn draw_letterbox(center: [f32; 2], size: [f32; 2], frame: [f32; 2]) {
    let left = center[0] - size[0] * 0.5;
    let top = center[1] - size[1] * 0.5;
    let frame_left = center[0] - frame[0] * 0.5;
    let frame_top = center[1] - frame[1] * 0.5;
    let frame_right = frame_left + frame[0];
    let frame_bottom = frame_top + frame[1];

    draw_rectangle(left, top, size[0], (frame_top - top).max(0.0), BLACK);
    draw_rectangle(
        left,
        frame_bottom,
        size[0],
        (top + size[1] - frame_bottom).max(0.0),
        BLACK,
    );
    draw_rectangle(left, frame_top, (frame_left - left).max(0.0), frame[1], BLACK);
    draw_rectangle(
        frame_right,
        frame_top,
        (left + size[0] - frame_right).max(0.0),
        frame[1],
        BLACK,
    );
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DebugView {
    pub shapes: bool,
    pub velocities: bool,
    pub contacts: bool,
}

pub fn draw_physics_debug(
    scene: &Scene,
    camera: &ViewCamera,
    view: &DebugView,
    contacts: &[[f32; 2]],
    center: [f32; 2],
) {
    if view.shapes {
        for obj in &scene.objects {
            let color = match obj.physics.body_type {
                BodyType::Static => Color::new(0.6, 0.6, 0.6, 0.9),
                BodyType::Dynamic => Color::new(0.2, 1.0, 0.4, 0.9),
                BodyType::Kinematic => Color::new(1.0, 0.8, 0.2, 0.9),
            };
            match obj.shape {
                Shape::Rectangle { .. } => {
                    if let Some(corners) = obj.world_corners() {
                        for i in 0..4 {
                            let a = camera.world_to_screen(corners[i], center);
                            let b = camera.world_to_screen(corners[(i + 1) % 4], center);
                            draw_line(a[0], a[1], b[0], b[1], 1.5, color);
                        }
                    }
                }
                Shape::Circle { radius } => {
                    let c = camera.world_to_screen(obj.transform.position, center);
                    let r = radius * obj.transform.scale[0].abs() * camera.zoom;
                    let (s, co) = obj.transform.rotation.to_radians().sin_cos();
                    draw_circle_lines(c[0], c[1], r, 1.5, color);
                    draw_line(c[0], c[1], c[0] + co * r, c[1] + s * r, 1.5, color);
                }
            }
        }
    }

    if view.velocities {
        for obj in scene
            .objects
            .iter()
            .filter(|o| o.physics.body_type != BodyType::Static)
        {
            let v = obj.physics.linear_velocity;
            if v[0].abs() + v[1].abs() < 1.0 {
                continue;
            }
            let p = obj.transform.position;
            let a = camera.world_to_screen(p, center);
            let b = camera.world_to_screen([p[0] + v[0] * 0.25, p[1] + v[1] * 0.25], center);
            draw_line(a[0], a[1], b[0], b[1], 2.0, SKYBLUE);
            draw_circle(b[0], b[1], 3.0, SKYBLUE);
        }
    }

    if view.contacts {
        for c in contacts {
            let s = camera.world_to_screen(*c, center);
            draw_circle(s[0], s[1], 4.0, RED);
        }
    }
}