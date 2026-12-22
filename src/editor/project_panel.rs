use std::path::{Path, PathBuf};

use egui_macroquad::egui;
use macroquad::prelude::get_time;

use super::history::History;
use super::EditorState;
use crate::core::scene::Scene;
use crate::engine::Playback;
use crate::project::assets;
use crate::project::io::{self, Listing};
use crate::project::model::{Project, ViewState};

#[derive(Clone, Debug, PartialEq)]
pub enum Pending {
    New,
    Open(PathBuf),
    Recover(PathBuf),
    Quit,
}

pub struct ProjectState {
    pub project: Project,
    pub saved: Project,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub window_open: bool,
    pub show_open: bool,
    pub message: String,
    pub save_name: String,
    pub open_path: String,
    pub asset_path: String,
    pub autosave_enabled: bool,
    pub autosave_interval: f32,
    pub font_request: Option<Option<String>>,
    pub pending: Option<Pending>,
    pub listing: Vec<Listing>,
    pub autosaves: Vec<Listing>,
    last_autosave: f64,
    last_check: f64,
}

impl ProjectState {
    pub fn new(scene: &Scene) -> Self {
        let project = Project::new("Untitled", scene.clone());
        let now = get_time();
        Self {
            saved: project.clone(),
            project,
            path: None,
            dirty: false,
            window_open: false,
            show_open: false,
            message: String::new(),
            save_name: "Untitled".to_owned(),
            open_path: String::new(),
            asset_path: String::new(),
            autosave_enabled: true,
            autosave_interval: 60.0,
            font_request: None,
            pending: None,
            listing: Vec::new(),
            autosaves: Vec::new(),
            last_autosave: now,
            last_check: now,
        }
    }
}

fn collect(scene: &Scene, state: &EditorState) -> Project {
    let mut project = state.project.project.clone();
    project.sync_active(scene);
    project.export = state.export.settings.clone();
    project.view = ViewState {
        offset: state.camera.offset,
        zoom: state.camera.zoom,
        playhead: state.timeline_view.playhead,
    };
    project
}

fn refresh_listing(state: &mut EditorState) {
    state.project.listing = io::list(&io::projects_dir());
    state.project.autosaves = io::list(&io::autosave_dir());
}

fn load_active(scene: &mut Scene, state: &mut EditorState) {
    let last = state.project.project.scenes.len().saturating_sub(1);
    let index = state.project.project.active.min(last);
    state.project.project.active = index;
    *scene = state.project.project.scenes[index].scene.clone();
    state.selected = None;
    state.history = History::new(scene);
    state.timeline_view.playhead = 0.0;
}

fn apply(
    scene: &mut Scene,
    state: &mut EditorState,
    mut project: Project,
    path: Option<PathBuf>,
    recovered: bool,
) {
    project.repair();
    let last = project.scenes.len().saturating_sub(1);
    let index = project.active.min(last);
    project.active = index;

    *scene = project.scenes[index].scene.clone();
    state.export.settings = project.export.clone();
    state.camera.offset = project.view.offset;
    state.camera.zoom = project.view.zoom;
    state.timeline_view.playhead = project.view.playhead;
    state.selected = None;
    state.history = History::new(scene);
    state.playback = Playback::default();

    state.project.font_request = Some(project.font_path());
    state.project.save_name = project.name.clone();
    state.project.saved = if recovered {
        Project::new("", Scene::new())
    } else {
        project.clone()
    };
    state.project.project = project;
    state.project.path = path;
    state.project.dirty = recovered;
    state.project.pending = None;
}

pub fn new_project(scene: &mut Scene, state: &mut EditorState) {
    let project = Project::new("Untitled", Scene::new());
    apply(scene, state, project, None, false);
    state.project.message = "New project created.".to_owned();
}

pub fn open(scene: &mut Scene, state: &mut EditorState, path: &Path) {
    match io::load(path) {
        Ok(project) => {
            apply(scene, state, project, Some(path.to_path_buf()), false);
            state.project.message = format!("Opened {}", path.display());
        }
        Err(message) => state.project.message = format!("Open failed: {message}"),
    }
}

