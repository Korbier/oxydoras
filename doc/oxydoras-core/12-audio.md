# 12. Audio

[Sommaire](README.md) · Précédent : [Erreurs et dépannage](11-erreurs.md)

Le son du jeu. Pour l'instant, il joue de la **musique** écrite en Strudel, un langage qui décrit un morceau comme un shader décrit une image. Les bruitages viendront dans le même module. Le langage et ses fonctions sont dans la [fiche Musique](../feuille-de-route/16-musique.md).

## Jouer un morceau

Le jeu crée **un seul `Audio`**, au démarrage, et le garde. Il possède la carte son. `play_music` rend une **`Music`**, avec laquelle le jeu fait évoluer le morceau :

```rust
use oxydoras_core::audio::{Audio, Music};
use oxydoras_core::error::CoreError;

struct Sound {
    /// Détruit en premier : la musique s'éteint, puis la sortie son se ferme.
    music: Music,
    audio: Audio,
}

impl Sound {
    fn new() -> Result<Self, CoreError> {
        let audio = Audio::new();
        let music = audio.play_music("music/breakout.strudel")?;
        audio.set_volume(0.8); // le volume général, de 0 à 1
        Ok(Self { music, audio })
    }

    /// À appeler quand la partie avance.
    fn follow(&self, bricks_left: usize, bricks: usize) {
        self.music.set_track("lead", bricks_left * 2 < bricks); // la mélodie entre à la moitié
        self.music.set_param("tension", 1.0 - bricks_left as f32 / bricks as f32);
    }
}
```

- **`set_track`** allume ou coupe une piste. L'effet est presque immédiat.
- **`set_param`** change un paramètre du morceau, comme l'uniform d'un shader. On l'entend environ 100 ms plus tard. La valeur s'applique d'un coup : pour un changement progressif, le jeu l'appelle à chaque pas avec une valeur un peu différente.
- **Le fichier est relu quand on l'enregistre.** Une faute ne coupe pas la musique : l'ancien morceau continue, et le message donne la ligne.
- **Un nom de piste ou de paramètre inconnu** est signalé une fois dans les messages, sans autre effet.

## Changer de morceau

Détruire une `Music` l'éteint en une demi-seconde. Il suffit donc de la remplacer, et les deux morceaux se croisent :

```rust
use oxydoras_core::audio::{Audio, Music};
use oxydoras_core::error::CoreError;

fn start_game(audio: &Audio, music: &mut Music) -> Result<(), CoreError> {
    *music = audio.play_music("music/breakout.strudel")?;
    Ok(())
}
```

Huit morceaux au plus se jouent à la fois. Au-delà, le nouveau est refusé et un message le signale : le jeu a sans doute oublié d'en détruire.

## Comment ça marche

```mermaid
flowchart LR
    game["le jeu<br/>Audio, Music"] -- "pistes, paramètres, volumes" --> conductor
    conductor["le chef d'orchestre<br/>conductor.rs"] -- "notes, 100 ms en avance" --> mixer
    mixer["la carte son<br/>mixer.rs, device.rs"] --> speakers["haut-parleurs"]
```

| Thread | Travail |
| --- | --- |
| Le jeu | Change une valeur et repart aussitôt |
| Le chef d'orchestre | Ouvre la carte son, relit les fichiers, prépare les notes |
| La carte son | Calcule chaque morceau, les additionne, applique les volumes |

Le dernier est le plus pressé : en retard, on entend un craquement. Il ne réserve donc pas de mémoire et n'attend personne. Un morceau fini repart même vers le chef d'orchestre, qui le détruit à sa place.

Le partage du travail entre les crates est simple : `oxydoras-ext-strudel` calcule du son et ne sait pas où il va ; `core::audio` l'envoie à la carte son et ne sait pas ce qu'est une note.

## À savoir

- **Sans carte son**, le jeu tourne en silence, avec un message. Le moteur réessaie chaque seconde : brancher un casque suffit. Il en va de même quand Windows change de sortie.
- **Hors de Windows**, il n'y a pas encore de sortie son : tout marche, en silence.
- **Le volume** monte ou descend en 20 ms, car un saut s'entend comme un clic.
- **Trop fort ?** Quand plusieurs morceaux s'additionnent, le mélange est retenu en douceur juste avant la limite de la carte son.

L'exemple [`1016_music`](../../oxydoras-example/examples/1016_music/main.rs) montre tout cela dans une console.
