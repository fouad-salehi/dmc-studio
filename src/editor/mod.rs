mod export_panel;
mod gizmo;
mod history;
mod project_panel;
mod timeline_panel;

use egui_macroquad::egui;
use macroquad::prelude::*;

use crate::animation::Easing;
use crate::core::body::BodyType;
use crate::core::camera::{CameraView, CAMERA_ID, FRAME_HEIGHT, FRAME_WIDTH};
use crate::core::effects::EFFECTS_ID;
use crate::core::lighting::LIGHTING_ID;
use crate::core::object::{Object, ObjectId, Shape};
use crate::core::particles::{EmitMode, Emitter, ParticleShape, Preset};
use crate::core::scene::Scene;
use crate::core::text::{RevealStyle, TextSettings};
use crate::core::timeline::{Property, Timeline};
use crate::engine::{PlayMode, Playback};
use crate::renderer::{DebugView, ViewCamera};
use export_panel::ExportState;
use history::History;
use project_panel::ProjectState;
use timeline_panel::TimelineView;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Tool {
    #[default]
    Select,
    Move,
    Rotate,
    Scale,
    Rectangle,
    Circle,
}

const TOOLS: [(Tool, &str); 6] = [
    (Tool::Select, "Select (Q)"),
    (Tool::Move, "Move (W)"),
    (Tool::Rotate, "Rotate (E)"),
    (Tool::Scale, "Scale (R)"),
    (Tool::Rectangle, "Rectangle"),
    (Tool::Circle, "Circle"),
];

#[derive(Clone, Copy, Default)]
enum Drag {
    #[default]
    None,
    Move { grab: [f32; 2] },
    Rotate { start_angle: f32, start_rotation: f32 },
    Scale { start_dist: f32, start_scale: [f32; 2] },
}

pub struct EditorState {
    pub selected: Option<ObjectId>,
    pub camera: ViewCamera,
    pub tool: Tool,
    pub snap: bool,
    pub snap_step: f32,
    pub playback: Playback,
    pub debug: DebugView,
    pub impulse: [f32; 2],
    pub timeline_view: TimelineView,
    pub preview_camera: bool,
    pub export: ExportState,
    pub project: ProjectState,
    history: History,
    drag: Drag,
    panning: bool,
    last_mouse: [f32; 2],
    pointer_over_ui: bool,
    keyboard_captured: bool,
}

fn is_special(id: ObjectId) -> bool {
    id == CAMERA_ID || id == EFFECTS_ID || id == LIGHTING_ID
}

impl EditorState {
    pub fn new(scene: &Scene) -> Self {
        Self {
            selected: None,
            camera: ViewCamera {
                offset: [0.0, 60.0],
                zoom: 1.0,
                rotation: 0.0,
            },
            tool: Tool::Select,
            snap: false,
            snap_step: 10.0,
            playback: Playback::default(),
            debug: DebugView {
                shapes: false,
                velocities: true,
                contacts: true,
            },
            impulse: [800.0, -200.0],
            timeline_view: TimelineView::default(),
            preview_camera: false,
            export: ExportState::default(),
            project: ProjectState::new(scene),
            history: History::new(scene),
            drag: Drag::None,
            panning: false,
            last_mouse: [0.0, 0.0],
            pointer_over_ui: false,
            keyboard_captured: false,
        }
    }

    fn editing(&self) -> bool {
        self.playback.mode() == PlayMode::Stopped && self.export.job.is_none()
    }

    pub fn commit(&mut self, scene: &Scene) {
        if !self.editing() {
            return;
        }
        self.history.update(scene, mouse_busy());
    }

    fn undo_now(&mut self, scene: &mut Scene) {
        if self.editing() && self.history.undo(scene) {
            self.validate_selection(scene);
        }
    }

    fn redo_now(&mut self, scene: &mut Scene) {
        if self.editing() && self.history.redo(scene) {
            self.validate_selection(scene);
        }
    }

    fn validate_selection(&mut self, scene: &Scene) {
        if let Some(id) = self.selected {
            if !is_special(id) && scene.get(id).is_none() {
                self.selected = None;
            }
        }
    }

    fn scrub_to(&mut self, scene: &mut Scene, time: f32) {
        let duration = scene.timeline.duration;
        let time = scene.timeline.snap(time.clamp(0.0, duration));
        self.timeline_view.playhead = time;
        scene.apply_timeline(time);
        self.history.rebase(scene);
    }

    fn reapply_timeline(&mut self, scene: &mut Scene) {
        scene.apply_timeline(self.timeline_view.playhead);
    }

    fn step_frames(&mut self, scene: &mut Scene, delta: i32) {
        let frame = scene.timeline.time_to_frame(self.timeline_view.playhead) as i32;
        let total = scene.timeline.total_frames() as i32;
        let target = (frame + delta).clamp(0, total);
        let time = scene.timeline.frame_to_time(target as u32);
        self.scrub_to(scene, time);
    }
}