fn recover(scene: &mut Scene, state: &mut EditorState, path: &Path) {
    match io::load(path) {
        Ok(project) => {
            apply(scene, state, project, None, true);
            state.project.message =
                "Recovered an autosave. Save it with a name to keep it.".to_owned();
        }
        Err(message) => state.project.message = format!("Recover failed: {message}"),
    }
}

fn write_to(scene: &Scene, state: &mut EditorState, path: PathBuf) {
    let project = collect(scene, state);
    match io::save(&path, &project) {
        Ok(()) => {
            let _ = std::fs::remove_file(io::autosave_path(&project.name));
            state.project.saved = project.clone();
            state.project.project = project;
            state.project.path = Some(path.clone());
            state.project.dirty = false;
            state.project.message = format!("Saved {}", path.display());
        }
        Err(message) => state.project.message = format!("Save failed: {message}"),
    }
}

pub fn save(scene: &mut Scene, state: &mut EditorState) {
    if !state.editing() {
        state.project.message = "Stop the simulation or the export before saving.".to_owned();
        return;
    }
    match state.project.path.clone() {
        Some(path) => write_to(scene, state, path),
        None => {
            state.project.window_open = true;
            state.project.save_name = state.project.project.name.clone();
            state.project.message =
                "Choose a name for the project, then press Save As.".to_owned();
        }
    }
}

pub fn save_as(scene: &mut Scene, state: &mut EditorState) {
    if !state.editing() {
        state.project.message = "Stop the simulation or the export before saving.".to_owned();
        return;
    }
    let name = state.project.save_name.trim().to_owned();
    if name.is_empty() {
        state.project.message = "Type a name first.".to_owned();
        return;
    }
    state.project.project.name = name.clone();
    write_to(scene, state, io::path_for_name(&name));
}

fn perform(scene: &mut Scene, state: &mut EditorState, action: Pending) {
    match action {
        Pending::New => new_project(scene, state),
        Pending::Open(path) => open(scene, state, &path),
        Pending::Recover(path) => recover(scene, state, &path),
        Pending::Quit => std::process::exit(0),
    }
}

fn request(scene: &mut Scene, state: &mut EditorState, action: Pending) {
    if !state.editing() {
        state.project.message = "Stop the simulation or the export first.".to_owned();
        return;
    }
    if state.project.dirty && action != Pending::Quit {
        state.project.pending = Some(action);
    } else {
        perform(scene, state, action);
    }
}

pub fn request_quit(state: &mut EditorState) -> bool {
    if state.project.dirty {
        state.project.pending = Some(Pending::Quit);
        true
    } else {
        false
    }
}

pub fn switch_scene(scene: &mut Scene, state: &mut EditorState, index: usize) {
    if !state.editing() {
        return;
    }
    state.project.project.sync_active(scene);
    state.project.project.active = index;
    load_active(scene, state);
}

fn add_scene(scene: &mut Scene, state: &mut EditorState) {
    state.project.project.sync_active(scene);
    let number = state.project.project.scenes.len() + 1;
    let index = state.project.project.add_scene(&format!("Scene {number}"));
    switch_scene(scene, state, index);
}

fn duplicate_scene(scene: &mut Scene, state: &mut EditorState) {
    state.project.project.sync_active(scene);
    let active = state.project.project.active;
    if let Some(index) = state.project.project.duplicate_scene(active) {
        switch_scene(scene, state, index);
    }
}

fn delete_scene(scene: &mut Scene, state: &mut EditorState) {
    state.project.project.sync_active(scene);
    let active = state.project.project.active;
    if state.project.project.delete_scene(active) {
        load_active(scene, state);
    } else {
        state.project.message = "A project needs at least one scene.".to_owned();
    }
}

