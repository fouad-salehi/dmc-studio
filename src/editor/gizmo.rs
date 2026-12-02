use macroquad::prelude::*;

use super::Tool;
use crate::core::object::Object;
use crate::renderer::ViewCamera;

pub fn draw(obj: &Object, tool: Tool, camera: &ViewCamera, center: [f32; 2]) {
    let c = camera.world_to_screen(obj.transform.position, center);
    let (s, co) = obj.transform.rotation.to_radians().sin_cos();

    match tool {
        Tool::Move => {
            draw_line(c[0], c[1], c[0] + 70.0, c[1], 2.0, RED);
            draw_line(c[0], c[1], c[0], c[1] + 70.0, 2.0, GREEN);
        }
        Tool::Rotate => {
            draw_circle_lines(c[0], c[1], 70.0, 2.0, YELLOW);
            draw_line(c[0], c[1], c[0] + co * 70.0, c[1] + s * 70.0, 2.0, YELLOW);
        }
        Tool::Scale => {
            let ex = [c[0] + co * 70.0, c[1] + s * 70.0];
            let ey = [c[0] - s * 70.0, c[1] + co * 70.0];
            draw_line(c[0], c[1], ex[0], ex[1], 2.0, ORANGE);
            draw_line(c[0], c[1], ey[0], ey[1], 2.0, ORANGE);
            draw_rectangle(ex[0] - 5.0, ex[1] - 5.0, 10.0, 10.0, ORANGE);
            draw_rectangle(ey[0] - 5.0, ey[1] - 5.0, 10.0, 10.0, ORANGE);
        }
        _ => {}
    }

    draw_circle(c[0], c[1], 4.0, WHITE);
}