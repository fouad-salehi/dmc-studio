use egui_macroquad::egui;

use super::EditorState;
use crate::animation::{Easing, Keyframe};
use crate::core::camera::CAMERA_ID;
use crate::core::effects::EFFECTS_ID;
use crate::core::lighting::LIGHTING_ID;
use crate::core::object::ObjectId;
use crate::core::scene::Scene;
use crate::core::timeline::{ControlSource, Property};
use crate::engine::PlayMode;

const LABEL_WIDTH: f32 = 400.0;
const ROW_HEIGHT: f32 = 24.0;
const RULER_HEIGHT: f32 = 24.0;
const KEY_RADIUS: f32 = 5.0;
const HIT_RADIUS: f32 = 8.0;

type KeyRef = (ObjectId, Property, usize);

pub struct TimelineView {
    pub playhead: f32,
    pub zoom: f32,
    selected_key: Option<KeyRef>,
    dragging_key: Option<KeyRef>,
    menu_key: Option<KeyRef>,
    menu_impulse: Option<usize>,
}

impl Default for TimelineView {
    fn default() -> Self {
        Self {
            playhead: 0.0,
            zoom: 120.0,
            selected_key: None,
            dragging_key: None,
            menu_key: None,
            menu_impulse: None,
        }
    }
}

enum Action {
    Scrub(f32),
    SetVisible(usize, bool),
    SetLocked(usize, bool),
    SetSource(usize, ControlSource),
    DeleteTrack(usize),
    AddKey(ObjectId, Property, f32),
    MoveKey(KeyRef, f32),
    RemoveKey(KeyRef),
    SetEasing(KeyRef, Easing),
    RemoveImpulse(usize),
}

struct RowData {
    object: ObjectId,
    property: Property,
    visible: bool,
    locked: bool,
    source: ControlSource,
    keys: Vec<Keyframe>,
    name: String,
}

struct ImpulseRowData {
    time: f32,
    label: String,
}

fn short(name: &str) -> String {
    name.chars().take(10).collect()
}

fn playhead_color() -> egui::Color32 {
    egui::Color32::from_rgb(255, 120, 40)
}

fn is_special(id: ObjectId) -> bool {
    id == CAMERA_ID || id == EFFECTS_ID || id == LIGHTING_ID
}

impl EditorState {
    fn add_key_at(&mut self, scene: &mut Scene, object: ObjectId, property: Property, time: f32) {
        let duration = scene.timeline.duration;
        let snapped = scene.timeline.snap(time.clamp(0.0, duration));
        let current = scene
            .timeline
            .track(object, property)
            .and_then(|track| track.curve.evaluate(snapped));
        let value = current.or_else(|| scene.read_property(object, property));
        if let Some(value) = value {
            if let Some(index) = scene
                .timeline
                .set_key(object, property, snapped, value, Easing::Linear)
            {
                self.timeline_view.selected_key = Some((object, property, index));
            }
        }
    }
}

pub fn show(ui: &mut egui::Ui, scene: &mut Scene, state: &mut EditorState) {
    let editing = state.editing();
    transport_row(ui, scene, state, editing);
    impulse_row(ui, scene, state, editing);
    ui.separator();
    let mut actions = Vec::new();
    tracks_area(ui, scene, state, editing, &mut actions);
    apply_actions(scene, state, actions);
}

