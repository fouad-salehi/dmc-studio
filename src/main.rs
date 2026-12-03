mod animation;
mod core;
mod editor;
mod engine;
mod physics;
mod renderer;

use egui_macroquad::egui;
use macroquad::prelude::*;

use crate::core::body::BodyType;
use crate::core::object::Shape;
use crate::core::scene::Scene;
use crate::editor::EditorState;

fn window_conf() -> Conf {
    Conf {
        window_title: "DMC Studio".to_owned(),
        window_width: 1440,
        window_height: 900,
        ..Default::default()
    }
}

fn demo_scene() -> Scene {
    let mut scene = Scene::new();

    let ground = scene.add("Ground", Shape::Rectangle { width: 1600.0, height: 40.0 }, [0.0, 300.0]);
    if let Some(obj) = scene.get_mut(ground) {
        obj.physics.body_type = BodyType::Static;
        obj.color = [0.35, 0.35, 0.35, 1.0];
    }

    scene.add("Cube_01", Shape::Rectangle { width: 120.0, height: 120.0 }, [-200.0, -100.0]);

    let cube = scene.add("Cube_02", Shape::Rectangle { width: 80.0, height: 80.0 }, [0.0, -250.0]);
    if let Some(obj) = scene.get_mut(cube) {
        obj.transform.rotation = 20.0;
    }

    let ball = scene.add("Ball_01", Shape::Circle { radius: 50.0 }, [200.0, -150.0]);
    if let Some(obj) = scene.get_mut(ball) {
        obj.color = [1.0, 0.5, 0.1, 1.0];
    }

    scene
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut scene = demo_scene();
    let mut state = EditorState::new(&scene);

    loop {
        clear_background(BLACK);

        let mut viewport = egui::Rect::NOTHING;
        egui_macroquad::ui(|ctx| {
            ctx.set_visuals(egui::Visuals::dark());
            viewport = editor::show_panels(ctx, &mut scene, &mut state);
        });

        editor::handle_shortcuts(&mut scene, &mut state);
        editor::handle_viewport_input(&viewport, &mut scene, &mut state);
        state.playback.update(&mut scene, get_frame_time());

        let center = [viewport.center().x, viewport.center().y];
        let size = [viewport.width(), viewport.height()];
        renderer::draw_scene(&scene, &state.camera, state.selected, center, size);
        renderer::draw_physics_debug(
            &scene,
            &state.camera,
            &state.debug,
            &state.playback.contact_points(),
            center,
        );
        editor::draw_gizmo(&scene, &state, center);

        state.commit(&scene);

        egui_macroquad::draw();
        next_frame().await;
    }
}