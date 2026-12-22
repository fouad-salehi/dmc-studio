use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::assets::Asset;
use crate::core::scene::Scene;
use crate::export::settings::ExportSettings;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SceneEntry {
    pub name: String,
    pub scene: Scene,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ViewState {
    pub offset: [f32; 2],
    pub zoom: f32,
    pub playhead: f32,
}

impl Default for ViewState {
    fn default() -> Self {
        Self {
            offset: [0.0, 60.0],
            zoom: 1.0,
            playhead: 0.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub scenes: Vec<SceneEntry>,
    pub active: usize,
    #[serde(default)]
    pub assets: Vec<Asset>,
    #[serde(default)]
    pub font: Option<String>,
    #[serde(default)]
    pub export: ExportSettings,
    #[serde(default)]
    pub view: ViewState,
}

impl Project {
    pub fn new(name: &str, scene: Scene) -> Self {
        let trimmed = name.trim();
        Self {
            name: if trimmed.is_empty() {
                "Untitled".to_owned()
            } else {
                trimmed.to_owned()
            },
            scenes: vec![SceneEntry {
                name: "Scene 1".to_owned(),
                scene,
            }],
            active: 0,
            assets: Vec::new(),
            font: None,
            export: ExportSettings::default(),
            view: ViewState::default(),
        }
    }

    pub fn sync_active(&mut self, scene: &Scene) {
        if self.scenes.is_empty() {
            return;
        }
        let index = self.active.min(self.scenes.len() - 1);
        self.scenes[index].scene = scene.clone();
    }

    pub fn add_scene(&mut self, name: &str) -> usize {
        self.scenes.push(SceneEntry {
            name: name.to_owned(),
            scene: Scene::new(),
        });
        self.scenes.len() - 1
    }

    pub fn duplicate_scene(&mut self, index: usize) -> Option<usize> {
        let mut copy = self.scenes.get(index)?.clone();
        copy.name = format!("{} copy", copy.name);
        self.scenes.insert(index + 1, copy);
        if self.active > index {
            self.active += 1;
        }
        Some(index + 1)
    }

    pub fn delete_scene(&mut self, index: usize) -> bool {
        if self.scenes.len() <= 1 || index >= self.scenes.len() {
            return false;
        }
        self.scenes.remove(index);
        if self.active > index {
            self.active -= 1;
        }
        if self.active >= self.scenes.len() {
            self.active = self.scenes.len() - 1;
        }
        true
    }

    pub fn font_path(&self) -> Option<String> {
        let name = self.font.as_ref()?;
        self.assets
            .iter()
            .find(|a| &a.name == name)
            .map(|a| a.path.clone())
    }

    pub fn remove_asset(&mut self, name: &str) {
        self.assets.retain(|a| a.name != name);
        if self.font.as_deref() == Some(name) {
            self.font = None;
        }
    }

    pub fn same_content(&self, other: &Project) -> bool {
        self.name == other.name
            && self.scenes == other.scenes
            && self.active == other.active
            && self.assets == other.assets
            && self.font == other.font
            && self.export == other.export
    }

    pub fn repair(&mut self) -> usize {
        let mut fixes = 0;

        if self.scenes.is_empty() {
            self.scenes.push(SceneEntry {
                name: "Scene 1".to_owned(),
                scene: Scene::new(),
            });
            fixes += 1;
        }
        if self.active >= self.scenes.len() {
            self.active = self.scenes.len() - 1;
            fixes += 1;
        }
        for entry in self.scenes.iter_mut() {
            fixes += entry.scene.repair();
            if entry.name.trim().is_empty() {
                entry.name = "Scene".to_owned();
                fixes += 1;
            }
        }

        let mut seen: HashSet<String> = HashSet::new();
        let before = self.assets.len();
        self.assets.retain(|a| seen.insert(a.name.clone()));
        fixes += before - self.assets.len();

        let missing = match &self.font {
            Some(font) => !self.assets.iter().any(|a| &a.name == font),
            None => false,
        };
        if missing {
            self.font = None;
            fixes += 1;
        }

        self.export.sanitize();

        if !self.view.zoom.is_finite() {
            self.view.zoom = 1.0;
        }
        self.view.zoom = self.view.zoom.clamp(0.05, 20.0);
        if !self.view.playhead.is_finite() {
            self.view.playhead = 0.0;
        }
        self.view.playhead = self.view.playhead.max(0.0);
        if !self.view.offset[0].is_finite() || !self.view.offset[1].is_finite() {
            self.view.offset = ViewState::default().offset;
        }

        if self.name.trim().is_empty() {
            self.name = "Untitled".to_owned();
        }

        fixes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::object::Shape;
    use crate::project::assets::AssetKind;

    fn font_asset(name: &str) -> Asset {
        Asset {
            name: name.to_owned(),
            path: format!("assets/{name}.ttf"),
            kind: AssetKind::Font,
        }
    }

    fn project_with_scenes(count: usize) -> Project {
        let mut project = Project::new("Test", Scene::new());
        for i in 1..count {
            project.add_scene(&format!("Scene {}", i + 1));
        }
        project
    }

    #[test]
    fn a_new_project_has_one_active_scene() {
        let project = Project::new("Demo", Scene::new());
        assert_eq!(project.scenes.len(), 1);
        assert_eq!(project.active, 0);
        assert_eq!(project.name, "Demo");
    }

    #[test]
    fn blank_names_become_untitled() {
        assert_eq!(Project::new("   ", Scene::new()).name, "Untitled");
    }

    #[test]
    fn adding_a_scene_appends_an_empty_scene() {
        let mut project = Project::new("P", Scene::new());
        let index = project.add_scene("Second");
        assert_eq!(index, 1);
        assert_eq!(project.scenes[1].name, "Second");
        assert_eq!(project.scenes[1].scene, Scene::new());
    }

    #[test]
    fn duplicating_a_scene_copies_its_content() {
        let mut project = Project::new("P", Scene::new());
        project.scenes[0]
            .scene
            .add("Cube", Shape::Rectangle { width: 10.0, height: 10.0 }, [0.0, 0.0]);
        let index = project.duplicate_scene(0).unwrap();
        assert_eq!(index, 1);
        assert_eq!(project.scenes[1].name, "Scene 1 copy");
        assert_eq!(project.scenes[1].scene.objects.len(), 1);
        assert!(project.duplicate_scene(9).is_none());
    }

    #[test]
    fn duplicating_before_the_active_scene_keeps_it_active() {
        let mut project = project_with_scenes(3);
        project.active = 2;
        project.duplicate_scene(0);
        assert_eq!(project.active, 3);
    }

    #[test]
    fn deleting_scenes_keeps_one_and_fixes_the_active_index() {
        let mut project = project_with_scenes(3);
        project.active = 2;
        assert!(project.delete_scene(0));
        assert_eq!(project.active, 1);
        assert!(project.delete_scene(1));
        assert_eq!(project.active, 0);
        assert!(!project.delete_scene(0));
        assert_eq!(project.scenes.len(), 1);
    }

    #[test]
    fn deleting_the_last_active_scene_moves_the_index_back() {
        let mut project = project_with_scenes(3);
        project.active = 2;
        assert!(project.delete_scene(2));
        assert_eq!(project.active, 1);
    }

    #[test]
    fn syncing_stores_the_live_scene() {
        let mut project = Project::new("P", Scene::new());
        let mut live = Scene::new();
        live.add("Ball", Shape::Circle { radius: 5.0 }, [1.0, 2.0]);
        project.sync_active(&live);
        assert_eq!(project.scenes[0].scene, live);
    }

    #[test]
    fn same_content_ignores_the_view_only() {
        let project = Project::new("P", Scene::new());
        let mut other = project.clone();
        other.view.zoom = 4.0;
        other.view.playhead = 3.0;
        assert!(project.same_content(&other));
        other.name = "Other".to_owned();
        assert!(!project.same_content(&other));
    }

    #[test]
    fn the_font_path_follows_the_font_asset() {
        let mut project = Project::new("P", Scene::new());
        project.assets.push(font_asset("Title"));
        assert_eq!(project.font_path(), None);
        project.font = Some("Title".to_owned());
        assert_eq!(project.font_path().as_deref(), Some("assets/Title.ttf"));
        project.remove_asset("Title");
        assert_eq!(project.font, None);
        assert!(project.assets.is_empty());
    }

    #[test]
    fn repair_restores_a_usable_project() {
        let mut project = Project::new("P", Scene::new());
        project.scenes.clear();
        project.active = 5;
        project.font = Some("ghost".to_owned());
        project.view.zoom = f32::NAN;
        assert!(project.repair() >= 3);
        assert_eq!(project.scenes.len(), 1);
        assert_eq!(project.active, 0);
        assert_eq!(project.font, None);
        assert_eq!(project.view.zoom, 1.0);
    }

    #[test]
    fn repair_removes_duplicate_assets() {
        let mut project = Project::new("P", Scene::new());
        project.assets.push(font_asset("A"));
        project.assets.push(font_asset("A"));
        assert_eq!(project.repair(), 1);
        assert_eq!(project.assets.len(), 1);
    }

    #[test]
    fn a_healthy_project_needs_no_repair() {
        let mut project = Project::new("P", Scene::new());
        project.assets.push(font_asset("A"));
        project.font = Some("A".to_owned());
        assert_eq!(project.repair(), 0);
    }
}