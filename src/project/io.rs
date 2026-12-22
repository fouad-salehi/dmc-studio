use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::Serialize;
use serde_json::Value;

use super::migrate::{apply_migrations, current_version, MIGRATIONS};
use super::model::Project;

pub const FORMAT: &str = "dmc-project";
pub const EXTENSION: &str = "dmc";

#[derive(Serialize)]
struct Envelope<'a> {
    format: &'a str,
    version: u32,
    saved_with: &'a str,
    #[serde(flatten)]
    project: &'a Project,
}

#[derive(Clone, Debug)]
pub struct Listing {
    pub name: String,
    pub path: PathBuf,
    pub modified: Option<SystemTime>,
}

pub fn projects_dir() -> PathBuf {
    PathBuf::from("projects")
}

pub fn autosave_dir() -> PathBuf {
    projects_dir().join("autosave")
}

pub fn sanitize_name(name: &str) -> String {
    let cleaned: String = name
        .trim()
        .chars()
        .filter_map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                Some(c)
            } else if c == ' ' {
                Some('_')
            } else {
                None
            }
        })
        .take(60)
        .collect();
    if cleaned.is_empty() {
        "project".to_owned()
    } else {
        cleaned
    }
}

pub fn path_for_name(name: &str) -> PathBuf {
    projects_dir().join(format!("{}.{}", sanitize_name(name), EXTENSION))
}

pub fn autosave_path(name: &str) -> PathBuf {
    autosave_dir().join(format!("{}.{}", sanitize_name(name), EXTENSION))
}

pub fn to_json(project: &Project) -> Result<String, String> {
    let envelope = Envelope {
        format: FORMAT,
        version: current_version(),
        saved_with: env!("CARGO_PKG_VERSION"),
        project,
    };
    serde_json::to_string_pretty(&envelope).map_err(|e| format!("The project could not be written: {e}"))
}

pub fn from_json(text: &str) -> Result<Project, String> {
    let mut value: Value = serde_json::from_str(text)
        .map_err(|e| format!("The file is not valid JSON: {e}"))?;

    let version = {
        let Some(object) = value.as_object() else {
            return Err("The file is not a DMC Studio project.".to_owned());
        };
        match object.get("format").and_then(Value::as_str) {
            Some(FORMAT) => {}
            _ => return Err("The file is not a DMC Studio project.".to_owned()),
        }
        object
            .get("version")
            .and_then(Value::as_u64)
            .ok_or_else(|| "The project has no version number.".to_owned())?
    };

    if version > u32::MAX as u64 {
        return Err("The project has an invalid version number.".to_owned());
    }
    apply_migrations(&mut value, version as u32, MIGRATIONS)?;

    let mut project: Project = serde_json::from_value(value)
        .map_err(|e| format!("The project could not be read: {e}"))?;
    project.repair();
    Ok(project)
}

pub fn save(path: &Path, project: &Project) -> Result<(), String> {
    let text = to_json(project)?;

    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Cannot create folder {}: {e}", parent.display()))?;
        }
    }

    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    let temporary = PathBuf::from(temporary);

    fs::write(&temporary, text)
        .map_err(|e| format!("Cannot write {}: {e}", temporary.display()))?;
    fs::rename(&temporary, path).map_err(|e| {
        let _ = fs::remove_file(&temporary);
        format!("Cannot save {}: {e}", path.display())
    })
}

pub fn load(path: &Path) -> Result<Project, String> {
    let text = fs::read_to_string(path)
        .map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
    from_json(&text)
}

