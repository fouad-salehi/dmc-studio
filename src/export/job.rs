use macroquad::prelude::*;

use super::image_ops::{downscale, flip_rows, Accumulator};
use super::settings::ExportSettings;
use super::sink::{ffmpeg_available, Sink};
use crate::core::camera::FRAME_WIDTH;
use crate::core::particles::collect;
use crate::core::scene::Scene;
use crate::engine::recording::{simulate, Recording};
use crate::renderer::{draw_effects, draw_particles, draw_scene, ViewCamera};

pub enum JobState {
    Running,
    Finished(String),
    Failed(String),
}

pub struct ExportJob {
    settings: ExportSettings,
    base: Scene,
    recording: Recording,
    target: RenderTarget,
    flip: bool,
    supersample: u32,
    out_width: u32,
    out_height: u32,
    sink: Option<Sink>,
    next: u32,
    total: u32,
}

fn begin_target(target: &RenderTarget, width: f32, height: f32) {
    set_camera(&Camera2D {
        zoom: vec2(2.0 / width, 2.0 / height),
        target: vec2(width * 0.5, height * 0.5),
        render_target: Some(target.clone()),
        ..Default::default()
    });
}

fn detect_flip(target: &RenderTarget, width: u32, height: u32) -> bool {
    begin_target(target, width as f32, height as f32);
    clear_background(BLACK);
    draw_rectangle(0.0, 0.0, 16.0, 16.0, WHITE);
    set_default_camera();

    let image = target.texture.get_texture_data();
    let w = image.width as usize;
    let h = image.height as usize;
    if w < 24 || h < 24 || image.bytes.len() < w * h * 4 {
        return false;
    }
    let red_at = |x: usize, y: usize| image.bytes[(y * w + x) * 4];
    if red_at(4, 4) > 128 {
        false
    } else {
        red_at(4, h - 5) > 128
    }
}

impl ExportJob {
    pub fn start(scene: &Scene, settings: ExportSettings) -> Result<ExportJob, String> {
        let mut settings = settings;
        settings.sanitize();

        if settings.format.uses_ffmpeg() && !ffmpeg_available() {
            return Err(
                "ffmpeg was not found. Install ffmpeg and add it to your PATH, or export PNG or GIF instead."
                    .to_owned(),
            );
        }

        let out_width = settings.width;
        let out_height = settings.height();
        let supersample = settings.supersample();
        let target = render_target(out_width * supersample, out_height * supersample);
        let flip = detect_flip(&target, out_width * supersample, out_height * supersample);

        let end = settings.start + settings.duration + 1.0;
        let recording = simulate(scene, end);
        let sink = Sink::open(&settings, out_width, out_height)?;
        let total = settings.frames();

        Ok(ExportJob {
            settings,
            base: scene.clone(),
            recording,
            target,
            flip,
            supersample,
            out_width,
            out_height,
            sink: Some(sink),
            next: 0,
            total,
        })
    }

    pub fn progress(&self) -> (u32, u32) {
        (self.next, self.total)
    }

    pub fn cancel(mut self) {
        if let Some(sink) = self.sink.take() {
            sink.abort();
        }
    }

    fn render_sample(&self, time: f32, font: Option<&Font>) -> Vec<u8> {
        let rt_width = self.out_width * self.supersample;
        let rt_height = self.out_height * self.supersample;

        let mut scene = self.base.clone();
        self.recording.apply(&mut scene, time);
        scene.apply_timeline_visual(time);

        let follow = self.recording.follow_at(time);
        let view = scene.camera.resolve(follow, time);
        let fit = rt_width as f32 / FRAME_WIDTH;
        let camera = ViewCamera {
            offset: view.center,
            zoom: view.zoom * fit,
            rotation: view.rotation,
        };

        let particles = collect(&scene.objects, &scene.timeline, time);
        let size = [rt_width as f32, rt_height as f32];
        let center = [size[0] * 0.5, size[1] * 0.5];
        let alpha = if self.settings.transparent { 0.0 } else { 1.0 };
        let background = Color::new(
            self.settings.background[0],
            self.settings.background[1],
            self.settings.background[2],
            alpha,
        );

        begin_target(&self.target, size[0], size[1]);
        clear_background(background);
        draw_scene(&scene, &camera, None, center, size, false, font, time);
        draw_particles(&particles, &camera, center, scene.lighting.glow_boost);
        draw_effects(&scene.effects, center, size);
        set_default_camera();

        let mut bytes = self.target.texture.get_texture_data().bytes;
        if self.flip {
            flip_rows(&mut bytes, rt_width, rt_height);
        }
        if self.supersample > 1 {
            downscale(&bytes, rt_width, rt_height, self.supersample)
        } else {
            bytes
        }
    }

    fn render_frame(&self, index: u32, font: Option<&Font>) -> Vec<u8> {
        let frame_time = self.settings.frame_time(index);
        let samples = self.settings.effective_samples();
        let pixels = (self.out_width * self.out_height) as usize;
        let mut accumulator = Accumulator::new(pixels);
        for sample in 0..samples {
            let time = self.settings.sample_time(frame_time, sample);
            accumulator.add(&self.render_sample(time, font));
        }
        accumulator.finish()
    }

    pub fn step(&mut self, font: Option<&Font>, budget: f64) -> JobState {
        let started = get_time();

        while self.next < self.total {
            let rgba = self.render_frame(self.next, font);
            let result = match self.sink.as_mut() {
                Some(sink) => sink.write(&rgba, self.out_width, self.out_height, self.next),
                None => Err("The output is closed".to_owned()),
            };
            if let Err(message) = result {
                if let Some(sink) = self.sink.take() {
                    sink.abort();
                }
                return JobState::Failed(message);
            }
            self.next += 1;
            if get_time() - started >= budget {
                break;
            }
        }

        if self.next >= self.total {
            return match self.sink.take() {
                Some(sink) => match sink.finish() {
                    Ok(message) => JobState::Finished(message),
                    Err(message) => JobState::Failed(message),
                },
                None => JobState::Failed("The output is closed".to_owned()),
            };
        }
        JobState::Running
    }
}