fn add_asset(state: &mut EditorState) {
    let source = PathBuf::from(state.project.asset_path.trim());
    match assets::import(&source, Path::new("assets")) {
        Ok(asset) => {
            let name = asset.name.clone();
            let project = &mut state.project.project;
            if let Some(existing) = project.assets.iter_mut().find(|a| a.name == asset.name) {
                *existing = asset;
            } else {
                project.assets.push(asset);
            }
            state.project.message = format!("Added asset {name}.");
            state.project.asset_path.clear();
        }
        Err(message) => state.project.message = message,
    }
}

pub fn update(scene: &Scene, state: &mut EditorState) {
    if !state.editing() {
        return;
    }
    let now = get_time();

    if now - state.project.last_check >= 0.25 {
        state.project.last_check = now;
        let current = collect(scene, state);
        state.project.dirty = !current.same_content(&state.project.saved);
    }

    let interval = state.project.autosave_interval as f64;
    if state.project.autosave_enabled
        && state.project.dirty
        && now - state.project.last_autosave >= interval
    {
        state.project.last_autosave = now;
        let project = collect(scene, state);
        let path = io::autosave_path(&project.name);
        state.project.message = match io::save(&path, &project) {
            Ok(()) => format!("Autosaved {}", path.display()),
            Err(message) => format!("Autosave failed: {message}"),
        };
    }
}

pub fn show_window(ctx: &egui::Context, scene: &mut Scene, state: &mut EditorState) {
    let mut open = state.project.window_open;
    egui::Window::new("Project")
        .open(&mut open)
        .resizable(false)
        .show(ctx, |ui| {
            body(ui, scene, state);
        });
    state.project.window_open = open;

    confirm_window(ctx, scene, state);
}

fn confirm_window(ctx: &egui::Context, scene: &mut Scene, state: &mut EditorState) {
    let Some(action) = state.project.pending.clone() else {
        return;
    };
    let (title, discard) = match &action {
        Pending::Quit => ("Quit DMC Studio?", "Quit without saving"),
        _ => ("Unsaved changes", "Discard changes"),
    };
    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.label("This project has changes that are not saved.");
            ui.horizontal(|ui| {
                if ui.button("Save").clicked() {
                    save(scene, state);
                    state.project.pending = None;
                    if !state.project.dirty {
                        perform(scene, state, action.clone());
                    }
                }
                if ui.button(discard).clicked() {
                    state.project.pending = None;
                    perform(scene, state, action.clone());
                }
                if ui.button("Cancel").clicked() {
                    state.project.pending = None;
                }
            });
        });
}

fn body(ui: &mut egui::Ui, scene: &mut Scene, state: &mut EditorState) {
    let editing = state.editing();

    ui.horizontal(|ui| {
        ui.label("Name");
        ui.text_edit_singleline(&mut state.project.project.name);
    });
    let location = match &state.project.path {
        Some(path) => path.display().to_string(),
        None => "not saved yet".to_owned(),
    };
    ui.label(format!("File: {location}"));
    ui.label(if state.project.dirty {
        "Unsaved changes"
    } else {
        "All changes saved"
    });
    if !editing {
        ui.label("Stop the simulation or the export to use these controls.");
    }

    ui.add_enabled_ui(editing, |ui| {
        ui.horizontal(|ui| {
            if ui.button("New").clicked() {
                request(scene, state, Pending::New);
            }
            if ui.button("Open...").clicked() {
                refresh_listing(state);
                state.project.show_open = !state.project.show_open;
            }
            if ui.button("Save").clicked() {
                save(scene, state);
            }
        });
        ui.horizontal(|ui| {
            ui.label("Save as");
            ui.text_edit_singleline(&mut state.project.save_name);
            if ui.button("Save As").clicked() {
                save_as(scene, state);
            }
        });
    });

    if state.project.show_open {
        open_section(ui, scene, state);
    }

    ui.separator();
    ui.horizontal(|ui| {
        ui.checkbox(&mut state.project.autosave_enabled, "Autosave every");
        ui.add(
            egui::DragValue::new(&mut state.project.autosave_interval)
                .speed(1.0)
                .suffix(" s"),
        );
    });
    state.project.autosave_interval = state.project.autosave_interval.clamp(10.0, 600.0);

    ui.separator();
    egui::CollapsingHeader::new("Scenes")
        .default_open(true)
        .show(ui, |ui| scenes_section(ui, scene, state, editing));
    egui::CollapsingHeader::new("Assets")
        .default_open(false)
        .show(ui, |ui| assets_section(ui, state));

    if !state.project.message.is_empty() {
        ui.separator();
        ui.label(&state.project.message);
    }
}