pub fn list(dir: &Path) -> Vec<Listing> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<Listing> = entries
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let path = entry.path();
            let is_project = path.is_file()
                && path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case(EXTENSION))
                    .unwrap_or(false);
            if !is_project {
                return None;
            }
            let name = path.file_stem()?.to_string_lossy().into_owned();
            let modified = entry.metadata().ok().and_then(|m| m.modified().ok());
            Some(Listing {
                name,
                path,
                modified,
            })
        })
        .collect();
    found.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation::Easing;
    use crate::core::camera::CAMERA_ID;
    use crate::core::effects::EFFECTS_ID;
    use crate::core::object::Shape;
    use crate::core::particles::Preset;
    use crate::core::scene::Scene;
    use crate::core::timeline::Property;
    use crate::export::settings::ExportFormat;
    use crate::project::assets::{Asset, AssetKind};

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dmc_project_{}_{}", std::process::id(), tag));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn rich_project() -> Project {
        let mut scene = Scene::new();
        let cube = scene.add("Cube", Shape::Rectangle { width: 80.0, height: 60.0 }, [10.0, 20.0]);
        scene.get_mut(cube).unwrap().glow = 0.7;
        scene
            .timeline
            .set_key(cube, Property::PositionX, 0.0, 0.0, Easing::Linear);
        scene
            .timeline
            .set_key(cube, Property::PositionX, 1.0, 250.0, Easing::Bounce);
        scene
            .timeline
            .set_key(CAMERA_ID, Property::CameraZoom, 1.0, 1.5, Easing::EaseOut);
        scene
            .timeline
            .set_key(EFFECTS_ID, Property::Fade, 2.0, 1.0, Easing::Linear);
        scene.timeline.add_impulse(1.0, Some(cube), [100.0, -50.0]);
        scene.add_emitter(Preset::Explosion, [0.0, 0.0]);
        let text = scene.add_text([0.0, 100.0]);
        scene
            .get_mut(text)
            .unwrap()
            .text
            .as_mut()
            .unwrap()
            .content = "The End".to_owned();
        scene.lighting.shadow_angle = 33.0;
        scene.camera.follow = Some(cube);

        let mut project = Project::new("Rich", scene);
        project.add_scene("Second");
        project.assets.push(Asset {
            name: "Title".to_owned(),
            path: "assets/Title.ttf".to_owned(),
            kind: AssetKind::Font,
        });
        project.font = Some("Title".to_owned());
        project.export.format = ExportFormat::Gif;
        project.export.width = 1920;
        project.export.name = "demo".to_owned();
        project.view.zoom = 2.0;
        project.view.playhead = 1.5;
        project
    }

    #[test]
    fn names_are_made_safe_for_files() {
        assert_eq!(sanitize_name("My Shot 2!"), "My_Shot_2");
        assert_eq!(sanitize_name("???"), "project");
        assert_eq!(sanitize_name("  "), "project");
        assert_eq!(sanitize_name(&"a".repeat(100)).len(), 60);
    }

    #[test]
    fn paths_use_the_projects_folders() {
        assert_eq!(path_for_name("Shot 1"), projects_dir().join("Shot_1.dmc"));
        assert_eq!(autosave_path("Shot 1"), autosave_dir().join("Shot_1.dmc"));
    }

    #[test]
    fn a_rich_project_survives_a_round_trip() {
        let project = rich_project();
        let text = to_json(&project).unwrap();
        let loaded = from_json(&text).unwrap();
        assert_eq!(loaded, project);
    }

    #[test]
    fn the_file_carries_its_format_and_version() {
        let text = to_json(&rich_project()).unwrap();
        let value: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["format"], FORMAT);
        assert_eq!(value["version"], current_version());
        assert!(value["saved_with"].is_string());
    }

    #[test]
    fn invalid_json_is_reported() {
        let error = from_json("{ not json").unwrap_err();
        assert!(error.contains("not valid JSON"));
    }

    #[test]
    fn other_files_are_not_projects() {
        assert!(from_json("[1, 2, 3]").unwrap_err().contains("not a DMC Studio project"));
        assert!(from_json(r#"{ "format": "something-else", "version": 1 }"#)
            .unwrap_err()
            .contains("not a DMC Studio project"));
    }

    #[test]
    fn a_missing_version_is_reported() {
        let error = from_json(r#"{ "format": "dmc-project" }"#).unwrap_err();
        assert!(error.contains("no version"));
    }

    #[test]
    fn newer_projects_are_refused_with_a_clear_message() {
        let text = to_json(&rich_project()).unwrap();
        let mut value: Value = serde_json::from_str(&text).unwrap();
        value["version"] = Value::from(current_version() + 5);
        let error = from_json(&value.to_string()).unwrap_err();
        assert!(error.contains("newer version"));
    }

    #[test]
    fn broken_references_are_repaired_on_load() {
        let mut project = rich_project();
        project.font = Some("ghost".to_owned());
        project.active = 40;
        project.scenes[0].scene.camera.follow = Some(9999);
        let loaded = from_json(&to_json(&project).unwrap()).unwrap();
        assert_eq!(loaded.font, None);
        assert_eq!(loaded.active, 1);
        assert_eq!(loaded.scenes[0].scene.camera.follow, None);
    }

    #[test]
    fn saving_and_loading_use_the_disk() {
        let root = temp_dir("disk");
        let path = root.join("shot.dmc");
        let project = rich_project();
        save(&path, &project).unwrap();
        assert_eq!(load(&path).unwrap(), project);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn saving_leaves_no_temporary_file_and_creates_folders() {
        let root = temp_dir("tmp");
        let path = root.join("nested").join("deeper").join("shot.dmc");
        save(&path, &rich_project()).unwrap();
        save(&path, &rich_project()).unwrap();
        let names: Vec<String> = fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["shot.dmc".to_owned()]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn loading_a_missing_file_is_an_error() {
        let root = temp_dir("none");
        let error = load(&root.join("nope.dmc")).unwrap_err();
        assert!(error.contains("Cannot read"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn listing_returns_only_project_files_sorted_by_name() {
        let root = temp_dir("list");
        let project = rich_project();
        save(&root.join("beta.dmc"), &project).unwrap();
        save(&root.join("Alpha.dmc"), &project).unwrap();
        fs::write(root.join("notes.txt"), b"x").unwrap();
        fs::create_dir_all(root.join("folder.dmc")).unwrap();

        let names: Vec<String> = list(&root).into_iter().map(|l| l.name).collect();
        assert_eq!(names, vec!["Alpha".to_owned(), "beta".to_owned()]);
        assert!(list(&root.join("missing")).is_empty());
        let _ = fs::remove_dir_all(&root);
    }
}