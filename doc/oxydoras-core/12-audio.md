# 12. Audio

[Sommaire](README.md) · Précédent : [Erreurs et dépannage](11-erreurs.md) · Suivant : [Modèles 3D](13-modeles.md)

Le son du jeu : la **musique**, et les **bruitages** qui répondent à ce qui se passe. Les deux s'écrivent en Strudel, un langage qui décrit un morceau comme un shader décrit une image. Cette page montre comment le jeu les joue. Pour les écrire, voir la [documentation d'`oxydoras-ext-strudel`](../oxydoras-ext-strudel/README.md) : le [langage](../oxydoras-ext-strudel/01-ecrire-un-morceau.md), puis les [sons et les effets](../oxydoras-ext-strudel/02-sons-et-effets.md).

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

## Jouer un bruitage

Un bruitage est court, et joué une seule fois, quand quelque chose arrive. `load_sound` calcule tout le son d'avance et rend un **`Sound`**, gardé en mémoire. `play` le relit, sans rien recalculer :

```rust
use oxydoras_core::audio::{Audio, Playback, Sound};
use oxydoras_core::error::CoreError;

struct Sounds {
    paddle: Sound,
    brick: Sound,
}

impl Sounds {
    /// Au démarrage : le calcul prend trop de temps pour le faire pendant la partie.
    fn load(audio: &Audio) -> Result<Self, CoreError> {
        Ok(Self { paddle: audio.load_sound("sounds/paddle.strudel")?, brick: audio.load_sound("sounds/brick.strudel")? })
    }
}

fn on_paddle_hit(audio: &Audio, sounds: &Sounds) {
    audio.play(&sounds.paddle);
}

/// `combo` : les briques cassées depuis le dernier passage par la raquette.
fn on_brick_broken(audio: &Audio, sounds: &Sounds, combo: u32) {
    // Un demi-ton de plus à chaque brique, une octave au plus.
    let pitch = 2.0_f32.powf(combo.min(12) as f32 / 12.0);
    audio.play_with(&sounds.brick, Playback { pitch, volume: 0.8 });
}
```

- **Le fichier** est un morceau d'un seul cycle. `setcpm(60)` lui donne une seconde, et la note doit s'éteindre seule, avec `.decay(.1).sustain(0)`. Le silence de la fin est retiré.
- **Le même bruitage peut se superposer à lui-même.** Chaque appel à `play` crée une « voix », qui avance de son côté. Il y en a 32 au plus ; au-delà, les nouvelles sont perdues sans message.
- **`pitch`** multiplie la hauteur, de 1/4 à 4. Le son est lu plus vite ou plus lentement, donc sa durée change aussi. Un peu de variation évite de lasser : le même choc, répété cent fois à l'identique, s'entend vite comme une machine.
- **Le fichier n'est pas relu** quand il change, contrairement à un morceau. Il faut le recharger.

Dans un jeu écrit avec bevy_ecs, les systèmes ne jouent rien eux-mêmes. Ils notent ce qui est arrivé dans une ressource, et l'état du jeu la vide après `scene.update` pour jouer les sons. Les règles restent ainsi testables sans carte son.

## Comment ça marche

```mermaid
flowchart LR
    game["le jeu<br/>Audio, Music, Sound"] -- "pistes, paramètres, volumes, bruitages" --> conductor
    conductor["le chef d'orchestre<br/>conductor.rs"] -- "notes, 100 ms en avance<br/>bruitages, aussitôt" --> mixer
    mixer["la carte son<br/>mixer.rs, device.rs"] --> speakers["haut-parleurs"]
```

| Thread | Travail |
| --- | --- |
| Le jeu | Change une valeur et repart aussitôt |
| Le chef d'orchestre | Ouvre la carte son, relit les fichiers, prépare les notes, transmet les bruitages |
| La carte son | Calcule chaque morceau, relit chaque bruitage, les additionne, applique les volumes |

Le dernier est le plus pressé : en retard, on entend un craquement. Il ne réserve donc pas de mémoire et n'attend personne. Un morceau ou un bruitage fini repart même vers le chef d'orchestre, qui le détruit à sa place.

Un bruitage demandé pendant que la carte son s'ouvre est oublié après 100 ms : mieux vaut pas de choc qu'un choc bien après l'image.

Le partage du travail entre les crates est simple : `oxydoras-ext-strudel` calcule du son et ne sait pas où il va ; `core::audio` l'envoie à la carte son et ne sait pas ce qu'est une note.

## À savoir

- **Sans carte son**, le jeu tourne en silence, avec un message. Le moteur réessaie chaque seconde : brancher un casque suffit. Il en va de même quand Windows change de sortie.
- **Hors de Windows**, il n'y a pas encore de sortie son : tout marche, en silence.
- **Le volume** monte ou descend en 20 ms, car un saut s'entend comme un clic.
- **Trop fort ?** Quand plusieurs sons s'additionnent, le mélange est retenu en douceur juste avant la limite de la carte son.

L'exemple [`1016_music`](../../oxydoras-example/examples/1016_music/main.rs) montre la musique dans une console, et [`1018_sounds`](../../oxydoras-example/examples/1018_sounds/main.rs) les bruitages. Ses cinq sons (raquette, mur, brique, balle perdue, victoire) peuvent servir de départ.
