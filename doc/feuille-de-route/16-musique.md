# 16. Musique

[Sommaire](README.md) · Précédent : [Ensuite](15-ensuite.md)

Écrite le 27 décembre 2026. Stéphane a choisi le [sous-ensemble du langage](#les-choix) ; les autres choix étaient des conseils, suivis depuis.

> **Toutes les étapes sont faites.** Le langage, les sons et leur calcul sont dans la [documentation d'`oxydoras-ext-strudel`](../oxydoras-ext-strudel/README.md). Cette fiche garde le plan de départ, les choix et leurs raisons, et ce qui reste à faire.

## But

Écrire la musique d'un jeu comme on écrit ses shaders : dans un fichier texte, que le moteur lit, exécute et recharge pendant que le jeu tourne. Le langage est celui de [Strudel](https://strudel.cc), un outil de *live coding* (de la musique programmée en direct).

Le crate `oxydoras-ext-strudel` doit savoir :

1. charger un fichier de code Strudel ;
2. le jouer ;
3. allumer et couper des pistes pendant la lecture ;
4. recevoir des paramètres du jeu, comme un shader reçoit des uniforms.

## Un morceau

```js
setcpm(120/4)                                   // 30 cycles par minute, soit 120 temps par minute

const tension = slider(0.2, 0, 1)               // un paramètre : valeur de départ, minimum, maximum

drums: s("bd*4, ~ sd ~ sd, hh*8")               // grosse caisse, caisse claire, charleston
bass: note("<c2 c2 eb2 f2>*8").s("sawtooth").lpf(tension.range(200, 2000))
_lead: note("c4 [eb4 g4] <bb4 g4>").s("square").decay(.1).sustain(0)
```

Tout y est déjà du Strudel, sans rien inventer :

- **Les pistes** sont les étiquettes de Strudel : `drums:`, `bass:`. Un `_` devant le nom coupe la piste au départ. `$:` marche aussi, pour une piste sans nom, mais le jeu ne peut alors pas la désigner.
- **Les paramètres** sont des `slider` rangés dans une constante. Sur le site, c'est un curseur à la souris ; dans le jeu, le nom de la constante devient le nom de l'uniform.

Le même fichier peut donc se composer dans le navigateur, puis se jouer dans le jeu. Le traducteur officiel (`@strudel/transpiler` 1.3.0) accepte ce morceau ; il n'a pas encore été écouté sur le site.

Entre guillemets, c'est la *mini-notation* : elle partage un cycle, la boucle de base, en parts égales. Elle est décrite [ici](../oxydoras-ext-strudel/01-ecrire-un-morceau.md#la-mini-notation).

## Du texte au haut-parleur

```text
fichier → analyse → Song (pistes et motifs) → événements → synthèse → carte son
                                                  ↑             ↑
                                             paramètres   pistes coupées
```

**Un motif est une fonction du temps**, comme un shader est une fonction de la position. On lui demande « que se passe-t-il entre 0 et 1/4 ? », et il répond par une liste d'événements : un début, une fin, une valeur. Il ne garde aucun état : on peut poser deux fois la question, ou sauter au milieu du morceau. `a.fast(2)` ne recopie rien : il interroge `a` avec un temps deux fois plus rapide.

**Les temps sont des fractions exactes.** Un tiers de cycle n'existe pas en `f32`, et l'erreur se cumulerait jusqu'à décaler deux pistes.

## Les threads

La carte son appelle notre code toutes les quelques millisecondes, dans son propre thread. En retard, on entend un craquement. Dans ce thread, donc : ni allocation, ni `Mutex`, ni lecture de fichier.

| Thread | Travail |
| --- | --- |
| Le jeu | Change un paramètre, coupe une piste |
| Le séquenceur | Relit le fichier s'il a changé, interroge les motifs environ 100 ms en avance, envoie les notes dans une file sans verrou. Il ouvre aussi la carte son |
| L'audio | Prend les notes dans la file et calcule les échantillons |

- **Couper une piste** agit dans le thread audio : c'est presque immédiat. Le volume descend en 10 ms, car un arrêt net s'entend comme un clic. Ses notes sont toujours calculées, en silence : elle revient donc aussitôt, à sa place dans le morceau.
- **Un paramètre** est lu au départ de chaque note, comme dans Strudel. Il s'entend donc avec un retard d'environ 100 ms : bien pour une ambiance, trop pour un bruitage.
- **Un fichier rechargé avec une erreur** ne coupe pas la musique : l'ancien morceau continue, et le message donne la ligne et la colonne.
- **Un fichier rechargé sans erreur** prend la suite au même endroit du cycle. Une piste ou un paramètre garde ce que le jeu en a fait, sauf si sa valeur dans le fichier vient de changer.
- **Sans carte son**, le jeu tourne sans musique, et un message le signale. `core::audio` réessaie chaque seconde : brancher un casque suffit. Il en va de même quand Windows change de sortie.

## Côté jeu

```rust
let audio = Audio::new();
let music = audio.play_music("music/breakout.strudel")?;

music.set_track("lead", true);      // la mélodie entre
music.set_param("tension", 0.8);    // le filtre s'ouvre
```

Un nom inconnu ne fait pas planter le jeu : il est signalé une fois, avec les noms qui existent. Détruire `music` éteint le morceau en douceur.

Le calcul est dans [`live`](../../oxydoras-ext-strudel/src/live/mod.rs), un fichier par thread : `controls.rs` pour le jeu, `sequencer.rs`, puis `engine.rs` pour l'audio. La carte son, le mélange et la relecture des fichiers sont dans le moteur : voir la page [Audio](../oxydoras-core/12-audio.md).

`oxydoras-ext-strudel` ne dépend ni de Vulkan ni de `oxydoras-core` : il sert aussi hors du moteur, et ses tests n'ont pas besoin de GPU.

## Les choix

| Question | Conseil | L'autre voie |
| --- | --- | --- |
| **Quel langage ?** | Un sous-ensemble : la mini-notation, les fonctions courantes, les étiquettes et les constantes. Une fonction absente donne une erreur claire | Strudel est du JavaScript, donc tout accepter demande d'intégrer un moteur JavaScript. Les morceaux trouvés en ligne marcheraient plus souvent, mais il resterait à écrire toutes les fonctions qu'ils appellent |
| **Qui calcule le son ?** | Nous : oscillateurs, enveloppe et filtre font peu de code, et c'est la partie qui ressemble le plus à un shader | `fundsp` (MIT ou Apache 2.0) : plus d'effets tout de suite, moins à comprendre |
| **Quels sons de batterie ?** | Calculés eux aussi : une grosse caisse est un sinus dont la note chute très vite. Mêmes noms que Strudel, mais un son différent du site | Des fichiers WAV. Ceux de [Dirt-Samples](https://uzu.lurk.org/t/re-distribute-tidalcycles-dirt-samples/5547), très utilisés, sont d'origine largement inconnue : à ne pas livrer avec un jeu. À ajouter plus tard, avec nos propres fichiers |
| **Comment parler à la carte son ?** | `cpal` (Apache 2.0), sous Windows seulement pour commencer. `rtrb` (MIT ou Apache 2.0) pour la file sans verrou | Écrire le binding WASAPI à la main, comme pour Vulkan. Faisable, mais c'est un projet en soi |
| **Et sous Linux ?** | Le morceau s'écrit dans un fichier WAV. Les tests n'ont donc pas besoin de carte son | `cpal` y demande les fichiers de développement d'ALSA |

## Licence et nom

- **Le code.** Strudel est sous AGPL : en reprendre ou en traduire le code obligerait à publier Oxydoras, une fois distribué, sous une licence compatible. On part donc de sa [documentation](https://strudel.cc/learn/mini-notation), jamais de ses sources. Le faire tourner à côté pour comparer les résultats reste possible.
- **Le nom.** Le crate s'appelait `oxydoras-music`, car la [FAQ de Strudel](https://strudel.cc/learn/faq/) demande de ne pas mettre « strudel » dans le nom d'un projet, pour qu'on ne le croie pas officiel. Stéphane l'a renommé `oxydoras-ext-strudel` le 27 décembre 2026, pour le ranger avec les autres technologies, « pour l'instant ». À revoir avant de le publier.

## Les étapes

Une branche, des tests et, dès que possible, quelque chose à écouter à chaque fois.

| Étape | Contenu | Ce qu'on obtient | Taille |
| --- | --- | --- | --- |
| **M1. Les motifs** (fait) | Fractions, `Pattern`, mini-notation | L'exemple `3000_patterns` : un rythme affiché dans la console | M |
| **M2. Le son** (fait) | Oscillateurs, enveloppe, filtre, batterie, mélange des pistes | L'exemple `3001_first_song` : un premier fichier WAV à écouter | M |
| **M3. Le fichier** (fait) | Analyse du code, étiquettes, constantes, erreurs avec ligne et colonne | L'exemple `3002_song_file` : un `.strudel` devient un WAV | M |
| **M4. En direct** (fait) | Carte son, séquenceur, pistes, paramètres, rechargement | L'exemple `1016_music` : on édite le fichier, et la musique change | L |
| **Les effets** (fait) | Ondes larges, filtre qui bouge, écho, réverbération, saturation, pompage | L'exemple `3003_modern_song` : un son électro d'aujourd'hui, et non de vieille console | M |
| **M5. Dans le jeu** (fait) | Le casse-briques pilote son morceau, et joue des bruitages | Le filtre s'ouvre à mesure que le mur se casse, et la mélodie entre au quart | S |

Pas encore fait : lire nos propres fichiers WAV, gammes et accords, un panneau imgui avec un curseur par paramètre et une case par piste.

Claude a écrit chaque étape, après l'avoir expliquée ; Stéphane a fait M5. M1 est vérifiée contre le vrai Strudel : 83 motifs donnent les mêmes événements, aux mêmes instants. Le hasard (`?` et `|`) suit les mêmes règles, mais pas les mêmes tirages.

## Ce que le module comprend

Toutes les fonctions sont dans la documentation : [le langage](../oxydoras-ext-strudel/01-ecrire-un-morceau.md), puis [les sons et les effets](../oxydoras-ext-strudel/02-sons-et-effets.md). [Ce qui manque](../oxydoras-ext-strudel/01-ecrire-un-morceau.md#ce-qui-manque) y est aussi.

**Pourquoi des orbites ?** Un écho et une réverbération par note coûteraient trop cher. Les notes d'une orbite sont donc additionnées d'abord, et l'effet n'est calculé qu'une fois, comme un post-process sur une passe entière. Deux pistes qui veulent un écho différent ont besoin de deux orbites.

Les valeurs par défaut de l'enveloppe et les niveaux sont les nôtres : un morceau aura les mêmes notes que sur le site, mais pas tout à fait le même son.

## Les pièges

- **Les clics.** Toute coupure nette s'entend : début et fin de note, piste coupée, morceau rechargé.
- **La saturation.** Les pistes s'additionnent et dépassent vite 1. Garder de la marge, et une limite douce à la fin.
- **Le grésillement des aigus.** Une onde carrée ou en dents de scie calculée naïvement crée de fausses notes : c'est l'aliasing, comme en rendu. La correction usuelle s'appelle PolyBLEP.
- **La fréquence de la carte son.** 48 000 ou 44 100 selon les PC : la lire, ne jamais la supposer.
- **Le mode debug.** Le calcul du son sans optimisation est environ sept fois plus lent. Avec une centaine de notes à la fois, il prenait la moitié du temps disponible. Ce crate est donc compilé avec `opt-level = 3`, même en debug : pour y suivre le code pas à pas, retirer cette option du `Cargo.toml` à la racine.

## C'est fini quand

- Le morceau d'exemple se joue plusieurs minutes sans craquement.
- Couper une piste ou changer `tension` s'entend, sans clic.
- Une faute dans le fichier affiche sa ligne, et la musique continue.
- Le même fichier se joue sur strudel.cc : mêmes notes au même moment, avec des sons différents.