pub fn update_export(state: &mut EditorState, font: Option<&Font>) {
    export_panel::update(state, font);
}

pub fn update_project(scene: &Scene, state: &mut EditorState) {
    project_panel::update(scene, state);
}

pub fn request_quit(state: &mut EditorState) -> bool {
    project_panel::request_quit(state)
}

pub fn take_font_request(state: &mut EditorState) -> Option<Option<String>> {
    state.project.font_request.take()
}

pub fn particle_time(state: &EditorState) -> f32 {
    if state.playback.mode() != PlayMode::Stopped {
        state.playback.time()
    } else {
        state.timeline_view.playhead
    }
}

pub fn camera_view(scene: &Scene, state: &EditorState) -> CameraView {
    let playing = state.playback.mode() != PlayMode::Stopped;
    let time = particle_time(state);
    let follow_point = if playing {
        state.playback.follow_point()
    } else {
        scene
            .camera
            .follow
            .and_then(|id| scene.get(id))
            .map(|o| o.transform.position)
    };
    scene.camera.resolve(follow_point, time)
}

fn mouse_busy() -> bool {
    is_mouse_button_down(MouseButton::Left)
        || is_mouse_button_down(MouseButton::Right)
        || is_mouse_button_down(MouseButton::Middle)
}

fn snap_to(value: f32, enabled: bool, step: f32) -> f32 {
    if enabled && step > 0.0 {
        (value / step).round() * step
    } else {
        value
    }
}

fn angle_of(origin: [f32; 2], point: [f32; 2]) -> f32 {
    (point[1] - origin[1]).atan2(point[0] - origin[0]).to_degrees()
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

pub fn show_panels(ctx: &egui::Context, scene: &mut Scene, state: &mut EditorState) -> egui::Rect {
    let editing = state.editing();

    egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
        ui.horizontal(|ui| {
            if ui.button("Project...").clicked() {
                state.project.window_open = true;
            }
            let marker = if state.project.dirty { "*" } else { "" };
            ui.label(format!("{}{}", state.project.project.name, marker));
            ui.separator();
            ui.add_enabled_ui(editing, |ui| {
                for (tool, label) in TOOLS {
                    ui.selectable_value(&mut state.tool, tool, label);
                }
            });
            ui.separator();
            ui.checkbox(&mut state.snap, "Snap");
            ui.add(egui::DragValue::new(&mut state.snap_step).speed(1.0));
            ui.separator();
            ui.label("Debug:");
            ui.checkbox(&mut state.debug.shapes, "Shapes");
            ui.checkbox(&mut state.debug.velocities, "Velocity");
            ui.checkbox(&mut state.debug.contacts, "Contacts");
            ui.separator();
            ui.checkbox(&mut state.preview_camera, "Camera Preview");
            ui.separator();
            if ui.button("Export...").clicked() {
                state.export.window_open = true;
            }
            ui.separator();
            if ui
                .add_enabled(editing && state.history.can_undo(), egui::Button::new("Undo"))
                .clicked()
            {
                state.undo_now(scene);
            }
            if ui
                .add_enabled(editing && state.history.can_redo(), egui::Button::new("Redo"))
                .clicked()
            {
                state.redo_now(scene);
            }
        });
    });

    egui::TopBottomPanel::bottom("timeline")
        .default_height(260.0)
        .show(ctx, |ui| {
            timeline_panel::show(ui, scene, state);
        });

    egui::SidePanel::left("hierarchy")
        .default_width(220.0)
        .show(ctx, |ui| {
            ui.heading("Hierarchy");
            ui.separator();
            ui.add_enabled_ui(editing, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("+ Rectangle").clicked() {
                        let id = scene.add(
                            "Rectangle",
                            Shape::Rectangle { width: 100.0, height: 100.0 },
                            state.camera.offset,
                        );
                        state.selected = Some(id);
                    }
                    if ui.button("+ Circle").clicked() {
                        let id = scene.add("Circle", Shape::Circle { radius: 50.0 }, state.camera.offset);
                        state.selected = Some(id);
                    }
                    if ui.button("+ Ground").clicked() {
                        let id = scene.add(
                            "Ground",
                            Shape::Rectangle { width: 1600.0, height: 200.0 },
                            [state.camera.offset[0], state.camera.offset[1] + 320.0],
                        );
                        if let Some(obj) = scene.get_mut(id) {
                            obj.physics.body_type = BodyType::Static;
                            obj.color = [0.35, 0.35, 0.35, 1.0];
                        }
                        state.selected = Some(id);
                    }
                });
                ui.horizontal(|ui| {
                    if ui.button("+ Text").clicked() {
                        let id = scene.add_text(state.camera.offset);
                        state.selected = Some(id);
                    }
                    ui.menu_button("+ Emitter", |ui| {
                        for preset in Preset::ALL {
                            if ui.button(preset.label()).clicked() {
                                let id = scene.add_emitter(preset, state.camera.offset);
                                state.selected = Some(id);
                                ui.close_menu();
                            }
                        }
                    });
                });
            });
            ui.separator();
            if ui
                .selectable_label(state.selected == Some(CAMERA_ID), "Camera")
                .clicked()
            {
                state.selected = Some(CAMERA_ID);
            }
            if ui
                .selectable_label(state.selected == Some(EFFECTS_ID), "Effects")
                .clicked()
            {
                state.selected = Some(EFFECTS_ID);
            }
            if ui
                .selectable_label(state.selected == Some(LIGHTING_ID), "Lighting")
                .clicked()
            {
                state.selected = Some(LIGHTING_ID);
            }
            for obj in &scene.objects {
                let is_selected = state.selected == Some(obj.id);
                if ui.selectable_label(is_selected, &obj.name).clicked() {
                    state.selected = Some(obj.id);
                }
            }
            if let Some(id) = state.selected.filter(|id| !is_special(*id)) {
                ui.separator();
                ui.add_enabled_ui(editing, |ui| {
                    ui.horizontal(|ui| {
                        if ui.button("Duplicate").clicked() {
                            if let Some(new_id) = scene.duplicate(id) {
                                state.selected = Some(new_id);
                            }
                        }
                        if ui.button("Delete").clicked() {
                            scene.remove(id);
                            state.selected = None;
                        }
                    });
                });
            }
        });

    egui::SidePanel::right("inspector")
        .default_width(340.0)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Inspector");
                ui.separator();
                match state.selected {
                    Some(CAMERA_ID) => {
                        let playhead = state.timeline_view.playhead;
                        ui.add_enabled_ui(editing, |ui| camera_inspector_ui(ui, scene, playhead));
                    }
                    Some(EFFECTS_ID) => {
                        let playhead = state.timeline_view.playhead;
                        ui.add_enabled_ui(editing, |ui| effects_inspector_ui(ui, scene, playhead));
                    }
                    Some(LIGHTING_ID) => {
                        let playhead = state.timeline_view.playhead;
                        ui.add_enabled_ui(editing, |ui| lighting_inspector_ui(ui, scene, playhead));
                    }
                    Some(id) if scene.get(id).is_some() => {
                        let playhead = state.timeline_view.playhead;
                        if let Some((obj, timeline)) = scene.object_with_timeline(id) {
                            ui.add_enabled_ui(editing, |ui| inspector_ui(ui, obj, timeline, playhead));
                        }
                    }
                    _ => {
                        ui.label("No selection");
                        ui.separator();
                        ui.add_enabled_ui(editing, |ui| scene_ui(ui, scene));
                    }
                }
            });
        });

    export_panel::show_window(ctx, scene, state);
    project_panel::show_window(ctx, scene, state);

    state.pointer_over_ui = ctx.is_pointer_over_area();
    state.keyboard_captured = ctx.wants_keyboard_input();

    ctx.available_rect()
}

