//! Lit tous les morceaux de `doc/oxydoras-ext-strudel`, les blocs `js` : un lecteur doit pouvoir les copier tels quels.

use std::fs;
use std::path::Path;

use oxydoras_ext_strudel::Song;

const PAGES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../doc/oxydoras-ext-strudel");

/// Les blocs `js` d'une page, avec le numéro de la ligne où chacun s'ouvre.
fn songs(page: &str) -> Vec<(usize, String)> {
    let mut songs = Vec::new();
    let mut lines = page.lines().zip(1..);
    while let Some((line, number)) = lines.next() {
        if line == "```js" {
            songs.push((number, lines.by_ref().map(|(line, _)| line).take_while(|line| *line != "```").collect::<Vec<_>>().join("\n")));
        }
    }
    songs
}

#[test]
fn every_song_of_the_documentation_plays() {
    let mut count = 0;
    for entry in fs::read_dir(PAGES).unwrap() {
        let path = entry.unwrap().path();
        for (line, text) in songs(&fs::read_to_string(&path).unwrap()) {
            let place = format!("{}, bloc de la ligne {line}", Path::new(path.file_name().unwrap()).display());
            let song: Song = text.parse().unwrap_or_else(|error| panic!("{place} : {error}"));

            let frames = song.render(1, 8_000);
            assert!(frames.iter().any(|frame| frame.left.abs() > 0.01), "{place} : silence");
            count += 1;
        }
    }
    // Un répertoire déplacé ferait réussir le test sans rien lire.
    assert!(count > 5, "seulement {count} morceaux trouvés");
}
