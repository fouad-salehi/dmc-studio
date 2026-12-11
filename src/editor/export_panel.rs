use egui_macroquad::egui;
use macroquad::prelude::Font;

use super::EditorState;
use crate::core::scene::Scene;
use crate::export::job::{ExportJob, JobState};
use crate::export::settings::{ExportFormat, ExportSettings, WIDTH_PRESETS};

pub struct ExportState {
    pub settings: ExportSettings,
    pub window_open: bool,
    pub job: Option<ExportJob>,
    pub message: String,
}

impl Default for ExportState {
    fn default() -> Self {
        Self {
            settings: ExportSettings::default(),
            window_open: false,
            job: None,
            message: String::new(),
        }
    }
}

pub fn show_window(ctx: &egui::Context, scene: &Scene, state: &mut EditorState) {
    let mut open = state.export.window_open;
    let playhead = state.timeline_view.playhead;
    egui::Window::new("Export")
        .open(&mut open)
        .resizable(false)
        .show(ctx, |ui| {
            window_body(ui, scene, &mut state.export, playhead);
        });
    state.export.window_open = open;
}

fn window_body(ui: &mut egui::Ui, scene: &Scene, export: &mut ExportState, playhead: f32) {
    if export.job.is_some() {
        let (done, total) = export
            .job
            .as_ref()
            .map(|job| job.progress())
            .unwrap_or((0, 1));
        ui.label("Exporting...");
        ui.add(
            egui::ProgressBar::new(done as f32 / total.max(1) as f32)
                .text(format!("{done} / {total}")),
        );
        if ui.button("Cancel").clicked() {
            if let Some(job) = export.job.take() {
                job.cancel();
            }
            export.message = "Export canceled".to_owned();
        }
        return;
    }

    let settings = &mut export.settings;

    egui::ComboBox::from_label("Format")
        .selected_text(settings.format.label())
        .show_ui(ui, |ui| {
            for format in ExportFormat::ALL {
                ui.selectable_value(&mut settings.format, format, format.label());
            }
        });

    let size_label = format!("{} x {}", settings.width, settings.height());
    egui::ComboBox::from_label("Size")
        .selected_text(size_label)
        .show_ui(ui, |ui| {
            for width in WIDTH_PRESETS {
                let label = format!("{} x {}", width, ExportSettings::height_for(width));
                ui.selectable_value(&mut settings.width, width, label);
            }
        });

    if settings.format.is_single_frame() {
        ui.label("Exports the frame at the playhead.");
    } else {
        ui.horizontal(|ui| {
            ui.label("FPS");
            ui.add(egui::DragValue::new(&mut settings.fps).speed(0.2));
        });
        ui.horizontal(|ui| {
            ui.label("Start");
            ui.add(egui::DragValue::new(&mut settings.start).speed(0.02).suffix(" s"));
        });
        ui.horizontal(|ui| {
            ui.label("Duration");
            ui.add(egui::DragValue::new(&mut settings.duration).speed(0.02).suffix(" s"));
        });
        if ui.button("Use timeline length").clicked() {
            settings.fps = scene.timeline.fps;
            settings.duration = scene.timeline.duration;
            settings.start = 0.0;
        }
    }

    ui.horizontal(|ui| {
        ui.label("Quality");
        ui.add(egui::Slider::new(&mut settings.quality, 0..=100));
    });

    ui.horizontal(|ui| {
        ui.label("Background");
        ui.color_edit_button_rgb(&mut settings.background);
    });
    let can_be_transparent = settings.format.supports_transparency();
    ui.add_enabled(
        can_be_transparent,
        egui::Checkbox::new(&mut settings.transparent, "Transparent background"),
    );

    ui.separator();
    ui.label("Motion blur");
    ui.horizontal(|ui| {
        ui.label("Samples");
        ui.add(egui::Slider::new(&mut settings.motion_blur, 1..=16));
    });
    ui.horizontal(|ui| {
        ui.label("Shutter");
        ui.add(egui::Slider::new(&mut settings.shutter, 0.0..=1.0));
    });
    ui.checkbox(&mut settings.antialias, "Antialiasing");

    ui.separator();
    ui.horizontal(|ui| {
        ui.label("Name");
        ui.text_edit_singleline(&mut settings.name);
    });

    settings.sanitize();

    let frames = settings.frames();
    ui.label(format!(
        "{} x {}, {} frame{}, {} sample{} per frame",
        settings.width,
        settings.height(),
        frames,
        if frames == 1 { "" } else { "s" },
        settings.effective_samples(),
        if settings.effective_samples() == 1 { "" } else { "s" },
    ));
    ui.label(format!("Output: {}", settings.output_path().display()));

    if ui.button("Export").clicked() {
        let mut run = settings.clone();
        if run.format.is_single_frame() {
            run.start = playhead;
        }
        match ExportJob::start(scene, run) {
            Ok(job) => {
                export.job = Some(job);
                export.message.clear();
            }
            Err(message) => export.message = message,
        }
    }

    if !export.message.is_empty() {
        ui.label(&export.message);
    }
}

pub fn update(state: &mut EditorState, font: Option<&Font>) {
    let outcome = match state.export.job.as_mut() {
        Some(job) => job.step(font, 0.04),
        None => return,
    };
    match outcome {
        JobState::Running => {}
        JobState::Finished(message) => {
            state.export.job = None;
            state.export.message = message;
        }
        JobState::Failed(message) => {
            state.export.job = None;
            state.export.message = format!("Export failed: {message}");
        }
    }
}