fn scene_ui(ui: &mut egui::Ui, scene: &mut Scene) {
    ui.label("Scene");
    ui.horizontal(|ui| {
        ui.label("Gravity");
        ui.add(egui::DragValue::new(&mut scene.gravity[0]).speed(5.0));
        ui.add(egui::DragValue::new(&mut scene.gravity[1]).speed(5.0));
    });
}

fn special_key_button(
    ui: &mut egui::Ui,
    timeline: &mut Timeline,
    owner: ObjectId,
    property: Property,
    value: f32,
    playhead: f32,
) {
    let snapped = timeline.snap(playhead);
    let existing = timeline
        .track(owner, property)
        .and_then(|track| track.curve.key_at(snapped));
    let label = if existing.is_some() { "Unkey" } else { "Key" };
    if ui.small_button(label).clicked() {
        match existing {
            Some(index) => {
                timeline.remove_key(owner, property, index);
            }
            None => {
                timeline.set_key(owner, property, snapped, value, Easing::Linear);
            }
        }
    }
}

fn camera_inspector_ui(ui: &mut egui::Ui, scene: &mut Scene, playhead: f32) {
    let (camera, timeline, objects) = scene.camera_parts();

    ui.label("Camera");
    ui.separator();

    ui.horizontal(|ui| {
        ui.label("Position");
        ui.add(egui::DragValue::new(&mut camera.position[0]).speed(1.0));
        special_key_button(ui, timeline, CAMERA_ID, Property::CameraX, camera.position[0], playhead);
        ui.add(egui::DragValue::new(&mut camera.position[1]).speed(1.0));
        special_key_button(ui, timeline, CAMERA_ID, Property::CameraY, camera.position[1], playhead);
    });

    ui.horizontal(|ui| {
        ui.label("Zoom");
        ui.add(egui::DragValue::new(&mut camera.zoom).speed(0.01));
        camera.zoom = camera.zoom.clamp(0.05, 20.0);
        special_key_button(ui, timeline, CAMERA_ID, Property::CameraZoom, camera.zoom, playhead);
    });

    ui.horizontal(|ui| {
        ui.label("Rotation");
        ui.add(egui::DragValue::new(&mut camera.rotation).speed(0.5).suffix("°"));
        special_key_button(ui, timeline, CAMERA_ID, Property::CameraRotation, camera.rotation, playhead);
    });

    ui.separator();
    ui.label("Shake");
    ui.horizontal(|ui| {
        ui.label("Amount");
        ui.add(egui::DragValue::new(&mut camera.shake).speed(0.5));
        camera.shake = camera.shake.max(0.0);
        special_key_button(ui, timeline, CAMERA_ID, Property::CameraShake, camera.shake, playhead);
    });
    ui.horizontal(|ui| {
        ui.label("Frequency");
        ui.add(egui::DragValue::new(&mut camera.shake_frequency).speed(0.1).suffix(" Hz"));
        camera.shake_frequency = camera.shake_frequency.clamp(0.1, 60.0);
    });

    ui.separator();
    ui.label("Follow");
    let follow_label = match camera.follow {
        Some(id) => objects
            .iter()
            .find(|o| o.id == id)
            .map(|o| o.name.clone())
            .unwrap_or_else(|| "?".to_string()),
        None => "None".to_string(),
    };
    egui::ComboBox::from_label("Target")
        .selected_text(follow_label)
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut camera.follow, None, "None");
            for obj in objects {
                ui.selectable_value(&mut camera.follow, Some(obj.id), obj.name.clone());
            }
        });
    ui.horizontal(|ui| {
        ui.label("Smoothing");
        ui.add(egui::DragValue::new(&mut camera.follow_smoothing).speed(0.01).suffix("s"));
        camera.follow_smoothing = camera.follow_smoothing.max(0.0);
    });
}