fn transport_row(ui: &mut egui::Ui, scene: &mut Scene, state: &mut EditorState, editing: bool) {
    ui.horizontal(|ui| {
        let mode = state.playback.mode();
        let play_label = if mode == PlayMode::Playing {
            "Pause"
        } else {
            "Play"
        };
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

        ui.separator();

        ui.add_enabled_ui(editing, |ui| {
            if ui.button("|<").clicked() {
                state.scrub_to(scene, 0.0);
            }
            if ui.button("<").clicked() {
                state.step_frames(scene, -1);
            }
            if ui.button(">").clicked() {
                state.step_frames(scene, 1);
            }
            if ui.button(">|").clicked() {
                let end = scene.timeline.duration;
                state.scrub_to(scene, end);
            }
        });

        ui.separator();

        let playing = state.playback.mode() != PlayMode::Stopped;
        let time = if playing {
            state.playback.time()
        } else {
            state.timeline_view.playhead
        };
        let frame = scene.timeline.time_to_frame(time);
        ui.label(format!(
            "Frame {} / {}   {:.2}s",
            frame,
            scene.timeline.total_frames(),
            time
        ));

        ui.separator();

        ui.add_enabled_ui(editing, |ui| {
            ui.label("FPS");
            let mut fps = scene.timeline.fps;
            if ui.add(egui::DragValue::new(&mut fps).speed(0.2)).changed() {
                scene.timeline.set_fps(fps);
            }
            ui.label("Duration");
            let mut duration = scene.timeline.duration;
            if ui
                .add(egui::DragValue::new(&mut duration).speed(0.05).suffix("s"))
                .changed()
            {
                scene.timeline.set_duration(duration);
            }
        });

        ui.label("Zoom");
        ui.add(egui::Slider::new(&mut state.timeline_view.zoom, 20.0..=400.0));

        ui.separator();

        let selected = state.selected;
        ui.add_enabled_ui(editing && selected.is_some(), |ui| {
            ui.menu_button("+ Track", |ui| {
                let properties: &[Property] = match selected {
                    Some(CAMERA_ID) => &Property::CAMERA,
                    Some(EFFECTS_ID) => &Property::EFFECTS,
                    Some(LIGHTING_ID) => &Property::LIGHTING,
                    _ => &Property::ALL,
                };
                for property in properties.iter().copied() {
                    if ui.button(property.label()).clicked() {
                        if let Some(id) = selected {
                            let playhead = state.timeline_view.playhead;
                            state.add_key_at(scene, id, property, playhead);
                        }
                        ui.close_menu();
                    }
                }
            });
        });
    });
}

fn impulse_row(ui: &mut egui::Ui, scene: &mut Scene, state: &mut EditorState, editing: bool) {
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

        ui.separator();

        let playhead = state.timeline_view.playhead;
        let selected = state.selected.filter(|id| !is_special(*id));
        ui.add_enabled_ui(editing, |ui| {
            if ui
                .add_enabled(selected.is_some(), egui::Button::new("Add at playhead (selected)"))
                .clicked()
            {
                scene.timeline.add_impulse(playhead, selected, impulse);
            }
            if ui.button("Add at playhead (all)").clicked() {
                scene.timeline.add_impulse(playhead, None, impulse);
            }
        });
    });
}

fn tracks_area(
    ui: &mut egui::Ui,
    scene: &Scene,
    state: &mut EditorState,
    editing: bool,
    actions: &mut Vec<Action>,
) {
    let rows: Vec<RowData> = scene
        .timeline
        .tracks
        .iter()
        .map(|track| {
            let object_name = if track.object == CAMERA_ID {
                "Camera"
            } else if track.object == EFFECTS_ID {
                "Effects"
            } else if track.object == LIGHTING_ID {
                "Lighting"
            } else {
                scene
                    .get(track.object)
                    .map(|o| o.name.as_str())
                    .unwrap_or("?")
            };
            RowData {
                object: track.object,
                property: track.property,
                visible: track.visible,
                locked: track.locked,
                source: track.source,
                keys: track.curve.keys().to_vec(),
                name: format!("{} / {}", short(object_name), track.property.label()),
            }
        })
        .collect();

    let impulses: Vec<ImpulseRowData> = scene
        .timeline
        .impulses
        .iter()
        .map(|event| {
            let target = match event.target {
                Some(id) => scene
                    .get(id)
                    .map(|o| short(&o.name))
                    .unwrap_or_else(|| "?".to_string()),
                None => "all".to_string(),
            };
            ImpulseRowData {
                time: event.time,
                label: format!(
                    "Impulse ({:.0}, {:.0}) to {}",
                    event.impulse[0], event.impulse[1], target
                ),
            }
        })
        .collect();

    let fps = scene.timeline.fps;
    let zoom = state.timeline_view.zoom;
    let lane_width = scene.timeline.duration * zoom + 40.0;
    let playing = state.playback.mode() != PlayMode::Stopped;
    let head_time = if playing {
        state.playback.time()
    } else {
        state.timeline_view.playhead
    };

    egui::ScrollArea::both()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ruler_row(ui, fps, zoom, lane_width, head_time, editing, actions);
            if rows.is_empty() {
                ui.label("No tracks yet. Select an object and use + Track, or press Key in the Inspector.");
            }
            for (index, row) in rows.iter().enumerate() {
                track_row(
                    ui, state, index, row, lane_width, zoom, head_time, editing, actions,
                );
            }
            impulse_lane(
                ui, state, &impulses, lane_width, zoom, head_time, editing, actions,
            );
        });
}

