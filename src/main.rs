mod animation;
mod core;
mod editor;
mod engine;
mod export;
mod physics;
mod project;
mod renderer;

use egui_macroquad::egui;
use macroquad::prelude::*;

use crate::core::body::BodyType;
use crate::core::camera::{FRAME_HEIGHT, FRAME_WIDTH};
use crate::core::object::Shape;
use crate::core::particles::collect as collect_particles;
use crate::core::scene::Scene;
use crate::editor::EditorState;
use crate::renderer::ViewCamera;

const DEFAULT_FONT: &str = "assets/font.ttf";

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

    let ground = scene.add(
        "Ground",
        Shape::Rectangle { width: 1600.0, height: 200.0 },
        [0.0, 380.0],
    );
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
        obj.glow = 0.6;
    }

    scene
}

#[macroquad::main(window_conf)]
async fn main() {
    prevent_quit();

    let mut scene = demo_scene();
    let mut state = EditorState::new(&scene);
    let mut font = load_ttf_font(DEFAULT_FONT).await.ok();

    loop {
        if is_quit_requested() {
            prevent_quit();
            if !editor::request_quit(&mut state) {
                std::process::exit(0);
            }
        }

        clear_background(BLACK);

        let mut viewport = egui::Rect::NOTHING;
        egui_macroquad::ui(|ctx| {
            ctx.set_visuals(egui::Visuals::dark());
            viewport = editor::show_panels(ctx, &mut scene, &mut state);
        });

        editor::handle_shortcuts(&mut scene, &mut state);
        editor::handle_viewport_input(&viewport, &mut scene, &mut state);
        state.playback.update(&mut scene, get_frame_time());
        editor::update_export(&mut state, font.as_ref());
        editor::update_project(&scene, &mut state);

        if let Some(request) = editor::take_font_request(&mut state) {
            let path = request.unwrap_or_else(|| DEFAULT_FONT.to_owned());
            font = load_ttf_font(&path).await.ok();
        }

        let center = [viewport.center().x, viewport.center().y];
        let size = [viewport.width(), viewport.height()];
        let time = editor::particle_time(&state);
        let particles = collect_particles(&scene.objects, &scene.timeline, time);
        let boost = scene.lighting.glow_boost;

        if state.preview_camera {
            let view = editor::camera_view(&scene, &state);
            let fit = (size[0] / FRAME_WIDTH).min(size[1] / FRAME_HEIGHT).max(0.01);
            let frame = [FRAME_WIDTH * fit, FRAME_HEIGHT * fit];
            let preview = ViewCamera {
                offset: view.center,
                zoom: view.zoom * fit,
                rotation: view.rotation,
            };
            renderer::draw_scene(&scene, &preview, None, center, size, false, font.as_ref(), time);
            renderer::draw_particles(&particles, &preview, center, boost);
            renderer::draw_effects(&scene.effects, center, frame);
            renderer::draw_letterbox(center, size, frame);
        } else {
            renderer::draw_scene(
                &scene,
                &state.camera,
                state.selected,
                center,
                size,
                true,
                font.as_ref(),
                time,
            );
            renderer::draw_particles(&particles, &state.camera, center, boost);
            renderer::draw_physics_debug(
                &scene,
                &state.camera,
                &state.debug,
                &state.playback.contact_points(),
                center,
            );
            editor::draw_camera_frame(&scene, &state, center);
            editor::draw_gizmo(&scene, &state, center);
        }

        state.commit(&scene);

        egui_macroquad::draw();
        next_frame().await;
    }
}