fn effects_inspector_ui(ui: &mut egui::Ui, scene: &mut Scene, playhead: f32) {
    let (effects, timeline) = scene.effects_parts();

    ui.label("Effects");
    ui.separator();

    ui.label("Fade");
    ui.horizontal(|ui| {
        ui.label("Amount");
        ui.add(egui::DragValue::new(&mut effects.fade).speed(0.01));
        effects.fade = effects.fade.clamp(0.0, 1.0);
        special_key_button(ui, timeline, EFFECTS_ID, Property::Fade, effects.fade, playhead);
    });
    ui.horizontal(|ui| {
        ui.label("Color");
        ui.color_edit_button_rgb(&mut effects.fade_color);
    });

    ui.separator();
    ui.label("Flash");
    ui.horizontal(|ui| {
        ui.label("Amount");
        ui.add(egui::DragValue::new(&mut effects.flash).speed(0.01));
        effects.flash = effects.flash.clamp(0.0, 1.0);
        special_key_button(ui, timeline, EFFECTS_ID, Property::Flash, effects.flash, playhead);
    });
    ui.horizontal(|ui| {
        ui.label("Color");
        ui.color_edit_button_rgb(&mut effects.flash_color);
    });

    ui.separator();
    ui.label("Effects show in Camera Preview and in exports.");
}

fn lighting_inspector_ui(ui: &mut egui::Ui, scene: &mut Scene, playhead: f32) {
    let (lighting, timeline) = scene.lighting_parts();

    ui.label("Lighting");
    ui.separator();

    ui.label("Shadow");
    ui.horizontal(|ui| {
        ui.label("Opacity");
        ui.add(egui::DragValue::new(&mut lighting.shadow_opacity).speed(0.01));
        lighting.sanitize();
        special_key_button(
            ui,
            timeline,
            LIGHTING_ID,
            Property::ShadowOpacity,
            lighting.shadow_opacity,
            playhead,
        );
    });
    ui.horizontal(|ui| {
        ui.label("Angle");
        ui.add(egui::DragValue::new(&mut lighting.shadow_angle).speed(0.5).suffix("°"));
        special_key_button(
            ui,
            timeline,
            LIGHTING_ID,
            Property::ShadowAngle,
            lighting.shadow_angle,
            playhead,
        );
    });
    ui.horizontal(|ui| {
        ui.label("Distance");
        ui.add(egui::DragValue::new(&mut lighting.shadow_distance).speed(0.5).suffix(" px"));
        lighting.sanitize();
        special_key_button(
            ui,
            timeline,
            LIGHTING_ID,
            Property::ShadowDistance,
            lighting.shadow_distance,
            playhead,
        );
    });
    ui.horizontal(|ui| {
        ui.label("Softness");
        ui.add(egui::DragValue::new(&mut lighting.shadow_softness).speed(0.5).suffix(" px"));
        lighting.sanitize();
        special_key_button(
            ui,
            timeline,
            LIGHTING_ID,
            Property::ShadowSoftness,
            lighting.shadow_softness,
            playhead,
        );
    });

    ui.separator();
    ui.label("Glow");
    ui.horizontal(|ui| {
        ui.label("Boost");
        ui.add(egui::DragValue::new(&mut lighting.glow_boost).speed(0.01));
        lighting.sanitize();
        special_key_button(
            ui,
            timeline,
            LIGHTING_ID,
            Property::GlowBoost,
            lighting.glow_boost,
            playhead,
        );
    });

    ui.separator();
    ui.label("Each object sets its own Glow and Casts Shadow.");
}