fn ruler_row(
    ui: &mut egui::Ui,
    fps: u32,
    zoom: f32,
    lane_width: f32,
    head_time: f32,
    editing: bool,
    actions: &mut Vec<Action>,
) {
    ui.horizontal(|ui| {
        ui.allocate_space(egui::vec2(LABEL_WIDTH, RULER_HEIGHT));
        let (response, painter) = ui.allocate_painter(
            egui::vec2(lane_width, RULER_HEIGHT),
            egui::Sense::click_and_drag(),
        );
        let rect = response.rect;
        let clip = painter.clip_rect();
        painter.rect_filled(rect, 0.0, egui::Color32::from_gray(34));

        let major = egui::Stroke::new(1.0_f32, egui::Color32::from_gray(150));
        let minor = egui::Stroke::new(1.0_f32, egui::Color32::from_gray(80));
        let text_color = egui::Color32::from_gray(180);

        let first_second = ((clip.left() - rect.left()) / zoom).floor().max(0.0) as i32;
        let last_second = ((clip.right() - rect.left()) / zoom).ceil().max(0.0) as i32;
        for second in first_second..=last_second {
            let x = rect.left() + second as f32 * zoom;
            painter.line_segment(
                [egui::pos2(x, rect.top() + 6.0), egui::pos2(x, rect.bottom())],
                major,
            );
            painter.text(
                egui::pos2(x + 3.0, rect.top() + 1.0),
                egui::Align2::LEFT_TOP,
                format!("{second}s"),
                egui::FontId::proportional(10.0),
                text_color,
            );
        }

        let frames_per_second = fps.max(1) as i64;
        let px_per_frame = zoom / fps.max(1) as f32;
        if px_per_frame >= 6.0 {
            let first_frame = ((clip.left() - rect.left()) / px_per_frame).floor().max(0.0) as i64;
            let last_frame = ((clip.right() - rect.left()) / px_per_frame).ceil().max(0.0) as i64;
            for frame in first_frame..=last_frame {
                if frame % frames_per_second == 0 {
                    continue;
                }
                let x = rect.left() + frame as f32 * px_per_frame;
                painter.line_segment(
                    [egui::pos2(x, rect.bottom() - 5.0), egui::pos2(x, rect.bottom())],
                    minor,
                );
            }
        }

        let head_x = rect.left() + head_time * zoom;
        painter.line_segment(
            [egui::pos2(head_x, rect.top()), egui::pos2(head_x, rect.bottom())],
            egui::Stroke::new(2.0_f32, playhead_color()),
        );

        if editing && (response.clicked() || response.dragged()) {
            if let Some(pos) = response.interact_pointer_pos() {
                actions.push(Action::Scrub((pos.x - rect.left()) / zoom));
            }
        }
    });
}

fn diamond(painter: &egui::Painter, x: f32, y: f32, color: egui::Color32) {
    let r = KEY_RADIUS;
    let points = vec![
        egui::pos2(x, y - r),
        egui::pos2(x + r, y),
        egui::pos2(x, y + r),
        egui::pos2(x - r, y),
    ];
    painter.add(egui::Shape::convex_polygon(
        points,
        color,
        egui::Stroke::new(1.0_f32, egui::Color32::BLACK),
    ));
}

