# 3. Utiliser le crate

[Sommaire](README.md) · Précédent : [Les sons et les effets](02-sons-et-effets.md) · Suivant : [Comment ça marche](04-comment-ca-marche.md)

**Pour un jeu, passe par [`core::audio`](../oxydoras-core/12-audio.md)** : il s'occupe de la carte son, des threads et de la relecture des fichiers. Cette page sert à tout le reste : un outil en ligne de commande, un test, un autre moteur, ou la curiosité.

## Charger un morceau

`Song::load` lit un fichier. `parse` lit un texte déjà en mémoire. Les deux rendent un **`Song`**, dont les pistes et les paramètres sont publics :

```rust
use oxydoras_ext_strudel::{Song, SyntaxError};

fn main() -> Result<(), SyntaxError> {
    let mut song: Song = r#"
        const tension = slider(0.2, 0, 1)
        bass: note("c2*8").s("sawtooth").lpf(tension.range(200, 2000))
        _lead: note("c4 eb4 g4")
    "#
    .parse()?;

    assert_eq!(song.tracks.len(), 2);

    // Allumer une piste coupée.
    let lead = song.track_mut("lead").expect("le morceau a une mélodie");
    assert!(lead.muted);
    lead.muted = false;

    // Changer un paramètre. Une valeur hors limites est ramenée à la limite.
    let tension = song.param("tension").expect("le morceau a un paramètre");
    tension.set(3.0);
    assert_eq!(tension.get(), 1.0);
    Ok(())
}
```

Une copie d'un `Param` désigne la même valeur que l'original, et peut servir depuis un autre thread.

## Écrire un fichier WAV

`render` calcule tout le son des premiers cycles, puis laisse les dernières notes et les échos s'éteindre. `write_wav` l'écrit en stéréo, sur 16 bits :

```rust
use std::error::Error;
use std::fs::File;
use std::io::{BufWriter, Write};

use oxydoras_ext_strudel::{Song, write_wav};

const SAMPLE_RATE: u32 = 48_000;

fn export(song: &str, output: &str) -> Result<(), Box<dyn Error>> {
    let frames = Song::load(song)?.render(16, SAMPLE_RATE);

    // Chaque valeur fait une petite écriture : sans `BufWriter`, ce serait très lent.
    let mut file = BufWriter::new(File::create(output)?);
    write_wav(&mut file, &frames, SAMPLE_RATE)?;
    file.flush()?;
    Ok(())
}
```

`render` rend un `Vec<Frame>`. Une **`Frame`** est la valeur envoyée aux deux oreilles à un instant, entre -1 et 1. Les pistes coupées n'y sont pas.

## Interroger un motif

Un `Pattern` est une fonction du temps. On lui demande ce qui se passe entre deux instants, et il répond par des événements :

```rust
use oxydoras_ext_strudel::{Fraction, Span, SyntaxError, mini};

fn main() -> Result<(), SyntaxError> {
    let rhythm = mini::parse("bd [sd sd]")?.fast(Fraction::from(2));

    for event in rhythm.query(Span::cycle(0)) {
        println!("{} de {} à {}", event.value, event.whole.begin.to_f64(), event.whole.end.to_f64());
    }
    assert_eq!(rhythm.query(Span::cycle(0)).len(), 6);
    Ok(())
}
```

Un événement a deux durées. **`whole`** est la note entière, et **`part`** le morceau qui tombe dans la demande. Une note à cheval sur deux demandes est donc rendue deux fois : `has_onset` dit laquelle contient son départ, et c'est la seule à jouer.

## Construire un morceau en Rust

Le texte n'est pas obligatoire. `Pattern::notes` crée des notes, et `with` leur ajoute un réglage :

```rust
use oxydoras_ext_strudel::{Control, Pattern, Song, SyntaxError, Track, mini};

/// `bass: note("c2 c2 eb2 f2").s("sawtooth").lpf("<400 800>")`
fn bass_song() -> Result<Song, SyntaxError> {
    let notes = Pattern::notes(Control::Note, mini::parse("c2 c2 eb2 f2")?);
    let notes = notes.with(Control::Sound, mini::parse("sawtooth")?);
    let notes = notes.with(Control::LowPass, mini::parse("<400 800>")?);
    Ok(Song::new(vec![Track::new("bass", notes)]))
}
```

`Song::new` donne le tempo par défaut, 2 secondes par cycle. Le champ `cycles_per_second` le change.

## Jouer en direct

`render` calcule tout d'avance, donc le jeu ne peut plus rien changer. Le module `live` calcule au fur et à mesure, avec trois objets, un par thread :

| Objet | Thread | Rôle |
| --- | --- | --- |
| `Controls` | Le jeu | Coupe des pistes, change des paramètres |
| `Sequencer` | Le séquenceur | Interroge les motifs 100 ms en avance, et envoie les notes |
| `Engine` | L'audio | Calcule les échantillons, sans jamais attendre |

```rust
use oxydoras_ext_strudel::live::Sequencer;
use oxydoras_ext_strudel::synth::Frame;
use oxydoras_ext_strudel::{Song, SyntaxError};

fn main() -> Result<(), SyntaxError> {
    let song: Song = r#"drums: s("bd*4")"#.parse()?;

    let mut sequencer = Sequencer::new(song);
    let mut engine = sequencer.connect(48_000); // à confier au thread de la carte son
    let controls = sequencer.controls().clone(); // à garder dans le jeu

    // 10 ms de son à chaque tour, comme le demande une carte son.
    let mut block = [Frame::default(); 480];
    for turn in 0..100 {
        sequencer.advance();
        engine.fill(&mut block);
        // ... envoyer `block` à la carte son

        if turn == 50 {
            controls.set_track("drums", false);
        }
    }
    assert!(!controls.tracks()[0].audible);
    Ok(())
}
```

- **`advance`** doit être appelé bien plus souvent que toutes les 100 ms, sinon la musique a des trous.
- **`connect`** prépare une nouvelle sortie : à rappeler quand la carte son change. Le morceau continue où il en était.
- **`replace`** met un autre morceau à la place, sans revenir au début. C'est ainsi qu'un fichier relu prend la suite. Une piste ou un paramètre garde ce que le jeu en a fait, sauf si sa valeur dans le fichier vient de changer.

## Les erreurs

| Type | Quand | Ce qu'il contient |
| --- | --- | --- |
| `SyntaxError` | Une faute dans le texte | `reason`, le message, et `place`, la ligne et la colonne |
| `LoadError::File` | Le fichier ne peut pas être lu | Le chemin et l'erreur du système |
| `LoadError::Syntax` | Le fichier contient une faute | Le chemin et la `SyntaxError` |

```rust
use oxydoras_ext_strudel::Song;

fn main() {
    let error = "drums: s(\"bd*4\")\nbass: note(\"c2\").wobble(3)".parse::<Song>().unwrap_err();
    assert_eq!(error.place.line, 2);
    println!("{error}"); // « ligne 2, colonne … : … »
}
```

Une `LoadError` ne répète pas sa cause dans son message. Pour voir la ligne, affiche aussi `source()`, comme le fait l'exemple `3002_song_file`.

`render` et `Sequencer::new` paniquent si le tempo n'est pas plus grand que 0. Un morceau lu dans un texte a toujours un tempo valable : cela ne concerne que ceux construits en Rust.

## Voir aussi

- Tests : `006_song.rs`, `007_song_file.rs`, `009_live.rs`.
- Exemples : `3001_first_song`, construit en Rust, et `3002_song_file`, lu dans un fichier.