fn key_button(
    ui: &mut egui::Ui,
    obj: &Object,
    timeline: &mut Timeline,
    property: Property,
    playhead: f32,
) {
    let snapped = timeline.snap(playhead);
    let existing = timeline
        .track(obj.id, property)
        .and_then(|track| track.curve.key_at(snapped));
    let label = if existing.is_some() { "Unkey" } else { "Key" };
    if ui.small_button(label).clicked() {
        match existing {
            Some(index) => {
                timeline.remove_key(obj.id, property, index);
            }
            None => {
                timeline.set_key(obj.id, property, snapped, property.read(obj), Easing::Linear);
            }
        }
    }
}

fn drag_row(ui: &mut egui::Ui, label: &str, value: &mut f32, speed: f64, suffix: &str) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(egui::DragValue::new(value).speed(speed).suffix(suffix));
    });
}

fn text_ui(ui: &mut egui::Ui, text: &mut TextSettings, start_here: f32) {
    ui.separator();
    ui.label("Text");

    ui.text_edit_singleline(&mut text.content);
    drag_row(ui, "Size", &mut text.size, 0.5, " px");

    egui::ComboBox::from_label("Reveal")
        .selected_text(text.style.label())
        .show_ui(ui, |ui| {
            for style in RevealStyle::ALL {
                ui.selectable_value(&mut text.style, style, style.label());
            }
        });

    if text.style != RevealStyle::None {
        ui.horizontal(|ui| {
            ui.label("Start");
            ui.add(egui::DragValue::new(&mut text.start).speed(0.01).suffix("s"));
            if ui.small_button("At playhead").clicked() {
                text.start = start_here;
            }
        });
        drag_row(ui, "Duration", &mut text.duration, 0.02, " s");
    }

    text.sanitize();
}

fn emitter_ui(ui: &mut egui::Ui, emitter: &mut Emitter, start_here: f32) {
    ui.separator();
    ui.label("Particle Emitter");

    egui::ComboBox::from_label("Preset")
        .selected_text(emitter.preset.label())
        .show_ui(ui, |ui| {
            for preset in Preset::ALL {
                if ui
                    .selectable_label(emitter.preset == preset, preset.label())
                    .clicked()
                {
                    if preset == Preset::Custom {
                        emitter.preset = Preset::Custom;
                    } else {
                        emitter.apply_preset(preset);
                    }
                }
            }
        });

    egui::ComboBox::from_label("Mode")
        .selected_text(emitter.mode.label())
        .show_ui(ui, |ui| {
            for mode in EmitMode::ALL {
                ui.selectable_value(&mut emitter.mode, mode, mode.label());
            }
        });

    ui.horizontal(|ui| {
        ui.label("Start");
        ui.add(egui::DragValue::new(&mut emitter.start).speed(0.01).suffix("s"));
        if ui.small_button("At playhead").clicked() {
            emitter.start = start_here;
        }
    });

    match emitter.mode {
        EmitMode::Stream => {
            drag_row(ui, "Rate", &mut emitter.rate, 0.5, " /s");
            drag_row(ui, "Duration (0 = endless)", &mut emitter.duration, 0.02, " s");
        }
        EmitMode::Burst => {
            ui.horizontal(|ui| {
                ui.label("Count");
                ui.add(egui::DragValue::new(&mut emitter.count).speed(1.0));
            });
        }
    }

    drag_row(ui, "Lifetime", &mut emitter.lifetime, 0.02, " s");
    drag_row(ui, "Lifetime Variation", &mut emitter.lifetime_variation, 0.01, "");
    drag_row(ui, "Speed", &mut emitter.speed, 1.0, " px/s");
    drag_row(ui, "Speed Variation", &mut emitter.speed_variation, 0.01, "");
    drag_row(ui, "Angle", &mut emitter.angle, 0.5, "°");
    drag_row(ui, "Spread", &mut emitter.spread, 0.5, "°");
    drag_row(ui, "Gravity", &mut emitter.gravity, 5.0, " px/s²");
    drag_row(ui, "Drag", &mut emitter.drag, 0.01, "");
    drag_row(ui, "Size Start", &mut emitter.size_start, 0.2, " px");
    drag_row(ui, "Size End", &mut emitter.size_end, 0.2, " px");
    drag_row(ui, "Size Variation", &mut emitter.size_variation, 0.01, "");
    drag_row(ui, "Spin", &mut emitter.spin, 1.0, "°/s");
    drag_row(ui, "Glow", &mut emitter.glow, 0.01, "");

    egui::ComboBox::from_label("Shape")
        .selected_text(emitter.shape.label())
        .show_ui(ui, |ui| {
            for shape in ParticleShape::ALL {
                ui.selectable_value(&mut emitter.shape, shape, shape.label());
            }
        });

    ui.horizontal(|ui| {
        ui.label("Color Start");
        ui.color_edit_button_rgba_unmultiplied(&mut emitter.color_start);
    });
    ui.horizontal(|ui| {
        ui.label("Color End");
        ui.color_edit_button_rgba_unmultiplied(&mut emitter.color_end);
    });
    ui.horizontal(|ui| {
        ui.label("Seed");
        ui.add(egui::DragValue::new(&mut emitter.seed).speed(1.0));
    });

    emitter.sanitize();
}

