# 09. Effets

[Sommaire](README.md) · Précédent : [Render graph](08-render-graph.md) · Suivant : [Outils de débogage](10-debogage.md)

Un effet reprend une image déjà dessinée et en calcule une autre. Il ne connaît ni les objets ni les lampes, seulement des pixels. Il marche donc avec n'importe quelle scène.

## Les effets disponibles

| Effet | Créer | Nom de la passe | Ce qu'il fait | Réglages |
| --- | --- | --- | --- | --- |
| [Tone mapping](#tone-mapping) | `FullScreenPass::tone_mapping` | `tone mapping` | Ramène les fortes lumières à ce qu'un écran affiche | Courbe et exposition, à chaque frame |
| [Contours](#contours) | `FullScreenPass::outline` | `contours` | Un trait noir autour des objets | Aucun |
| [Vieille photo](#vieille-photo) | `FullScreenPass::old_photo` | `vieille photo` | Des bruns, et des coins sombres | Aucun |
| [Écran cathodique](#écran-cathodique) | `FullScreenPass::crt` | `écran cathodique` | Un écran bombé, avec des lignes et des bords sombres | Aucun |
| [Pixel art](#pixel-art) | `FullScreenPass::pixel_art` | `pixel art` | De gros pixels, 512 couleurs et une trame de points | Aucun |
| [38 autres](14-galerie-effets.md) | `add_bloom`, `fxaa`, `fog`… | Dans la galerie | Du bloom à la cassette vidéo, en images | Aucun, sauf le brouillard |
| [Le tien](#écrire-ton-effet) | `FullScreenPass::new` | Au choix | Ce que calcule ton shader | Aucun |

Le nom de la passe sert à la [couper](08-render-graph.md#couper-une-passe), et à la retrouver dans les [mesures de temps](10-debogage.md#les-mesures-de-temps).

L'interface de débogage est elle aussi une passe, mais elle dessine par-dessus l'image au lieu de la transformer : voir [`GuiPass`](10-debogage.md#guipass).

La galerie dit aussi [ce qui manque encore](14-galerie-effets.md#ce-qui-ny-est-pas), comme les ombres.

## Les ajouter

Une image entre chaque effet, et la fenêtre à la fin :

```rust
use oxydoras_core::error::GameError;
use oxydoras_core::rendering::RenderContext;
use oxydoras_core::rendering::graph::{GraphImage, RenderGraph};
use oxydoras_core::rendering::passes::FullScreenPass;
use oxydoras_ext_vulkan::toolkit::vk::VkFormat;

/// `scene` a été créée avec `HDR_FORMAT`, et la passe du jeu y a déjà dessiné.
fn add_effects(context: &RenderContext, graph: &mut RenderGraph, scene: GraphImage) -> Result<(), GameError> {
    let window = graph.window();
    let displayable = graph.create_image("image affichable", VkFormat::VK_FORMAT_R8G8B8A8_SRGB);
    let drawing = graph.create_image("dessin", VkFormat::VK_FORMAT_R8G8B8A8_SRGB);

    graph.add_pass(FullScreenPass::tone_mapping(context, scene, displayable)?)?;
    graph.add_pass(FullScreenPass::outline(context, displayable, drawing)?)?;
    graph.add_pass(FullScreenPass::old_photo(context, drawing, window)?)?;
    Ok(())
}
```

**L'ordre compte :**

1. la scène, en HDR ;
2. les effets de [lumière et de distance](14-galerie-effets.md#lumière-et-distance), comme le brouillard ou le bloom ;
3. le **tone mapping** ;
4. l'[anticrénelage](14-galerie-effets.md#anticrénelage), puis les effets d'image, comme les contours, la vieille photo ou le pixel art, puis l'écran cathodique s'il y en a un. Leurs seuils sont prévus pour des couleurs entre 0 et 1 : avant le tone mapping, une forte lumière se couvre de taches noires ;
5. l'interface, en dernier, pour qu'aucun effet ne la déforme.

Sans HDR, enlève le tone mapping et dessine la scène dans une image en `VK_FORMAT_R8G8B8A8_SRGB`.

## Comment marche un effet

Tous reposent sur `FullScreenPass`, et sur la même astuce : dessiner **un seul triangle qui couvre tout l'écran**. Le GPU appelle alors le fragment shader une fois par pixel, et c'est lui qui fait tout le travail.

```mermaid
flowchart LR
    source["image lue<br/>source"] --> fragment
    triangle["un triangle deux fois<br/>plus grand que l'écran"] --> fragment["fragment shader<br/>1 appel par pixel"]
    fragment --> target["image écrite<br/>target"]
```

**Pourquoi un triangle et pas un carré ?** Un carré est fait de deux triangles. Le long de la diagonale, le GPU calcule certains pixels deux fois. Avec un seul triangle, ce qui dépasse de l'écran n'est simplement pas dessiné.

Ses trois sommets sont calculés dans [`full_screen.vert`](../../oxydoras-core/src/rendering/passes/shaders/full_screen.vert), sans vertex buffer. Il donne `place` au fragment shader : (0, 0) en haut à gauche, (1, 1) en bas à droite.

**Lire l'image.** Le shader lit `source` comme une texture. Entre deux pixels, il reçoit leur mélange. Hors de l'image, il reçoit le pixel du bord.

**Ce que cela coûte.** Le temps dépend du nombre de pixels de la fenêtre, pas du nombre d'objets. Chaque image intermédiaire prend aussi de la mémoire : en 1920 × 1080, 8 Mo en couleurs ordinaires et 16 Mo en HDR.

## Tone mapping

### Pourquoi le HDR

Une lampe peut être mille fois plus lumineuse que le mur qu'elle éclaire, mais un écran ne va que du noir au blanc, de 0 à 1. Dessinée directement dans la fenêtre, toute lumière au-dessus de 1 est coupée : le mur devient une tache blanche, et les couleurs vives changent de teinte, car chaque composante est coupée à part.

Le rendu **HDR** (*high dynamic range*) règle cela en deux temps :

1. la scène se dessine dans une image en `HDR_FORMAT`, qui garde les valeurs bien au-delà de 1 ;
2. le **tone mapping** ramène le tout entre 0 et 1, en comprimant les fortes lumières au lieu de les couper.

La même scène, avec quatre lampes de plus en plus fortes :

| Sans tone mapping | `Neutral` |
| --- | --- |
| ![Le mur de droite est une tache blanche](images/no-tone-mapping.png) | ![Le mur garde ses nuances, et les boules leurs couleurs](images/tone-neutral.png) |
| **`Aces`** | **`Reinhard`** |
| ![Contrastée, avec un orange qui tire vers le jaune](images/tone-aces.png) | ![Du détail partout, mais une image plus grise](images/tone-reinhard.png) |

### Le régler

Dans la `SceneView`, donc depuis le jeu, à chaque frame si tu veux :

```rust
use oxydoras_core::scene::{SceneView, ToneCurve, ToneMapping};

/// Dans `GameState::build_view`.
fn set_tone_mapping(view: &mut SceneView, is_in_cave: bool) {
    // Dans une grotte, deux fois plus de lumière, comme un œil qui s'habitue.
    let exposure = if is_in_cave { 1.0 } else { 0.0 };
    view.tone_mapping = ToneMapping { curve: ToneCurve::Neutral, exposure };
}
```

- **`exposure`** se compte comme sur un appareil photo : +1 double la lumière, -1 la divise par deux.
- **`curve`** choisit la courbe. `Neutral` si le jeu ne dit rien.

### Les étapes

Pour chaque pixel, dans [`tone_mapping.frag`](../../oxydoras-core/src/rendering/passes/shaders/tone_mapping.frag) :

1. **lire la lumière** du pixel exact, sans mélange avec ses voisins : une lampe très forte déborderait sur eux ;
2. **la limiter** à 65 504, le maximum d'une image HDR. Une valeur infinie donnerait un pixel noir ;
3. **la multiplier** par 2 puissance `exposure` ;
4. **appliquer la courbe**.

Les deux réglages arrivent au shader par des *push constants*, de petites valeurs jointes aux commandes, sans buffer.

### Les trois courbes

Ce que devient chaque lumière, en valeurs linéaires, avec une exposition de 0 :

| Lumière | `Reinhard` | `Aces` | `Neutral` |
| --- | --- | --- | --- |
| Gris, 0,5 | 0,33 | 0,62 | 0,46 |
| Blanc, 1 | 0,50 | 0,80 | 0,87 |
| Très forte, 5 | 0,83 | 0,98 | 0,99 |
| Orange vif, (2 ; 0,5 ; 0,05) | (0,67 ; 0,33 ; 0,05) | (0,91 ; 0,62 ; 0,04) | (0,96 ; 0,33 ; 0,13) |

**`Reinhard`** calcule `c / (1 + c)`. Plus la lumière est forte, plus elle est comprimée, sans jamais atteindre 1. Tout garde du détail, mais même un gris moyen s'assombrit : l'image paraît un peu délavée. La plus simple à comprendre.

**`Aces`** imite la réponse d'un film de cinéma : des noirs plus denses, des lumières qui montent vite. Le moteur utilise l'approximation de Krzysztof Narkowicz, un simple quotient de deux polynômes. Comme elle traite le rouge, le vert et le bleu à part, les teintes vives se décalent : l'orange du tableau a presque deux fois plus de vert qu'avec `Neutral`, et tire vers le jaune.

**`Neutral`** est la courbe [PBR Neutral](https://github.com/KhronosGroup/ToneMapping) de Khronos, pensée pour que les matériaux gardent leurs couleurs :

1. elle retire un léger voile, 0,04 au plus, que les reflets ajoutent à tous les matériaux. C'est pourquoi les tons très sombres s'assombrissent ;
2. si la composante la plus forte est alors sous 0,76, elle ne touche plus à rien ;
3. au-dessus, elle comprime les trois composantes **ensemble**, donc la teinte reste la même ;
4. une lumière très forte glisse peu à peu vers le blanc.

| Tu veux | Courbe |
| --- | --- |
| Des couleurs fidèles à celles de tes matériaux | `Neutral` |
| Une image contrastée, de cinéma | `Aces` |
| Comprendre, ou garder du détail partout | `Reinhard` |

L'exemple `1011_hdr` passe de l'une à l'autre avec Espace. Dans `1012_debug_gui`, un panneau règle le tout.

## Contours

| Avant | Après |
| --- | --- |
| ![Un village en couleurs](images/village.png) | ![Le même village, avec un trait noir autour des objets](images/outline.png) |

Un trait noir, comme dans une bande dessinée. Le shader ne sait pas où sont les objets : il cherche les endroits où **la luminosité change d'un coup** entre deux pixels voisins.

Pour chaque pixel, dans [`outline.frag`](../../oxydoras-core/src/rendering/passes/shaders/outline.frag) :

1. **mesurer la luminosité** des quatre voisins : gauche, droite, haut, bas. L'œil voit mieux le vert que le rouge, et bien mieux que le bleu, d'où les poids 0,7, 0,2 et 0,1 ;
2. **soustraire** les voisins opposés : droite moins gauche, bas moins haut. Au milieu d'une surface unie, les deux différences sont nulles ;
3. **réunir** les deux en une longueur. Un bord compte ainsi quel que soit son sens ;
4. **en faire un trait** : rien sous 0,03, noir au-dessus de 0,1, et un dégradé entre les deux, pour éviter un bord trop dur ;
5. **assombrir** la couleur d'origine d'autant.

À savoir :

- **Deux objets aussi clairs l'un que l'autre ne sont pas séparés**, même de couleurs différentes.
- **Les bords dans une texture reçoivent aussi un trait.** Les joints d'un mur de briques, par exemple.
- Une scène sombre a peu de contours : les différences de lumière y sont petites.
- Le trait fait environ deux pixels, quelle que soit la taille de la fenêtre.

Pour des contours qui suivent vraiment les objets, il faudrait comparer la profondeur au lieu de la luminosité. C'est possible avec [ton propre effet](#lire-la-profondeur).

## Vieille photo

| Avant | Après |
| --- | --- |
| ![Un village en couleurs](images/village.png) | ![Le même village en bruns, plus sombre dans les coins](images/old-photo.png) |

Pour chaque pixel, dans [`old_photo.frag`](../../oxydoras-core/src/rendering/passes/shaders/old_photo.frag) :

1. **passer en gris**, avec les mêmes poids que les contours ;
2. **teinter en brun**, en multipliant ce gris par (1,3 ; 1,0 ; 0,7) : plus de rouge, moins de bleu ;
3. **assombrir les bords** selon la distance au centre. Rien jusqu'à 0,4, puis de plus en plus : environ 12 % au milieu d'un bord, et 70 % dans un coin.

La distance se mesure en fractions de l'image. Dans une fenêtre large, la zone claire est donc un ovale. Les blancs les plus vifs dépassent 1 dans le rouge et sont coupés, ce qui les rend un peu plus jaunes.

## Écran cathodique

| Avant | Après |
| --- | --- |
| ![Un village en couleurs](images/village.png) | ![Le même village sur un écran bombé, avec des lignes horizontales et des coins noirs](images/crt.png) |

Un tube cathodique dessine l'image ligne par ligne, avec trois faisceaux d'électrons, un par couleur, derrière un verre bombé. Le shader imite ces défauts un par un.

Pour chaque pixel, dans [`crt.frag`](../../oxydoras-core/src/rendering/passes/shaders/crt.frag) :

1. **bomber le verre** : au lieu de lire l'image à sa place, le pixel la lit un peu plus loin du centre. L'écart grandit avec le carré de la distance, si bien que les bords droits deviennent des arcs ;
2. **décaler le rouge et le bleu**, chacun d'un côté du vert, de plus en plus en s'éloignant du centre. Trois lectures au lieu d'une : c'est ce qui donne les franges colorées au bord des maisons ;
3. **tracer les lignes** avec un cosinus : clair au milieu d'une ligne, sombre entre deux. Une couleur vive déborde sur l'espace sombre, qui s'y voit donc moins. L'image est ensuite éclaircie de 25 %, pour rendre une partie de la lumière perdue ;
4. **assombrir les bords**, jusqu'à la moitié de la lumière ;
5. **mettre du noir hors du verre**, avec un dégradé d'un pixel pour éviter un bord en escalier.

À savoir :

- **Il y a environ 180 lignes**, quelle que soit la fenêtre : 4 pixels par ligne en 720p, 6 en 1080p. Avec des lignes d'un nombre de pixels non entier, de larges bandes apparaîtraient sur l'image. Sous 270 pixels de haut, une ligne ne ferait qu'un pixel : elles disparaissent.
- **Il vient en dernier**, juste avant l'interface. L'interface reste plate et lisible, et la souris tombe au bon endroit.
- Les coins sont perdus : n'y place rien d'important.

## Pixel art

| Avant | Après |
| --- | --- |
| ![Un village en couleurs](images/village.png) | ![Le même village en gros pixels, avec une trame de points](images/pixel-art.png) |

Une vieille console avait peu de pixels et peu de couleurs. Pour montrer une couleur qui lui manquait, elle mélangeait des points de deux couleurs voisines : c'est le **tramage** (*dithering*).

Pour chaque pixel, dans [`pixel_art.frag`](../../oxydoras-core/src/rendering/passes/shaders/pixel_art.frag) :

1. **trouver son bloc**. Il y en a environ 180 de haut, soit 4 pixels de côté en 720p et 6 en 1080p ;
2. **lire quatre points du bloc** et en faire la moyenne. Avec un seul point, un détail plus petit qu'un bloc clignoterait dès que la caméra bouge ;
3. **passer en valeurs régulières pour l'œil**, avec `pow`. Les couleurs lues sont linéaires, et l'œil distingue bien mieux les sombres : sans cette étape, presque toutes les couleurs permises seraient claires ;
4. **choisir entre deux valeurs permises**. Il y en a 8 par composante, donc 8 × 8 × 8 = 512 couleurs, comme sur la Mega Drive. Une petite grille de 4 × 4 donne à chaque bloc un seuil différent : une couleur aux trois quarts du chemin passe à la valeur du dessus dans trois blocs sur quatre. De loin, l'œil fait la moyenne et voit la bonne couleur ;
5. **revenir en linéaire**.

À savoir :

- Les objets fins, moins larges qu'un bloc, se fondent dans le décor.
- La trame est fixée à l'écran, pas aux objets : elle semble glisser sur eux quand la caméra bouge.

### Les deux ensemble

![Le village en gros pixels, sur un écran cathodique](images/crt-pixel-art.png)

La console d'abord, l'écran ensuite. Les deux shaders calculent la taille d'un bloc et d'une ligne de la même façon : chaque rangée de gros pixels a donc sa ligne.

```rust
use oxydoras_core::error::GameError;
use oxydoras_core::rendering::RenderContext;
use oxydoras_core::rendering::graph::{GraphImage, RenderGraph};
use oxydoras_core::rendering::passes::FullScreenPass;

/// `displayable` contient des couleurs entre 0 et 1 : après le tone mapping, ou sans HDR.
fn add_retro_effects(context: &RenderContext, graph: &mut RenderGraph, displayable: GraphImage) -> Result<(), GameError> {
    let pixels = graph.create_image("gros pixels", displayable.format());
    graph.add_pass(FullScreenPass::pixel_art(context, displayable, pixels)?)?;
    graph.add_pass(FullScreenPass::crt(context, pixels, graph.window())?)?;
    Ok(())
}
```

L'exemple `1028_retro_effects` coupe et remet chacun d'eux avec P et C.

## Écrire ton effet

Un fragment shader suffit. Celui-ci dessine l'image en gros pixels, comme le [pixel art](#pixel-art) mais sans toucher aux couleurs :

```glsl
#version 450

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

void main() {
    // Tous les pixels d'un même bloc de 8 lisent la couleur de son centre.
    const float block = 8.0;
    vec2 size = vec2(textureSize(source, 0));
    vec2 center = (floor(place * size / block) + 0.5) * block;
    pixel = vec4(texture(source, center / size).rgb, 1.0);
}
```

![Le village en gros pixels](images/pixels.png)

Compile-le avec l'outil du SDK Vulkan :

```sh
glslangValidator -V pixels.frag -o pixels.frag.spv
```

Puis ajoute la passe :

```rust
use std::path::Path;
use oxydoras_core::error::GameError;
use oxydoras_core::rendering::RenderContext;
use oxydoras_core::rendering::graph::{GraphImage, RenderGraph};
use oxydoras_core::rendering::passes::FullScreenPass;

const SHADER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/shaders/pixels.frag.spv");

fn add_pixels(context: &RenderContext, graph: &mut RenderGraph, source: GraphImage, target: GraphImage) -> Result<(), GameError> {
    graph.add_pass(FullScreenPass::new(context, "gros pixels", Path::new(SHADER), source, target)?)?;
    Ok(())
}
```

`CARGO_MANIFEST_DIR` donne le dossier de ton crate au moment de la compilation. Pour un jeu à distribuer, prends un chemin à côté de l'exécutable.

Ce que ton shader doit respecter :

- `source` est au set 0, binding 0, et `place` à la location 0 ;
- les couleurs lues et écrites sont **linéaires**, sans conversion à faire ;
- la distance entre deux pixels est `1.0 / vec2(textureSize(source, 0))`.

### Lire la profondeur

Une profondeur se lit comme une couleur, dans la composante rouge. Celle du moteur, `graph.depth()`, ne se lit pas : crée la tienne et donne-la à la passe de la scène.

```rust
use std::path::Path;
use oxydoras_core::error::GameError;
use oxydoras_core::rendering::RenderContext;
use oxydoras_core::rendering::graph::RenderGraph;
use oxydoras_core::rendering::passes::FullScreenPass;

fn show_depth(context: &RenderContext, graph: &mut RenderGraph) -> Result<(), GameError> {
    let depth = graph.create_image("profondeur lisible", context.depth_format);
    // ... ici, la passe du jeu, qui écrit `depth` à la place de `graph.depth()`
    graph.add_pass(FullScreenPass::new(context, "profondeur", Path::new("shaders/depth.frag.spv"), depth, graph.window())?)?;
    Ok(())
}
```

Elle vaut 1 tout près et 0 au plus loin, et baisse très vite avec la distance. Pour la voir à l'écran, éclaircis-la : `pow(texture(source, place).r, 0.3)`.

### Les limites

| Tu veux | Comment faire |
| --- | --- |
| Lire deux images, comme la couleur et la profondeur | Écrire une [passe](08-render-graph.md#écrire-une-passe), en partant de [`full_screen.rs`](../../oxydoras-core/src/rendering/passes/full_screen.rs) |
| Un réglage que le jeu change à chaque frame | `new` n'en a pas. Écrire une passe qui envoie des push constants, ou [ajouter l'effet au moteur](#ajouter-un-effet-au-moteur) |
| Lire l'image de la frame précédente | Pas encore possible : une image du graphe ne dure qu'une frame |

## Ajouter un effet au moteur

Un effet utile à plusieurs jeux a sa place dans core, à côté des autres :

1. mets son shader dans [`rendering/passes/shaders`](../../oxydoras-core/src/rendering/passes/shaders), avec le `.spv` ;
2. ajoute une fonction dans le fichier d'[`effects/`](../../oxydoras-core/src/rendering/passes/effects) qui convient. `include_bytes!` met le shader dans le programme : le jeu n'a aucun fichier à fournir ;

   ```rust,ignore
   /// L'image en gros pixels, comme un vieux jeu.
   pub fn pixels(context: &RenderContext, source: GraphImage, target: GraphImage) -> Result<Self, VkError> {
       Self::embedded(context, "gros pixels", include_bytes!("../shaders/pixels.frag.spv"), &[source], target)
   }
   ```

   Avec `&[source, depth]`, il lit aussi la profondeur, au binding 1. [`common.glsl`](../../oxydoras-core/src/rendering/passes/shaders/common.glsl) et [`depth.glsl`](../../oxydoras-core/src/rendering/passes/shaders/depth.glsl) savent mesurer une luminosité, tirer un nombre au hasard ou retrouver une distance ;

3. s'il a besoin du temps ou d'un réglage, prends `with_settings` au lieu d'`embedded`. Le shader reçoit jusqu'à 16 nombres de 32 bits, choisis à chaque frame. Pour un réglage du jeu, ajoute un champ à `SceneView`, et suis le modèle de `tone_mapping` ;
4. ajoute-le à la liste du test [`037_effects.rs`](../../oxydoras-core/tests/037_effects.rs), et à celle de l'exemple [`1029_effects`](../../oxydoras-example/examples/1029_effects/effects.rs) ;
5. décris-le dans la [galerie](14-galerie-effets.md), avec une image.

## Voir aussi

- Exemples [`1010_render_graph`](../../oxydoras-example/examples/1010_render_graph/main.rs) (contours et vieille photo), [`1028_retro_effects`](../../oxydoras-example/examples/1028_retro_effects/main.rs) (écran cathodique et pixel art), [`1011_hdr`](../../oxydoras-example/examples/1011_hdr/main.rs) (tone mapping), [`1015_pass_switches`](../../oxydoras-example/examples/1015_pass_switches/main.rs) (couper chaque effet), [`1029_effects`](../../oxydoras-example/examples/1029_effects/main.rs) (tous les effets).
- Tests [`020_render_graph.rs`](../../oxydoras-core/tests/020_render_graph.rs), [`021_tone_mapping.rs`](../../oxydoras-core/tests/021_tone_mapping.rs).
- Les images de cette page sont dessinées par le moteur, avec les scènes des exemples `1010` et `1011`.
