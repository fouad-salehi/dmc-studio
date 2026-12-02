use macroquad::prelude::*;

use crate::core::object::{ObjectId, Shape};
use crate::core::scene::Scene;

#[derive(Clone, Copy, Debug)]
pub struct ViewCamera {
    pub offset: [f32; 2],
    pub zoom: f32,
}

impl Default for ViewCamera {
    fn default() -> Self {
        Self {
            offset: [0.0, 0.0],
            zoom: 1.0,
        }
    }
}

impl ViewCamera {
    pub fn world_to_screen(&self, w: [f32; 2], center: [f32; 2]) -> [f32; 2] {
        [
            center[0] + (w[0] - self.offset[0]) * self.zoom,
            center[1] + (w[1] - self.offset[1]) * self.zoom,
        ]
    }

    pub fn screen_to_world(&self, s: [f32; 2], center: [f32; 2]) -> [f32; 2] {
        [
            (s[0] - center[0]) / self.zoom + self.offset[0],
            (s[1] - center[1]) / self.zoom + self.offset[1],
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

pub fn draw_scene(
    scene: &Scene,
    camera: &ViewCamera,
    selected: Option<ObjectId>,
    center: [f32; 2],
    size: [f32; 2],
) {
    draw_grid(camera, center, size);

    let outline = Color::new(0.2, 0.6, 1.0, 1.0);

    for obj in scene.objects.iter().filter(|o| o.visible) {
        let color = Color::new(obj.color[0], obj.color[1], obj.color[2], obj.color[3]);
        let is_selected = selected == Some(obj.id);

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