fn inspector_ui(ui: &mut egui::Ui, obj: &mut Object, timeline: &mut Timeline, playhead: f32) {
    ui.text_edit_singleline(&mut obj.name);
    ui.checkbox(&mut obj.visible, "Visible");

    ui.separator();
    ui.label("Transform");
    ui.horizontal(|ui| {
        ui.label("Position");
        ui.add(egui::DragValue::new(&mut obj.transform.position[0]).speed(1.0));
        key_button(ui, obj, timeline, Property::PositionX, playhead);
        ui.add(egui::DragValue::new(&mut obj.transform.position[1]).speed(1.0));
        key_button(ui, obj, timeline, Property::PositionY, playhead);
    });
    ui.horizontal(|ui| {
        ui.label("Rotation");
        ui.add(egui::DragValue::new(&mut obj.transform.rotation).speed(0.5).suffix("°"));
        key_button(ui, obj, timeline, Property::Rotation, playhead);
    });
    ui.horizontal(|ui| {
        ui.label("Scale");
        ui.add(egui::DragValue::new(&mut obj.transform.scale[0]).speed(0.01));
        key_button(ui, obj, timeline, Property::ScaleX, playhead);
        ui.add(egui::DragValue::new(&mut obj.transform.scale[1]).speed(0.01));
        key_button(ui, obj, timeline, Property::ScaleY, playhead);
    });

    if obj.text.is_none() {
        ui.separator();
        ui.label("Shape");
        match &mut obj.shape {
            Shape::Rectangle { width, height } => {
                ui.horizontal(|ui| {
                    ui.label("Size");
                    ui.add(egui::DragValue::new(width).speed(1.0));
                    ui.add(egui::DragValue::new(height).speed(1.0));
                });
            }
            Shape::Circle { radius } => {
                ui.horizontal(|ui| {
                    ui.label("Radius");
                    ui.add(egui::DragValue::new(radius).speed(1.0));
                });
            }
        }
    }

    ui.separator();
    ui.label("Physics");
    let p = &mut obj.physics;
    egui::ComboBox::from_label("Body Type")
        .selected_text(p.body_type.label())
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut p.body_type, BodyType::Static, "Static");
            ui.selectable_value(&mut p.body_type, BodyType::Dynamic, "Dynamic");
            ui.selectable_value(&mut p.body_type, BodyType::Kinematic, "Kinematic");
        });
    ui.horizontal(|ui| {
        ui.label("Mass");
        ui.add(egui::DragValue::new(&mut p.mass).speed(0.05));
    });
    ui.horizontal(|ui| {
        ui.label("Gravity Scale");
        ui.add(egui::DragValue::new(&mut p.gravity_scale).speed(0.05));
    });
    ui.horizontal(|ui| {
        ui.label("Linear Velocity");
        ui.add(egui::DragValue::new(&mut p.linear_velocity[0]).speed(1.0));
        ui.add(egui::DragValue::new(&mut p.linear_velocity[1]).speed(1.0));
    });
    ui.horizontal(|ui| {
        ui.label("Angular Velocity");
        ui.add(egui::DragValue::new(&mut p.angular_velocity).speed(1.0).suffix("°/s"));
    });
    ui.horizontal(|ui| {
        ui.label("Friction");
        ui.add(egui::DragValue::new(&mut p.friction).speed(0.01));
    });
    ui.horizontal(|ui| {
        ui.label("Restitution");
        ui.add(egui::DragValue::new(&mut p.restitution).speed(0.01));
    });
    ui.horizontal(|ui| {
        ui.label("Linear Damping");
        ui.add(egui::DragValue::new(&mut p.linear_damping).speed(0.01));
    });
    ui.horizontal(|ui| {
        ui.label("Angular Damping");
        ui.add(egui::DragValue::new(&mut p.angular_damping).speed(0.01));
    });

    ui.separator();
    ui.horizontal(|ui| {
        ui.label("Opacity");
        ui.add(egui::DragValue::new(&mut obj.color[3]).speed(0.01));
        obj.color[3] = obj.color[3].clamp(0.0, 1.0);
        key_button(ui, obj, timeline, Property::Opacity, playhead);
    });
    ui.horizontal(|ui| {
        ui.label("Color");
        ui.color_edit_button_rgba_unmultiplied(&mut obj.color);
    });
    ui.horizontal(|ui| {
        ui.label("Glow");
        ui.add(egui::DragValue::new(&mut obj.glow).speed(0.01));
        obj.glow = obj.glow.clamp(0.0, 2.0);
    });
    ui.checkbox(&mut obj.shadow, "Casts Shadow");

    let start_here = timeline.snap(playhead);
    if let Some(emitter) = obj.emitter.as_mut() {
        emitter_ui(ui, emitter, start_here);
    }
    if let Some(text) = obj.text.as_mut() {
        text_ui(ui, text, start_here);
        let [width, height] = text.estimated_size();
        obj.shape = Shape::Rectangle { width, height };
    }
}

