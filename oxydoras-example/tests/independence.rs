//! Règle du projet : un exemple a tout son code dans son dossier, et n'emprunte rien à un autre.

use std::fs;
use std::path::{Path, PathBuf};

const EXAMPLES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples");

fn files(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path());
    entries.flat_map(|path| if path.is_dir() { files(&path) } else { vec![path] }).collect()
}

/// Ce que ce code Rust va chercher hors de `example`, le dossier de son exemple. Les commentaires peuvent citer d'autres exemples.
fn borrowed_lines<'a>(code: &'a str, example: &str) -> Vec<&'a str> {
    let own_folder = format!("/examples/{example}");
    let borrows = |line: &str| {
        let other_module = line.contains("#[path") || line.contains("include") && line.contains("../");
        let other_file = line.contains("/examples/") && !line.contains(&format!("{own_folder}/")) && !line.contains(&format!("{own_folder}\""));
        other_module || other_file
    };
    code.lines().filter(|line| !line.trim_start().starts_with("//") && borrows(line)).collect()
}

#[test]
fn examples_are_independent() {
    let mut problems = Vec::new();
    for path in files(Path::new(EXAMPLES)).iter().filter(|path| path.extension().is_some_and(|extension| extension == "rs")) {
        let example = path.strip_prefix(EXAMPLES).unwrap().iter().next().unwrap().to_str().unwrap();
        let code = fs::read_to_string(path).unwrap();
        problems.extend(borrowed_lines(&code, example).iter().map(|line| format!("{} : {}", path.display(), line.trim())));
    }
    assert!(problems.is_empty(), "à copier dans le dossier de l'exemple :\n{}", problems.join("\n"));
}

#[test]
fn borrowed_code_is_detected() {
    assert_eq!(borrowed_lines("#[path = \"../1004_solar_system/renderer.rs\"]\nmod renderer;", "1005_scene_file").len(), 1);
    assert_eq!(borrowed_lines("include_bytes!(\"../1002_triangle_core/shaders/triangle.vert.spv\")", "1003_cubes").len(), 1);
    assert_eq!(borrowed_lines("\"/examples/1022_models/robot.gltf\"", "1027_level").len(), 1);
    assert!(borrowed_lines("\"/examples/1022_models/robot.gltf\"\n// comme dans /examples/1004_solar_system/", "1022_models").is_empty());
    assert!(borrowed_lines("\"/examples/1018_sounds\"", "1018_sounds").is_empty());
}
