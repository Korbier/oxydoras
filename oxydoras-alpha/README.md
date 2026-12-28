# Oxydoras Alpha : un casse-briques

Le premier jeu fait avec Oxydoras. Il sert à deux choses : essayer le moteur sur un vrai jeu, et montrer comment on s'en sert.

## Lancer le jeu

Il faut Windows, car le moteur ne sait pas encore ouvrir de fenêtre ailleurs, et un pilote Vulkan 1.3. Depuis la racine du dépôt :

```sh
cargo run --release -p oxydoras-alpha
```

L'exécutable lit ses shaders, sa musique et ses bruitages dans ce dossier : copié seul sur un autre PC, il ne marche pas.

## Jouer

| Touche | En jeu | En pause | Partie finie |
| --- | --- | --- | --- |
| Flèches gauche et droite | Déplacer la raquette | | |
| P | Mettre en pause | Reprendre | |
| Entrée | | | Rejouer |
| Échap | Quitter | Reprendre | Quitter |

- Le but est de casser les 90 briques. Chacune rapporte 10 points.
- La balle perdue repart du centre, et coûte une des cinq vies.
- On vise avec la raquette : au centre, la balle repart tout droit. Plus elle touche près d'un bord, plus elle part de ce côté, jusqu'à 60°. Sa vitesse ne change pas.
- La musique suit la partie : elle s'ouvre à mesure que les briques tombent, la mélodie entre au quart du mur, et la pause baisse le volume.
- Chaque choc a son bruitage : mur, raquette, brique. La musique s'efface un instant quand la balle est perdue.

## Comment c'est fait

```text
src/
├── main.rs              la configuration, la carte son, et le canal entre le jeu et son affichage
├── states/              le jeu, qui ne connaît pas Vulkan
│   ├── game.rs          la partie : crée les entités, lit le clavier, décide de la victoire ou de la défaite
│   ├── game_ecs.rs      les réglages, les composants et les règles
│   ├── pause.rs         la pause
│   └── game_over.rs     la fin de partie
└── rendering/           l'affichage, qui ne connaît pas les règles
    ├── renderer.rs      les passes : la scène, ses contours, puis le panneau du score
    └── scene_pass.rs    dessine tous les objets de la scène
res/
├── music/               le morceau, écrit en Strudel
├── sounds/              les bruitages, écrits de la même façon
└── shaders/             les shaders des objets, `.spv` compris
```

**Les états s'empilent.** `Pause` et `GameOver` se posent sur `Game`, qui reste dessous sans avancer. Fermer la pause fait donc reprendre la partie où elle en était.

**Les règles sont des systèmes** de bevy_ecs, de petites fonctions appelées 60 fois par seconde, toujours dans cet ordre : la raquette et la balle bougent, la balle rebondit sur les murs, la raquette et les briques, puis une balle perdue est remise au centre.

**Le jeu envoie son score par un canal**, un `value_channel` du moteur. À chaque pas, `Game` envoie un `Hud` (score, vies, statut), et le panneau affiche le dernier reçu. Pour voir dans la console chaque changement envoyé, sous PowerShell :

```powershell
$env:RUST_LOG = "info,gui=debug"
cargo run --release -p oxydoras-alpha
```

**Le jeu dirige la musique.** `main` crée un `Audio`, la carte son, que les états se partagent. `Game` lance le morceau en entrant, et garde la `Music` : la détruire l'éteint, donc « rejouer » repart du début. À chaque pas, il règle le paramètre `energy` et la piste `pluck`.

**Les règles ne jouent aucun son.** Elles notent ce qui arrive dans la ressource `GameEvents` : un mur touché, une brique cassée. Après chaque pas, `Game` vide cette liste et joue le bruitage de chaque événement.

## Changer les réglages

Ils sont en haut de [`game_ecs.rs`](src/states/game_ecs.rs) :

| Constante | Effet |
| --- | --- |
| `BRICK_COUNT_X`, `BRICK_COUNT_Y` | Le nombre de briques. Leur largeur s'adapte |
| `BALL_INITIAL_SPEED` | La direction et la vitesse de la balle au départ |
| `BALL_MAX_ANGLE` | L'angle au bord de la raquette. Plus grand, on vise plus loin sur les côtés |
| `PADDLE_WIDTH`, `PADDLE_SPEED` | La taille et la vitesse de la raquette |
| `LIVE_INITIAL_VALUE` | Le nombre de vies |
| `MUSIC_VOLUME`, `MUSIC_LOW_VOLUME` | Le volume de la musique, en temps normal et quand la balle est perdue |

La musique est dans [`song.strudel`](res/music/song.strudel). Le jeu la relit dès qu'elle est enregistrée, même en pleine partie. Une faute n'arrête rien : l'ancien morceau continue, et la console donne la ligne. Les bruitages sont dans [`res/sounds`](res/sounds) : `gain` règle leur volume. Eux ne sont relus qu'au début d'une partie.

Après une modification des shaders, régénère les `.spv` (SDK Vulkan, ou paquet `glslang-tools`) :

```sh
cd oxydoras-alpha/res/shaders
glslangValidator -V objects.vert -o objects.vert.spv
glslangValidator -V -I../../../oxydoras-core/shaders objects.frag -o objects.frag.spv
```