#[allow(clippy::too_many_arguments)]
fn track_row(
    ui: &mut egui::Ui,
    state: &mut EditorState,
    index: usize,
    row: &RowData,
    lane_width: f32,
    zoom: f32,
    head_time: f32,
    editing: bool,
    actions: &mut Vec<Action>,
) {
    ui.horizontal(|ui| {
        ui.allocate_ui(egui::vec2(LABEL_WIDTH, ROW_HEIGHT), |ui| {
            ui.set_min_width(LABEL_WIDTH);
            ui.set_min_height(ROW_HEIGHT);
            ui.horizontal(|ui| {
                let mut visible = row.visible;
                if ui.checkbox(&mut visible, "Show").changed() {
                    actions.push(Action::SetVisible(index, visible));
                }
                let mut locked = row.locked;
                if ui.checkbox(&mut locked, "Lock").changed() {
                    actions.push(Action::SetLocked(index, locked));
                }
                ui.label(&row.name);
                if row.property.drives_body() {
                    let label = match row.source {
                        ControlSource::Keyframes => "Anim",
                        ControlSource::Physics => "Phys",
                    };
                    let response = ui
                        .small_button(label)
                        .on_hover_text("Who controls this property while playing");
                    if response.clicked() {
                        let next = match row.source {
                            ControlSource::Keyframes => ControlSource::Physics,
                            ControlSource::Physics => ControlSource::Keyframes,
                        };
                        actions.push(Action::SetSource(index, next));
                    }
                }
                if ui.small_button("x").clicked() {
                    actions.push(Action::DeleteTrack(index));
                }
            });
        });

        let (response, painter) = ui.allocate_painter(
            egui::vec2(lane_width, ROW_HEIGHT),
            egui::Sense::click_and_drag(),
        );
        let rect = response.rect;
        let background = if index % 2 == 0 { 26 } else { 30 };
        painter.rect_filled(rect, 0.0, egui::Color32::from_gray(background));

        let y = rect.center().y;
        let key_x = |time: f32| rect.left() + time * zoom;

        for pair in row.keys.windows(2) {
            painter.line_segment(
                [
                    egui::pos2(key_x(pair[0].time), y),
                    egui::pos2(key_x(pair[1].time), y),
                ],
                egui::Stroke::new(1.0_f32, egui::Color32::from_gray(70)),
            );
        }

        for (i, key) in row.keys.iter().enumerate() {
            let selected = state.timeline_view.selected_key == Some((row.object, row.property, i));
            let color = if row.locked || !row.visible {
                egui::Color32::from_gray(110)
            } else if selected {
                egui::Color32::from_rgb(255, 210, 60)
            } else {
                egui::Color32::from_rgb(200, 220, 255)
            };
            diamond(&painter, key_x(key.time), y, color);
        }

        let head_x = key_x(head_time);
        painter.line_segment(
            [egui::pos2(head_x, rect.top()), egui::pos2(head_x, rect.bottom())],
            egui::Stroke::new(2.0_f32, playhead_color()),
        );

        if !editing {
            return;
        }

        let hit = |pos: egui::Pos2| -> Option<usize> {
            row.keys
                .iter()
                .enumerate()
                .find(|(_, k)| (key_x(k.time) - pos.x).abs() <= HIT_RADIUS)
                .map(|(i, _)| i)
        };

        let this_row = |key_ref: &KeyRef| key_ref.0 == row.object && key_ref.1 == row.property;

        if response.drag_started() {
            if let Some(pos) = response.interact_pointer_pos() {
                if let Some(i) = hit(pos) {
                    let key_ref = (row.object, row.property, i);
                    state.timeline_view.dragging_key = Some(key_ref);
                    state.timeline_view.selected_key = Some(key_ref);
                }
            }
        }

        if response.dragged() {
            if let Some(key_ref) = state.timeline_view.dragging_key {
                if this_row(&key_ref) {
                    if let Some(pos) = response.interact_pointer_pos() {
                        actions.push(Action::MoveKey(key_ref, (pos.x - rect.left()) / zoom));
                    }
                }
            }
        } else if let Some(key_ref) = state.timeline_view.dragging_key {
            if this_row(&key_ref) {
                state.timeline_view.dragging_key = None;
            }
        }

        if response.clicked() {
            if let Some(pos) = response.interact_pointer_pos() {
                state.timeline_view.selected_key =
                    hit(pos).map(|i| (row.object, row.property, i));
            }
        }

        if response.double_clicked() {
            if let Some(pos) = response.interact_pointer_pos() {
                if hit(pos).is_none() {
                    actions.push(Action::AddKey(
                        row.object,
                        row.property,
                        (pos.x - rect.left()) / zoom,
                    ));
                }
            }
        }

        if response.secondary_clicked() {
            if let Some(pos) = response.interact_pointer_pos() {
                state.timeline_view.menu_key = hit(pos).map(|i| (row.object, row.property, i));
            }
        }

        let menu_key = state.timeline_view.menu_key;
        response.context_menu(|ui| match menu_key {
            Some(key_ref) if this_row(&key_ref) => {
                if let Some(key) = row.keys.get(key_ref.2) {
                    ui.label("Easing");
                    for easing in Easing::ALL {
                        if ui
                            .selectable_label(key.easing == easing, easing.label())
                            .clicked()
                        {
                            actions.push(Action::SetEasing(key_ref, easing));
                            ui.close_menu();
                        }
                    }
                    ui.separator();
                    if ui.button("Delete key").clicked() {
                        actions.push(Action::RemoveKey(key_ref));
                        ui.close_menu();
                    }
                }
            }
            _ => {
                ui.label("Right-click a keyframe");
            }
        });
    });
}

