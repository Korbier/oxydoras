# Documentation d'oxydoras-ext-strudel

`oxydoras-ext-strudel` calcule la musique et les bruitages du moteur. On lui donne un texte, il rend du son :

- le texte décrit **ce qui se joue**, comme un shader décrit ce qui s'affiche ;
- le langage est celui de [Strudel](https://strudel.cc), un outil de *live coding* (de la musique programmée en direct), dont ce crate lit une partie ;
- tous les sons sont **calculés**, batterie comprise. Il n'y a aucun fichier audio.

Il ne connaît ni Vulkan, ni le moteur, ni la carte son. Dans un jeu, tu ne t'en sers pas directement : [`core::audio`](../oxydoras-core/12-audio.md) charge les fichiers `.strudel` et envoie le son aux haut-parleurs. Tu as alors surtout besoin des pages 1 et 2. Les pages 3 et 4 servent à utiliser le crate seul, ou à le modifier.

## Sommaire

| Page | Contenu |
| --- | --- |
| [1. Écrire un morceau](01-ecrire-un-morceau.md) | Les pistes, le tempo, les motifs, les paramètres : tout le langage |
| [2. Les sons et les effets](02-sons-et-effets.md) | Les instruments, l'enveloppe, les filtres, l'écho, la réverbération, avec les valeurs par défaut |
| [3. Utiliser le crate](03-utiliser-le-crate.md) | Côté Rust : charger un morceau, le modifier, l'écrire en WAV, le jouer en direct |
| [4. Comment ça marche](04-comment-ca-marche.md) | Du texte au haut-parleur, les threads, le calcul du son, et comment ajouter une fonction |

## Un premier morceau

Copie ce texte dans un fichier `mon_morceau.strudel` :

```js
setcpm(120/4)                       // 120 temps par minute, 4 par cycle

drums: s("bd*4, ~ sd ~ sd, hh*8")   // grosse caisse, caisse claire, charleston
bass: note("<c2 c2 eb2 f2>*8").s("sawtooth").lpf(600)
```

Pour l'écouter en direct, sous Windows, puis le modifier pendant qu'il joue :

```sh
cargo run -p oxydoras-example --example 1016_music -- mon_morceau.strudel
```

Pour en faire un fichier WAV, sur n'importe quel système :

```sh
cargo run -p oxydoras-example --example 3002_song_file -- mon_morceau.strudel
```

Tu peux aussi coller ce texte sur [strudel.cc](https://strudel.cc) : il y joue les mêmes notes, avec des sons un peu différents.

## Le vocabulaire

| Mot | Ce que c'est | Équivalent dans le rendu |
| --- | --- | --- |
| **Cycle** | La boucle de base, qui dure 2 secondes par défaut | |
| **Motif** (*pattern*) | Ce qui se joue pendant un cycle, et qui peut changer au suivant | Une fonction de `uv` |
| **Piste** | Un instrument et ce qu'il joue : batterie, basse, mélodie | Une passe |
| **Paramètre** | Une valeur du morceau que le jeu change | Un uniform |
| **Échantillon** | Une valeur entre -1 et 1. Il en faut environ 48 000 par seconde et par oreille | Un pixel |
| **Oscillateur** | Une forme d'onde qui se répète. Sa vitesse donne la note : 440 fois par seconde pour un la | |
| **Enveloppe** | Le volume d'une note au fil du temps : elle monte, tient, puis s'éteint | Un `smoothstep` |
| **Filtre passe-bas** | Il retire les aigus. Fermé, le son est sourd ; ouvert, il est brillant | Un flou, qui retire les détails |

## Trouver un objet

| Je veux... | Écriture | Page |
| --- | --- | --- |
| Régler la vitesse | `setcpm`, `setcps` | [01](01-ecrire-un-morceau.md#le-tempo) |
| Jouer un rythme | `s("bd*4, ~ sd ~ sd")` | [01](01-ecrire-un-morceau.md#la-mini-notation) |
| Jouer une mélodie | `note("c4 eb4 g4")` | [01](01-ecrire-un-morceau.md#les-notes) |
| Changer de note à chaque cycle | `<c2 eb2>` | [01](01-ecrire-un-morceau.md#la-mini-notation) |
| Couper une piste au départ | `_lead: …` | [01](01-ecrire-un-morceau.md#les-pistes) |
| Laisser le jeu changer une valeur | `const tension = slider(…)` | [01](01-ecrire-un-morceau.md#les-paramètres) |
| Faire varier un réglage tout seul | `sine.range(200, 2000).slow(4)` | [01](01-ecrire-un-morceau.md#les-courbes) |
| Ajouter du hasard | `hh?`, `a \| b`, `degradeBy` | [01](01-ecrire-un-morceau.md#la-mini-notation) |
| Un son court, ou qui s'éteint lentement | `decay`, `sustain`, `release` | [02](02-sons-et-effets.md#lenveloppe) |
| Un son plus sourd | `lpf` | [02](02-sons-et-effets.md#les-filtres) |
| Un son large et épais | `s("supersaw")`, `unison`, `detune` | [02](02-sons-et-effets.md#les-ondes-larges) |
| De l'écho, ou l'impression d'une grande pièce | `delay`, `room` | [02](02-sons-et-effets.md#écho-et-réverbération) |
| Le « pompage » de l'électro | `duck` | [02](02-sons-et-effets.md#le-pompage) |
| Écrire un bruitage | `setcpm(60)`, `decay`, `sustain(0)` | [02](02-sons-et-effets.md#écrire-un-bruitage) |
| Charger un morceau en Rust | `Song::load`, `parse` | [03](03-utiliser-le-crate.md#charger-un-morceau) |
| Écrire un fichier WAV | `Song::render`, `write_wav` | [03](03-utiliser-le-crate.md#écrire-un-fichier-wav) |
| Comprendre une faute | `SyntaxError`, `LoadError` | [03](03-utiliser-le-crate.md#les-erreurs) |
| Jouer au fur et à mesure | `Sequencer`, `Engine`, `Controls` | [03](03-utiliser-le-crate.md#jouer-en-direct) |
| Ajouter une fonction, un réglage, un tambour | | [04](04-comment-ca-marche.md#ajouter-quelque-chose) |

## Les autres documentations

- **La référence de chaque type** est dans le code. `cargo doc -p oxydoras-ext-strudel --no-deps --open` l'ouvre dans le navigateur.
- **Les [tests](../../oxydoras-ext-strudel/tests/README.md)** montrent chaque partie du crate, sans carte son.
- **Les [exemples](../../oxydoras-example/README.md)** `3000` à `3003` s'écoutent ou se lisent dans la console, et `1016_music` et `1018_sounds` passent par le moteur.
- **La page [Audio](../oxydoras-core/12-audio.md)** du core dit comment un jeu lance un morceau et joue un bruitage.
- **La [fiche Musique](../feuille-de-route/16-musique.md)** de la feuille de route garde les choix de départ, et ce qui reste à faire.

## Les exemples de code

Deux commandes vérifient ces pages :

- `cargo test -p oxydoras-ext-strudel --doc` compile et lance les blocs Rust ;
- `cargo test -p oxydoras-ext-strudel --test 011_documentation` lit chaque morceau (les blocs `js`) comme le ferait un jeu.

Chaque bloc `js` est donc un morceau complet, à copier tel quel. Pour ajouter une page, déclare-la aussi dans [`src/documentation.rs`](../../oxydoras-ext-strudel/src/documentation.rs) : le test des morceaux, lui, lit tout le répertoire.
