use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssetKind {
    Font,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Asset {
    pub name: String,
    pub path: String,
    pub kind: AssetKind,
}

impl Asset {
    pub fn exists(&self) -> bool {
        Path::new(&self.path).is_file()
    }
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

fn unique_destination(dir: &Path, stem: &str, extension: &str) -> PathBuf {
    let first = dir.join(format!("{stem}.{extension}"));
    if !first.exists() {
        return first;
    }
    let mut counter = 1;
    loop {
        let candidate = dir.join(format!("{stem}_{counter}.{extension}"));
        if !candidate.exists() {
            return candidate;
        }
        counter += 1;
    }
}

pub fn import(source: &Path, assets_dir: &Path) -> Result<Asset, String> {
    if !source.is_file() {
        return Err(format!("File not found: {}", source.display()));
    }

    let extension = source
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_owned();
    let kind = match extension.to_ascii_lowercase().as_str() {
        "ttf" | "otf" => AssetKind::Font,
        _ => return Err("Unsupported file type. Fonts must be .ttf or .otf files.".to_owned()),
    };

    let file_name = source
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("asset.ttf")
        .to_owned();
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("asset")
        .to_owned();

    fs::create_dir_all(assets_dir)
        .map_err(|e| format!("Cannot create {}: {e}", assets_dir.display()))?;

    let direct = assets_dir.join(&file_name);
    let destination = if direct.exists() && same_file(source, &direct) {
        direct
    } else {
        let target = unique_destination(assets_dir, &stem, &extension);
        fs::copy(source, &target)
            .map_err(|e| format!("Cannot copy {}: {e}", source.display()))?;
        target
    };

    let name = destination
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("asset")
        .to_owned();
    let path = destination.to_string_lossy().replace('\\', "/");

    Ok(Asset { name, path, kind })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dmc_assets_{}_{}", std::process::id(), tag));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn file_count(dir: &Path) -> usize {
        fs::read_dir(dir).unwrap().count()
    }

    #[test]
    fn importing_copies_a_font_into_the_assets_folder() {
        let root = temp_dir("copy");
        let source = root.join("source");
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("a.ttf"), b"font").unwrap();
        let assets = root.join("assets");

        let asset = import(&source.join("a.ttf"), &assets).unwrap();
        assert_eq!(asset.kind, AssetKind::Font);
        assert_eq!(asset.name, "a");
        assert!(asset.exists());
        assert!(assets.join("a.ttf").is_file());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_file_already_in_the_assets_folder_is_not_copied_again() {
        let root = temp_dir("again");
        let assets = root.join("assets");
        fs::create_dir_all(&assets).unwrap();
        fs::write(assets.join("a.ttf"), b"font").unwrap();

        let first = import(&assets.join("a.ttf"), &assets).unwrap();
        let second = import(&assets.join("a.ttf"), &assets).unwrap();
        assert_eq!(first, second);
        assert_eq!(file_count(&assets), 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_different_file_with_the_same_name_gets_a_suffix() {
        let root = temp_dir("suffix");
        let one = root.join("one");
        let two = root.join("two");
        fs::create_dir_all(&one).unwrap();
        fs::create_dir_all(&two).unwrap();
        fs::write(one.join("a.ttf"), b"first").unwrap();
        fs::write(two.join("a.ttf"), b"second").unwrap();
        let assets = root.join("assets");

        let first = import(&one.join("a.ttf"), &assets).unwrap();
        let second = import(&two.join("a.ttf"), &assets).unwrap();
        assert_eq!(first.name, "a");
        assert_eq!(second.name, "a_1");
        assert!(second.path.ends_with("a_1.ttf"));
        assert_eq!(file_count(&assets), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn unsupported_types_are_refused() {
        let root = temp_dir("type");
        fs::write(root.join("notes.txt"), b"text").unwrap();
        let result = import(&root.join("notes.txt"), &root.join("assets"));
        assert!(result.is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_files_are_refused() {
        let root = temp_dir("missing");
        let result = import(&root.join("nope.ttf"), &root.join("assets"));
        assert!(result.unwrap_err().contains("not found"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn exists_reflects_the_disk() {
        let root = temp_dir("exists");
        let path = root.join("f.ttf");
        fs::write(&path, b"x").unwrap();
        let asset = Asset {
            name: "f".to_owned(),
            path: path.to_string_lossy().into_owned(),
            kind: AssetKind::Font,
        };
        assert!(asset.exists());
        fs::remove_file(&path).unwrap();
        assert!(!asset.exists());
        let _ = fs::remove_dir_all(&root);
    }
}