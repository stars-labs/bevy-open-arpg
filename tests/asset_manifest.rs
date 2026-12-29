//! The files of the game and the code that names them agree.

use std::path::{Path, PathBuf};

fn files(folder: &Path, ending: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).expect("folder") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            found.extend(files(&path, ending));
        } else if path.to_string_lossy().ends_with(ending) {
            found.push(path);
        }
    }
    found
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Text literals of the sources that name a file under `assets`.
fn named() -> Vec<String> {
    const ENDINGS: [&str; 9] = [
        ".glb", ".map", ".ron", ".wgsl", ".png", ".jpg", ".webp", ".ttf", ".ogg",
    ];
    files(&root().join("src"), ".rs")
        .iter()
        .flat_map(|file| {
            let source = std::fs::read_to_string(file).expect("source");
            source
                .split('"')
                .skip(1)
                .step_by(2)
                .filter(|text| text.contains('/') && ENDINGS.iter().any(|end| text.ends_with(end)))
                .filter(|text| !text.contains(['{', ' ', '\n']))
                .map(|text| text.trim_start_matches("../assets/").to_string())
                .collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn every_file_the_code_names_is_there() {
    let named = named();
    assert!(named.len() >= 4, "{named:?}");
    let missing: Vec<_> = named
        .iter()
        .filter(|name| !root().join("assets").join(name).is_file())
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn every_source_of_borrowed_material_is_listed() {
    let notes = std::fs::read_to_string(root().join("docs/ASSET_SOURCES.md")).expect("notes");
    for folder in std::fs::read_dir(root().join("assets")).expect("assets") {
        let name = folder.expect("entry").file_name();
        let name = name.to_string_lossy();
        assert!(notes.contains(&format!("`{name}/")), "assets/{name}");
    }
}