#[allow(clippy::too_many_arguments)]
fn impulse_lane(
    ui: &mut egui::Ui,
    state: &mut EditorState,
    rows: &[ImpulseRowData],
    lane_width: f32,
    zoom: f32,
    head_time: f32,
    editing: bool,
    actions: &mut Vec<Action>,
) {
    ui.horizontal(|ui| {
        ui.allocate_ui(egui::vec2(LABEL_WIDTH, ROW_HEIGHT), |ui| {
            ui.set_min_width(LABEL_WIDTH);
            ui.set_min_height(ROW_HEIGHT);
            ui.label("Impulses");
        });

        let (response, painter) =
            ui.allocate_painter(egui::vec2(lane_width, ROW_HEIGHT), egui::Sense::click());
        let rect = response.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_gray(22));

        let marker_color = egui::Color32::from_rgb(255, 140, 60);
        let x_of = |time: f32| rect.left() + time * zoom;

        for row in rows {
            let x = x_of(row.time);
            painter.line_segment(
                [egui::pos2(x, rect.top() + 4.0), egui::pos2(x, rect.bottom())],
                egui::Stroke::new(2.0_f32, marker_color),
            );
            painter.add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(x - 5.0, rect.top() + 2.0),
                    egui::pos2(x + 5.0, rect.top() + 2.0),
                    egui::pos2(x, rect.top() + 10.0),
                ],
                marker_color,
                egui::Stroke::new(0.0_f32, egui::Color32::TRANSPARENT),
            ));
        }

        let head_x = x_of(head_time);
        painter.line_segment(
            [egui::pos2(head_x, rect.top()), egui::pos2(head_x, rect.bottom())],
            egui::Stroke::new(2.0_f32, playhead_color()),
        );

        let hit = |pos: egui::Pos2| -> Option<usize> {
            rows.iter()
                .position(|r| (x_of(r.time) - pos.x).abs() <= HIT_RADIUS)
        };

        if let Some(pos) = response.hover_pos() {
            if let Some(i) = hit(pos) {
                response.clone().on_hover_text(rows[i].label.clone());
            }
        }

        if !editing {
            return;
        }

        if response.secondary_clicked() {
            if let Some(pos) = response.interact_pointer_pos() {
                state.timeline_view.menu_impulse = hit(pos);
            }
        }

        let menu_impulse = state.timeline_view.menu_impulse;
        response.context_menu(|ui| match menu_impulse {
            Some(i) => {
                if ui.button("Delete impulse").clicked() {
                    actions.push(Action::RemoveImpulse(i));
                    ui.close_menu();
                }
            }
            None => {
                ui.label("Right-click an impulse marker");
            }
        });
    });
}

fn apply_actions(scene: &mut Scene, state: &mut EditorState, actions: Vec<Action>) {
    let mut changed = false;

    for action in actions {
        match action {
            Action::Scrub(time) => state.scrub_to(scene, time),
            Action::SetVisible(index, value) => {
                if let Some(track) = scene.timeline.tracks.get_mut(index) {
                    track.visible = value;
                    changed = true;
                }
            }
            Action::SetLocked(index, value) => {
                if let Some(track) = scene.timeline.tracks.get_mut(index) {
                    track.locked = value;
                    changed = true;
                }
            }
            Action::SetSource(index, value) => {
                if let Some(track) = scene.timeline.tracks.get_mut(index) {
                    track.source = value;
                    changed = true;
                }
            }
            Action::DeleteTrack(index) => {
                let deletable = scene
                    .timeline
                    .tracks
                    .get(index)
                    .map(|t| !t.locked)
                    .unwrap_or(false);
                if deletable {
                    scene.timeline.tracks.remove(index);
                    state.timeline_view.selected_key = None;
                    state.timeline_view.dragging_key = None;
                    changed = true;
                }
            }
            Action::AddKey(object, property, time) => {
                state.add_key_at(scene, object, property, time);
                changed = true;
            }
            Action::MoveKey((object, property, index), time) => {
                let duration = scene.timeline.duration;
                let time = time.clamp(0.0, duration);
                if let Some(new_index) = scene.timeline.move_key(object, property, index, time) {
                    let key_ref = (object, property, new_index);
                    state.timeline_view.selected_key = Some(key_ref);
                    state.timeline_view.dragging_key = Some(key_ref);
                    changed = true;
                }
            }
            Action::RemoveKey((object, property, index)) => {
                if scene.timeline.remove_key(object, property, index) {
                    state.timeline_view.selected_key = None;
                    changed = true;
                }
            }
            Action::SetEasing((object, property, index), easing) => {
                if scene.timeline.set_easing(object, property, index, easing) {
                    changed = true;
                }
            }
            Action::RemoveImpulse(index) => {
                if scene.timeline.remove_impulse(index) {
                    state.timeline_view.menu_impulse = None;
                    changed = true;
                }
            }
        }
    }

    if changed && state.editing() {
        state.reapply_timeline(scene);
    }
}