fn open_section(ui: &mut egui::Ui, scene: &mut Scene, state: &mut EditorState) {
    ui.separator();
    ui.label("Projects folder");
    let listing = state.project.listing.clone();
    if listing.is_empty() {
        ui.label("No projects yet.");
    }
    for item in &listing {
        ui.horizontal(|ui| {
            ui.label(&item.name);
            if ui.small_button("Open").clicked() {
                state.project.show_open = false;
                request(scene, state, Pending::Open(item.path.clone()));
            }
        });
    }

    let autosaves = state.project.autosaves.clone();
    if !autosaves.is_empty() {
        ui.label("Autosaves");
        for item in &autosaves {
            ui.horizontal(|ui| {
                ui.label(&item.name);
                if ui.small_button("Recover").clicked() {
                    state.project.show_open = false;
                    request(scene, state, Pending::Recover(item.path.clone()));
                }
            });
        }
    }

    ui.horizontal(|ui| {
        ui.label("Path");
        ui.text_edit_singleline(&mut state.project.open_path);
        if ui.small_button("Open").clicked() {
            let path = PathBuf::from(state.project.open_path.trim());
            state.project.show_open = false;
            request(scene, state, Pending::Open(path));
        }
    });
}

fn scenes_section(ui: &mut egui::Ui, scene: &mut Scene, state: &mut EditorState, editing: bool) {
    let names: Vec<String> = state
        .project
        .project
        .scenes
        .iter()
        .map(|s| s.name.clone())
        .collect();
    let active = state
        .project
        .project
        .active
        .min(names.len().saturating_sub(1));

    for (index, name) in names.iter().enumerate() {
        let response = ui.add_enabled(
            editing,
            egui::SelectableLabel::new(index == active, name.clone()),
        );
        if response.clicked() && index != active {
            switch_scene(scene, state, index);
        }
    }

    if let Some(entry) = state.project.project.scenes.get_mut(active) {
        ui.horizontal(|ui| {
            ui.label("Name");
            ui.text_edit_singleline(&mut entry.name);
        });
    }

    ui.add_enabled_ui(editing, |ui| {
        ui.horizontal(|ui| {
            if ui.button("Add").clicked() {
                add_scene(scene, state);
            }
            if ui.button("Duplicate").clicked() {
                duplicate_scene(scene, state);
            }
            if ui.button("Delete").clicked() {
                delete_scene(scene, state);
            }
        });
    });
}

fn assets_section(ui: &mut egui::Ui, state: &mut EditorState) {
    let assets_list = state.project.project.assets.clone();
    let font = state.project.project.font.clone();
    if assets_list.is_empty() {
        ui.label("No assets yet.");
    }
    for asset in &assets_list {
        ui.horizontal(|ui| {
            ui.label(&asset.name);
            ui.label(&asset.path);
            if !asset.exists() {
                ui.label("(missing)");
            }
            let is_font = font.as_deref() == Some(asset.name.as_str());
            let label = if is_font {
                "Stop using as font"
            } else {
                "Use as font"
            };
            if ui.small_button(label).clicked() {
                state.project.project.font = if is_font {
                    None
                } else {
                    Some(asset.name.clone())
                };
                state.project.font_request = Some(state.project.project.font_path());
            }
            if ui.small_button("Remove").clicked() {
                state.project.project.remove_asset(&asset.name);
                state.project.font_request = Some(state.project.project.font_path());
            }
        });
    }

    ui.horizontal(|ui| {
        ui.label("Add");
        ui.text_edit_singleline(&mut state.project.asset_path);
        if ui.small_button("Add asset").clicked() {
            add_asset(state);
        }
    });
    ui.label("Fonts: .ttf or .otf files. They are copied into the assets folder.");
}