pub fn handle_shortcuts(scene: &mut Scene, state: &mut EditorState) {
    if state.keyboard_captured || state.export.job.is_some() {
        return;
    }

    if is_key_pressed(KeyCode::Space) {
        if state.playback.mode() == PlayMode::Playing {
            state.playback.pause();
        } else {
            state.playback.play(scene);
        }
    }

    if !state.editing() {
        return;
    }

    let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
    let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);

    if ctrl {
        if is_key_pressed(KeyCode::S) {
            project_panel::save(scene, state);
        } else if is_key_pressed(KeyCode::Z) && !mouse_busy() {
            if shift {
                state.redo_now(scene);
            } else {
                state.undo_now(scene);
            }
        } else if is_key_pressed(KeyCode::Y) && !mouse_busy() {
            state.redo_now(scene);
        } else if is_key_pressed(KeyCode::D) {
            if let Some(id) = state.selected {
                if let Some(new_id) = scene.duplicate(id) {
                    state.selected = Some(new_id);
                }
            }
        }
        return;
    }

    if is_key_pressed(KeyCode::Q) {
        state.tool = Tool::Select;
    }
    if is_key_pressed(KeyCode::W) {
        state.tool = Tool::Move;
    }
    if is_key_pressed(KeyCode::E) {
        state.tool = Tool::Rotate;
    }
    if is_key_pressed(KeyCode::R) {
        state.tool = Tool::Scale;
    }
    if is_key_pressed(KeyCode::Left) {
        state.step_frames(scene, -1);
    }
    if is_key_pressed(KeyCode::Right) {
        state.step_frames(scene, 1);
    }
    if is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::Backspace) {
        if state.selected.map(|id| !is_special(id)).unwrap_or(false) {
            if let Some(id) = state.selected.take() {
                scene.remove(id);
            }
        }
    }
    if is_key_pressed(KeyCode::F) {
        if state.selected == Some(CAMERA_ID) {
            let center = camera_view(scene, state).center;
            state.camera.offset = center;
        } else if let Some(obj) = state.selected.and_then(|id| scene.get(id)) {
            state.camera.offset = obj.transform.position;
        }
    }
}

pub fn handle_viewport_input(viewport: &egui::Rect, scene: &mut Scene, state: &mut EditorState) {
    let (mx, my) = mouse_position();
    let mouse = [mx, my];
    let last = state.last_mouse;
    state.last_mouse = mouse;

    if state.preview_camera {
        state.drag = Drag::None;
        state.panning = false;
        return;
    }

    let center = [viewport.center().x, viewport.center().y];
    let inside = viewport.contains(egui::pos2(mx, my)) && !state.pointer_over_ui;

    if inside {
        let (_, wheel_y) = mouse_wheel();
        if wheel_y != 0.0 {
            let world_before = state.camera.screen_to_world(mouse, center);
            let factor = if wheel_y > 0.0 { 1.1 } else { 1.0 / 1.1 };
            state.camera.zoom = (state.camera.zoom * factor).clamp(0.05, 20.0);
            state.camera.offset = [
                world_before[0] - (mouse[0] - center[0]) / state.camera.zoom,
                world_before[1] - (mouse[1] - center[1]) / state.camera.zoom,
            ];
        }
        if is_mouse_button_pressed(MouseButton::Middle) || is_mouse_button_pressed(MouseButton::Right) {
            state.panning = true;
        }
    }

    if state.panning {
        if is_mouse_button_down(MouseButton::Middle) || is_mouse_button_down(MouseButton::Right) {
            state.camera.offset[0] -= (mouse[0] - last[0]) / state.camera.zoom;
            state.camera.offset[1] -= (mouse[1] - last[1]) / state.camera.zoom;
        } else {
            state.panning = false;
        }
    }

    let world = state.camera.screen_to_world(mouse, center);

    if state.editing() {
        if inside && is_mouse_button_pressed(MouseButton::Left) {
            begin_left_press(scene, state, world);
        } else if is_mouse_button_down(MouseButton::Left) {
            update_drag(scene, state, world);
        }
    }

    if is_mouse_button_released(MouseButton::Left) {
        state.drag = Drag::None;
    }
}

