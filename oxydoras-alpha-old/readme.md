main.rs

SandboxState
ModelViewerState
PbrState

Forward Renderer
Deferred Renderer
Shadow Pass

## Lancement

La scène est chargée depuis `scene.toml` dans le répertoire courant par défaut. Pour en choisir une autre :

```powershell
cargo run -p oxydoras-alpha -- --scene chemin/vers/scene.toml
```

`--scene` attend un chemin relatif au répertoire courant ou un chemin absolu.

## Lecture de la grille d'un niveau

```powershell
cargo run -p oxydoras-alpha -- --level oxydoras-alpha\resources\level\level_01.toml
```

Le chargeur valide `map.size = [largeur, hauteur]` et `map.tiles` avant de
demander les ressources du niveau. Les dimensions doivent être non nulles,
le nombre de lignes et leur largeur doivent correspondre à `size`, et seuls
`.` (sol) et `#` (mur avec sol sous-jacent) sont acceptés.
Les erreurs de lecture, de syntaxe TOML et de grille sont propagées avec le
chemin du fichier.

La scène reçoit une ressource ECS `MapGrid`, accessible par
`scene.ecs_world.resource::<MapGrid>()`. Ses méthodes `width()`, `height()` et
`tile(x, z)` permettent de parcourir la grille dans le plan XZ :
le premier caractère de la première ligne est en `(0, 0)`.
Un accès hors limites renvoie `None`.

## Découpage logique en chunks

Le chargeur insère aussi la ressource ECS `MapChunks`. Son champ `data`
contient les descriptions `MapChunkComponent`, ordonnées par ligne de chunks.
Chaque description indique ses coordonnées de chunk, son origine dans la
grille et son étendue réelle, toutes dans l'ordre `[x, z]`.
Les tuiles restent exclusivement dans `MapGrid`. Chaque chunk produit une entité
ECS complète et un modèle composé d'un mesh procédural en coordonnées locales.
Le transform de l'entité place le mesh à l'origine du chunk.

Les constantes `CHUNK_SIZE`, `CELL_SIZE` et `WALL_HEIGHT` de `level_loader.rs`
fixent respectivement la taille d'un chunk à 3 cases, la taille d'une case à
1 unité et la hauteur d'un mur à 2 unités.
Les chunks de bord sont tronqués aux dimensions du niveau : une grille
20 × 20 donne 49 chunks, dont le dernier couvre 2 × 2 cases à partir de
`[18, 18]`.

Chaque case reçoit un quad de sol à `y = 0`, y compris sous les murs. Une case
`#` ajoute un dessus et les faces latérales sans mur adjacent (la limite de la
grille compte comme un bord exposé). Les faces sont orientées vers l'extérieur
et leurs UV couvrent chaque face de 0 à 1. Tous les meshes de la carte utilisent
le premier matériau de `material_resources` ; sans matériau, le chargement du
niveau échoue. Les meshes et modèles créés en mémoire sont immédiatement
disponibles côté CPU ; le renderer les charge ensuite sur le GPU.

La caméra est centrée au-dessus du niveau, regarde vers `-Y` et utilise `-Z`
comme direction « vers le haut » de l'image afin d'éviter une direction
parallèle à la vue. Sa hauteur est calculée pour cadrer la grille et ses murs.
Le niveau reçoit une lumière directionnelle blanche dirigée vers le sol, le
renderer ne produisant pas de couleur éclairée sans lumière.

La validation précède les demandes de ressources ; leurs erreurs immédiates
sont propagées. Le chargement des modèles et matériaux du fichier reste
asynchrone.

Le streaming et le déchargement des chunks ne sont pas encore implémentés.