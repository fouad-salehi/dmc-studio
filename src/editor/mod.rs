mod gizmo;
mod history;

use egui_macroquad::egui;
use macroquad::prelude::*;

use crate::core::object::{Object, ObjectId, Shape};
use crate::core::scene::Scene;
use crate::renderer::ViewCamera;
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
            camera: ViewCamera::default(),
            tool: Tool::Select,
            snap: false,
            snap_step: 10.0,
            history: History::new(scene),
            drag: Drag::None,
            panning: false,
            last_mouse: [0.0, 0.0],
            pointer_over_ui: false,
            keyboard_captured: false,
        }
    }

    pub fn commit(&mut self, scene: &Scene) {
        self.history.update(scene, mouse_busy());
    }

    fn undo_now(&mut self, scene: &mut Scene) {
        if self.history.undo(scene) {
            self.validate_selection(scene);
        }
    }

    fn redo_now(&mut self, scene: &mut Scene) {
        if self.history.redo(scene) {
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
    egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
        ui.horizontal(|ui| {
            for (tool, label) in TOOLS {
                ui.selectable_value(&mut state.tool, tool, label);
            }
            ui.separator();
            ui.checkbox(&mut state.snap, "Snap");
            ui.add(egui::DragValue::new(&mut state.snap_step).speed(1.0));
            ui.separator();
            if ui
                .add_enabled(state.history.can_undo(), egui::Button::new("Undo"))
                .clicked()
            {
                state.undo_now(scene);
            }
            if ui
                .add_enabled(state.history.can_redo(), egui::Button::new("Redo"))
                .clicked()
            {
                state.redo_now(scene);
            }
        });
    });

    egui::TopBottomPanel::bottom("timeline")
        .default_height(180.0)
        .show(ctx, |ui| {
            ui.heading("Timeline");
        });

    egui::SidePanel::left("hierarchy")
        .default_width(220.0)
        .show(ctx, |ui| {
            ui.heading("Hierarchy");
            ui.separator();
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
            }
        });

    egui::SidePanel::right("inspector")
        .default_width(260.0)
        .show(ctx, |ui| {
            ui.heading("Inspector");
            ui.separator();
            match state.selected.and_then(|id| scene.get_mut(id)) {
                Some(obj) => inspector_ui(ui, obj),
                None => {
                    ui.label("No selection");
                }
            }
        });

    state.pointer_over_ui = ctx.is_pointer_over_area();
    state.keyboard_captured = ctx.wants_keyboard_input();

    ctx.available_rect()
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
    ui.horizontal(|ui| {
        ui.label("Color");
        ui.color_edit_button_rgba_unmultiplied(&mut obj.color);
    });
}

pub fn handle_shortcuts(scene: &mut Scene, state: &mut EditorState) {
    if state.keyboard_captured {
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

    if inside && is_mouse_button_pressed(MouseButton::Left) {
        begin_left_press(scene, state, world);
    } else if is_mouse_button_down(MouseButton::Left) {
        update_drag(scene, state, world);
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
    if let Some(obj) = state.selected.and_then(|id| scene.get(id)) {
        gizmo::draw(obj, state.tool, &state.camera, center);
    }
}