mod gizmo;
mod history;

use egui_macroquad::egui;
use macroquad::prelude::*;

use crate::core::body::BodyType;
use crate::core::object::{Object, ObjectId, Shape};
use crate::core::scene::Scene;
use crate::engine::{PlayMode, Playback};
use crate::renderer::{DebugView, ViewCamera};
use history::History;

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
    history: History,
    drag: Drag,
    panning: bool,
    last_mouse: [f32; 2],
    pointer_over_ui: bool,
    keyboard_captured: bool,
}

impl EditorState {
    pub fn new(scene: &Scene) -> Self {
        Self {
            selected: None,
            camera: ViewCamera {
                offset: [0.0, 60.0],
                zoom: 1.0,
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
            history: History::new(scene),
            drag: Drag::None,
            panning: false,
            last_mouse: [0.0, 0.0],
            pointer_over_ui: false,
            keyboard_captured: false,
        }
    }

    fn editing(&self) -> bool {
        self.playback.mode() == PlayMode::Stopped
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
            if scene.get(id).is_none() {
                self.selected = None;
            }
        }
    }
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
        .default_height(110.0)
        .show(ctx, |ui| {
            ui.heading("Timeline");
            ui.horizontal(|ui| {
                let mode = state.playback.mode();
                let play_label = if mode == PlayMode::Playing { "Pause" } else { "Play" };
                if ui.button(play_label).clicked() {
                    if mode == PlayMode::Playing {
                        state.playback.pause();
                    } else {
                        state.playback.play(scene);
                    }
                }
                if ui.button("Stop").clicked() {
                    state.playback.stop(scene);
                    state.validate_selection(scene);
                }
                if ui.button("Step").clicked() {
                    state.playback.step_once(scene);
                }
                ui.label(format!("Time: {:.2}s", state.playback.time()));
            });
            ui.horizontal(|ui| {
                let running = state.playback.mode() != PlayMode::Stopped;
                ui.label("Impulse");
                ui.add(egui::DragValue::new(&mut state.impulse[0]).speed(10.0));
                ui.add(egui::DragValue::new(&mut state.impulse[1]).speed(10.0));
                let impulse = state.impulse;
                if ui
                    .add_enabled(running, egui::Button::new("Apply to selected"))
                    .clicked()
                {
                    if let Some(id) = state.selected {
                        state.playback.apply_impulse(id, impulse);
                    }
                }
                if ui
                    .add_enabled(running, egui::Button::new("Apply to all"))
                    .clicked()
                {
                    state.playback.apply_impulse_all(impulse);
                }
            });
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
                            Shape::Rectangle { width: 1600.0, height: 40.0 },
                            [state.camera.offset[0], state.camera.offset[1] + 240.0],
                        );
                        if let Some(obj) = scene.get_mut(id) {
                            obj.physics.body_type = BodyType::Static;
                            obj.color = [0.35, 0.35, 0.35, 1.0];
                        }
                        state.selected = Some(id);
                    }
                });
            });
            ui.separator();
            for obj in &scene.objects {
                let is_selected = state.selected == Some(obj.id);
                if ui.selectable_label(is_selected, &obj.name).clicked() {
                    state.selected = Some(obj.id);
                }
            }
            if let Some(id) = state.selected {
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
        .default_width(280.0)
        .show(ctx, |ui| {
            ui.heading("Inspector");
            ui.separator();
            match state.selected {
                Some(id) if scene.get(id).is_some() => {
                    if let Some(obj) = scene.get_mut(id) {
                        ui.add_enabled_ui(editing, |ui| inspector_ui(ui, obj));
                    }
                }
                _ => {
                    ui.label("No selection");
                    ui.separator();
                    ui.add_enabled_ui(editing, |ui| scene_ui(ui, scene));
                }
            }
        });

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

fn inspector_ui(ui: &mut egui::Ui, obj: &mut Object) {
    ui.text_edit_singleline(&mut obj.name);
    ui.checkbox(&mut obj.visible, "Visible");

    ui.separator();
    ui.label("Transform");
    ui.horizontal(|ui| {
        ui.label("Position");
        ui.add(egui::DragValue::new(&mut obj.transform.position[0]).speed(1.0));
        ui.add(egui::DragValue::new(&mut obj.transform.position[1]).speed(1.0));
    });
    ui.horizontal(|ui| {
        ui.label("Rotation");
        ui.add(egui::DragValue::new(&mut obj.transform.rotation).speed(0.5).suffix("°"));
    });
    ui.horizontal(|ui| {
        ui.label("Scale");
        ui.add(egui::DragValue::new(&mut obj.transform.scale[0]).speed(0.01));
        ui.add(egui::DragValue::new(&mut obj.transform.scale[1]).speed(0.01));
    });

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
        ui.label("Color");
        ui.color_edit_button_rgba_unmultiplied(&mut obj.color);
    });
}

pub fn handle_shortcuts(scene: &mut Scene, state: &mut EditorState) {
    if state.keyboard_captured {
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
        if is_key_pressed(KeyCode::Z) && !mouse_busy() {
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
    if is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::Backspace) {
        if let Some(id) = state.selected.take() {
            scene.remove(id);
        }
    }
    if is_key_pressed(KeyCode::F) {
        if let Some(obj) = state.selected.and_then(|id| scene.get(id)) {
            state.camera.offset = obj.transform.position;
        }
    }
}

pub fn handle_viewport_input(viewport: &egui::Rect, scene: &mut Scene, state: &mut EditorState) {
    let (mx, my) = mouse_position();
    let mouse = [mx, my];
    let last = state.last_mouse;
    state.last_mouse = mouse;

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