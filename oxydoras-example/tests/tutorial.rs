//! Le tutoriel `doc/premier-jeu.md` construit l'exemple `1033_first_game` : son code doit être celui de l'exemple.

const TUTORIAL: &str = include_str!("../../doc/premier-jeu.md");
const FILES: [&str; 3] = [include_str!("../examples/1033_first_game/main.rs"), include_str!("../examples/1033_first_game/game.rs"), include_str!("../examples/1033_first_game/renderer.rs")];

/// Les blocs `rust` de la page, avec des fins de ligne Windows ou non. L'indentation ne compte pas : la page montre des morceaux de fonctions.
fn rust_blocks(page: &str) -> Vec<Vec<&str>> {
    page.split("```rust").skip(1).map(|rest| code_lines(rest.split("```").next().unwrap())).collect()
}

fn code_lines(code: &str) -> Vec<&str> {
    code.lines().map(str::trim).filter(|line| !line.is_empty()).collect()
}

/// La première ligne de `block` qui n'est pas dans `file`, à sa place. L'exemple peut en avoir d'autres au milieu : le tutoriel les ajoute plus tard.
fn missing_line<'a>(block: &[&'a str], file: &str) -> Option<&'a str> {
    let mut lines = code_lines(file).into_iter();
    block.iter().find(|line| !lines.any(|other| other == **line)).copied()
}

#[test]
fn tutorial_matches_the_example() {
    let blocks = rust_blocks(TUTORIAL);
    assert!(!blocks.is_empty());
    for block in blocks {
        let missing: Vec<_> = FILES.iter().filter_map(|file| missing_line(&block, file)).collect();
        assert!(missing.len() < FILES.len(), "bloc de `doc/premier-jeu.md` absent de l'exemple 1033 :\n{}\n\npremière ligne absente de chaque fichier : {missing:#?}", block.join("\n"));
    }
}

#[test]
fn every_line_of_the_game_is_in_the_tutorial() {
    let known = rust_blocks(TUTORIAL).concat();
    let forgotten: Vec<_> = code_lines(FILES[1]).into_iter().filter(|line| !known.contains(line)).collect();
    assert!(forgotten.is_empty(), "lignes de `game.rs` que `doc/premier-jeu.md` ne montre pas :\n{}", forgotten.join("\n"));
}

#[test]
fn a_changed_line_is_detected() {
    let file = "fn main() {\n    first();\n    second();\n}";
    assert_eq!(missing_line(&["fn main() {", "second();"], file), None);
    assert_eq!(missing_line(&["second();", "first();"], file), Some("first();"));
    assert_eq!(missing_line(&["third();"], file), Some("third();"));
}
