# Tests de oxydoras-ext-strudel

Chaque test est aussi un exemple : il montre comment se servir d'une partie du crate, puis vérifie le résultat.

| Fichier | Ce qu'il montre |
| --- | --- |
| `000_fraction.rs` | Compter le temps en fractions exactes |
| `001_pattern.rs` | Construire des motifs, les accélérer, les empiler, et leur demander ce qui se joue |
| `002_mini_notation.rs` | Écrire un motif en mini-notation, et comprendre une faute |
| `003_strudel.rs` | Vérifier que la mini-notation donne les mêmes événements que le vrai Strudel, sur les motifs de [`strudel/patterns.txt`](strudel/patterns.txt) |
| `004_notes.rs` | Transformer des motifs en notes, et leur ajouter des réglages comme le volume ou le filtre |
| `005_synth.rs` | Calculer un son échantillon par échantillon : ondes, enveloppe, filtres, batterie et mélange |
| `006_song.rs` | Réunir des pistes dans un morceau, et l'écrire dans un fichier WAV |
| `007_song_file.rs` | Lire un morceau écrit en Strudel, couper ses pistes, changer ses paramètres, et comprendre une faute |
| `008_strudel_songs.rs` | Vérifier que des morceaux entiers, dans [`strudel/songs`](strudel/songs), donnent les mêmes notes et les mêmes réglages que le vrai Strudel |
| `009_live.rs` | Jouer un morceau au fur et à mesure, en changeant ses pistes, ses paramètres et son texte |
| `010_effects.rs` | Rendre le son moderne : ondes larges, filtre qui bouge, écho, réverbération, saturation et pompage |
| `011_documentation.rs` | Vérifier que chaque morceau de la [documentation](../../doc/oxydoras-ext-strudel/README.md) se lit et donne du son |

Les numéros vont du plus simple au plus évolué. Un nouveau fichier prend le numéro suivant.

```sh
cargo test -p oxydoras-ext-strudel
```

Ils n'ont besoin ni de GPU, ni de carte son, ni de Strudel : ses réponses sont enregistrées à côté des motifs et des morceaux. Pour comparer un motif de plus, ajoute-le à `patterns.txt`, puis suis le mode d'emploi au début de [`strudel/generate.mjs`](strudel/generate.mjs). Pour un morceau, c'est [`strudel/generate-songs.mjs`](strudel/generate-songs.mjs).