fn begin_left_press(scene: &mut Scene, state: &mut EditorState, world: [f32; 2]) {
    match state.tool {
        Tool::Rectangle => {
            let p = [
                snap_to(world[0], state.snap, state.snap_step),
                snap_to(world[1], state.snap, state.snap_step),
            ];
            let id = scene.add("Rectangle", Shape::Rectangle { width: 100.0, height: 100.0 }, p);
            state.selected = Some(id);
            state.tool = Tool::Select;
            return;
        }
        Tool::Circle => {
            let p = [
                snap_to(world[0], state.snap, state.snap_step),
                snap_to(world[1], state.snap, state.snap_step),
            ];
            let id = scene.add("Circle", Shape::Circle { radius: 50.0 }, p);
            state.selected = Some(id);
            state.tool = Tool::Select;
            return;
        }
        _ => {}
    }

    let hit = scene
        .objects
        .iter()
        .rev()
        .find(|o| o.visible && o.contains_point(world))
        .map(|o| o.id);

    match hit {
        Some(id) => state.selected = Some(id),
        None => {
            if matches!(state.tool, Tool::Select | Tool::Move) {
                state.selected = None;
            }
        }
    }

    let Some(id) = state.selected else { return };
    let Some(obj) = scene.get(id) else { return };
    let pos = obj.transform.position;

    state.drag = match state.tool {
        Tool::Move => Drag::Move {
            grab: [world[0] - pos[0], world[1] - pos[1]],
        },
        Tool::Rotate => Drag::Rotate {
            start_angle: angle_of(pos, world),
            start_rotation: obj.transform.rotation,
        },
        Tool::Scale => Drag::Scale {
            start_dist: distance(pos, world).max(1.0),
            start_scale: obj.transform.scale,
        },
        _ => Drag::None,
    };
}

fn update_drag(scene: &mut Scene, state: &mut EditorState, world: [f32; 2]) {
    let Some(id) = state.selected else { return };
    let drag = state.drag;
    let snap = state.snap;
    let step = state.snap_step;
    let Some(obj) = scene.get_mut(id) else { return };

    match drag {
        Drag::None => {}
        Drag::Move { grab } => {
            obj.transform.position = [
                snap_to(world[0] - grab[0], snap, step),
                snap_to(world[1] - grab[1], snap, step),
            ];
        }
        Drag::Rotate { start_angle, start_rotation } => {
            let angle = angle_of(obj.transform.position, world);
            let rotation = start_rotation + (angle - start_angle);
            obj.transform.rotation = snap_to(rotation, snap, 15.0);
        }
        Drag::Scale { start_dist, start_scale } => {
            let factor = distance(obj.transform.position, world) / start_dist;
            obj.transform.scale = [
                snap_to(start_scale[0] * factor, snap, 0.1).max(0.01),
                snap_to(start_scale[1] * factor, snap, 0.1).max(0.01),
            ];
        }
    }
}

pub fn draw_gizmo(scene: &Scene, state: &EditorState, center: [f32; 2]) {
    if !state.editing() {
        return;
    }
    if let Some(obj) = state.selected.and_then(|id| scene.get(id)) {
        gizmo::draw(obj, state.tool, &state.camera, center);
    }
}

pub fn draw_camera_frame(scene: &Scene, state: &EditorState, center: [f32; 2]) {
    let view = camera_view(scene, state);
    let half_w = FRAME_WIDTH * 0.5 / view.zoom;
    let half_h = FRAME_HEIGHT * 0.5 / view.zoom;
    let (s, c) = view.rotation.to_radians().sin_cos();
    let local = [
        [-half_w, -half_h],
        [half_w, -half_h],
        [half_w, half_h],
        [-half_w, half_h],
    ];

    let mut points = Vec::with_capacity(4);
    for corner in local.iter() {
        let x = corner[0];
        let y = corner[1];
        let world = [view.center[0] + x * c - y * s, view.center[1] + x * s + y * c];
        points.push(state.camera.world_to_screen(world, center));
    }

    let selected = state.selected == Some(CAMERA_ID);
    let color = if selected {
        SKYBLUE
    } else {
        Color::new(0.4, 0.8, 1.0, 0.35)
    };
    let thickness = if selected { 2.0 } else { 1.0 };

    for i in 0..4 {
        let a = points[i];
        let b = points[(i + 1) % 4];
        draw_line(a[0], a[1], b[0], b[1], thickness, color);
    }
}