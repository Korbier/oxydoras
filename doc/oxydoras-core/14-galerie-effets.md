# 14. Galerie d'effets

[Sommaire](README.md) · Précédent : [Modèles 3D](13-modeles.md)

Les effets fournis avec le moteur, en images. La page [Effets](09-effets.md) explique ce qu'est un effet, dans quel ordre les mettre et comment écrire le tien. Elle détaille aussi le tone mapping, les contours, la vieille photo, l'écran cathodique et le pixel art, absents d'ici.

Pour les voir bouger, avec une case à cocher par effet :

```sh
cargo run -p oxydoras-example --example 1029_effects
```

La même scène partout, ici sans aucun effet :

![Un village au crépuscule, avec des lampadaires et un soleil bas](images/effets/sans-effet.jpg)

## Les ajouter

La colonne « Lui donner » des tableaux dit comment appeler chaque effet.

| Lui donner | Appel | Pourquoi |
| --- | --- | --- |
| L'image | `graph.add_pass(FullScreenPass::fxaa(context, source, target)?)?` | Il ne lit que des couleurs |
| L'image et la profondeur | `graph.add_pass(FullScreenPass::depth_of_field(context, source, depth, target)?)?` | Il a besoin des distances |
| Le graphe | `FullScreenPass::add_bloom(context, graph, source, target)?` | Il ajoute lui-même plusieurs passes. Son nom commence par `add_` |

La profondeur du moteur, `graph.depth()`, ne se lit pas : crée la tienne et donne-la aussi à la passe de la scène.

```rust
use oxydoras_core::error::GameError;
use oxydoras_core::glam::Vec3;
use oxydoras_core::rendering::graph::{GraphImage, RenderGraph};
use oxydoras_core::rendering::passes::FullScreenPass;
use oxydoras_core::rendering::{HDR_FORMAT, RenderContext};
use oxydoras_ext_vulkan::toolkit::vk::VkFormat;

/// Un village dans la brume du soir. La passe du jeu a déjà dessiné dans `scene`, en HDR, et dans `depth`, créée avec
/// `graph.create_image("profondeur lisible", context.depth_format)`.
fn add_effects(context: &RenderContext, graph: &mut RenderGraph, scene: GraphImage, depth: GraphImage) -> Result<(), GameError> {
    let window = graph.window();
    let [misty, glowing] = ["brume", "lumières"].map(|name| graph.create_image(name, HDR_FORMAT));
    let displayable = graph.create_image("image affichable", VkFormat::VK_FORMAT_R8G8B8A8_SRGB);

    let fog_color = Vec3::new(0.2, 0.13, 0.2);
    graph.add_pass(FullScreenPass::fog(context, scene, depth, misty, fog_color, 30.0)?)?;
    FullScreenPass::add_bloom(context, graph, misty, glowing)?;
    graph.add_pass(FullScreenPass::tone_mapping(context, glowing, displayable)?)?;
    graph.add_pass(FullScreenPass::fxaa(context, displayable, window)?)?;
    Ok(())
}
```

Pour en couper un, mets le nom de sa passe dans `SceneView::disabled_passes`. Un effet en plusieurs passes leur donne à toutes le même nom : voir [Couper une passe](08-render-graph.md#couper-une-passe).

### Combien ça coûte

Le temps dépend de la fenêtre et du nombre de lectures par pixel. Les plus lourds sont sans doute la peinture à l'huile et la profondeur de champ, avec une centaine de lectures chacune. Aucun n'a encore été mesuré : ces images ont été dessinées sans carte graphique. L'exemple `1029_effects` affiche le temps de chaque effet sur ta machine, à droite de sa case.

## Lumière et distance

Avant le tone mapping, sur la scène en `HDR_FORMAT` : la lumière y a encore sa vraie force.

| Effet | Créer | Nom de la passe | Lui donner |
| --- | --- | --- | --- |
| [Occlusion ambiante](#occlusion-ambiante) | `FullScreenPass::add_ambient_occlusion` | `occlusion ambiante` | Le graphe et la profondeur |
| [Contours des objets](#contours-des-objets) | `FullScreenPass::object_outline` | `contours des objets` | L'image et la profondeur |
| [Brouillard](#brouillard) | `FullScreenPass::fog` | `brouillard` | L'image, la profondeur, une couleur et une distance |
| [Profondeur de champ](#profondeur-de-champ) | `FullScreenPass::depth_of_field` | `profondeur de champ` | L'image et la profondeur |
| [Flou de mouvement](#flou-de-mouvement) | `FullScreenPass::motion_blur` | `flou de mouvement` | L'image et la profondeur |
| [Rayons de lumière](#rayons-de-lumière) | `FullScreenPass::add_light_rays` | `rayons de lumière` | Le graphe |
| [Bloom](#bloom) | `FullScreenPass::add_bloom` | `bloom` | Le graphe |
| [Reflets d'objectif](#reflets-dobjectif) | `FullScreenPass::add_lens_flare` | `reflets d'objectif` | Le graphe |

### Occlusion ambiante

![Occlusion ambiante](images/effets/ambient-occlusion.jpg)

Les creux et les coins s'assombrissent, et les objets ont l'air posés sur le sol. La première passe retrouve en 3D la place de chaque pixel grâce à la profondeur, puis regarde 16 points autour : plus il y en a au-dessus de la surface, moins la lumière ambiante y entre. La seconde lisse le résultat et assombrit l'image. Elle assombrit toute la lumière, pas seulement l'ambiante, car elle ne reçoit que l'image finie.

Shader : [`ambient_occlusion.frag`](../../oxydoras-core/src/rendering/passes/shaders/ambient_occlusion.frag).

### Contours des objets

![Contours des objets](images/effets/object-outline.jpg)

Un trait là où la distance change d'un coup. Contrairement aux [contours](09-effets.md#contours), qui suivent la lumière, il ignore les textures et les reflets. Sur une surface plate, même vue de biais, la profondeur avance d'un pas régulier : chaque point est la moyenne de ses voisins, et rien n'est tracé. Deux objets qui se touchent ne sont pas séparés.

Shader : [`object_outline.frag`](../../oxydoras-core/src/rendering/passes/shaders/object_outline.frag).

### Brouillard

![Brouillard](images/effets/fog.jpg)

Mélange l'image à une couleur, d'après la distance : `1 - exp(-(d / distance)²)`. À `distance` mètres, il cache presque les deux tiers de la lumière. Le ciel est au plus loin, donc tout à fait caché : donne au brouillard la couleur du fond.

Shader : [`fog.frag`](../../oxydoras-core/src/rendering/passes/shaders/fog.frag).

### Profondeur de champ

![Profondeur de champ](images/effets/depth-of-field.jpg)

Net à la distance de ce qui est au milieu de l'écran, flou devant et derrière, comme un appareil photo automatique. Chaque pixel fait la moyenne de 48 points placés en spirale sur un disque. Un point ne compte que si son propre flou est assez large pour arriver jusque-là : un fond flou ne bave donc pas sur un objet net.

Shader : [`depth_of_field.frag`](../../oxydoras-core/src/rendering/passes/shaders/depth_of_field.frag).

### Flou de mouvement

![Flou de mouvement](images/effets/motion-blur.jpg)

Étire l'image quand la caméra bouge. La passe garde la matrice de la frame précédente : avec la profondeur, elle retrouve où était chaque point, et fait la moyenne de 16 lectures le long du chemin. Elle ne connaît que la caméra : un objet qui bouge devant une caméra immobile reste net.

Shader : [`motion_blur.frag`](../../oxydoras-core/src/rendering/passes/shaders/motion_blur.frag).

### Rayons de lumière

![Rayons de lumière](images/effets/light-rays.jpg)

Les rayons du soleil, quand quelque chose passe devant. Chaque pixel regarde vers le soleil en 48 étapes et additionne la lumière trouvée : un objet sur le chemin en cache une partie. Le soleil est la première lumière directionnelle de la scène. Il faut aussi le **voir** : un objet très lumineux à sa place, ou un ciel plus clair que 0,8.

Shader : [`light_rays.frag`](../../oxydoras-core/src/rendering/passes/shaders/light_rays.frag).

### Bloom

![Bloom](images/effets/bloom.jpg)

Ce qui brille déborde autour, comme un néon la nuit. En six passes : garder ce qui dépasse 1, le flouter dans une image quatre fois moins large et moins haute que la fenêtre, le flouter encore dans une image huit fois moins large, puis ajouter les deux halos. Pour faire briller un objet, donne à son matériau un `emissive` au-dessus de 1.

Shader : [`bloom.frag`](../../oxydoras-core/src/rendering/passes/shaders/bloom.frag).

### Reflets d'objectif

![Reflets d'objectif](images/effets/lens-flare.jpg)

Une lumière vive rebondit entre les lentilles. Le shader copie ce qui dépasse 2 à cinq endroits de la ligne qui passe par la lumière et par le centre, avec des tailles et des teintes différentes, puis ajoute un anneau.

Shader : [`lens_flare.frag`](../../oxydoras-core/src/rendering/passes/shaders/lens_flare.frag).

## Objectif

Après le tone mapping, comme tous ceux qui suivent.

| Effet | Créer | Nom de la passe | Lui donner |
| --- | --- | --- | --- |
| [Anticrénelage](#anticrénelage) | `FullScreenPass::fxaa` | `anticrénelage` | L'image |
| [Netteté](#netteté) | `FullScreenPass::sharpen` | `netteté` | L'image |
| [Flou](#flou) | `FullScreenPass::add_blur` | `flou` | Le graphe |
| [Flou de vitesse](#flou-de-vitesse) | `FullScreenPass::radial_blur` | `flou de vitesse` | L'image |
| [Maquette](#maquette) | `FullScreenPass::tilt_shift` | `maquette` | L'image |
| [Grand angle](#grand-angle) | `FullScreenPass::fisheye` | `grand angle` | L'image |
| [Aberration chromatique](#aberration-chromatique) | `FullScreenPass::chromatic_aberration` | `aberration chromatique` | L'image |
| [Vignette](#vignette) | `FullScreenPass::vignette` | `vignette` | L'image |
| [Grain de pellicule](#grain-de-pellicule) | `FullScreenPass::film_grain` | `grain de pellicule` | L'image |

### Anticrénelage

![Anticrénelage](images/effets/fxaa.jpg)

Adoucit les bords en escalier (*FXAA*). Il compare la lumière des quatre coins du pixel. S'il y a un bord, il en trouve le sens et floute dans sa longueur seulement. À mettre juste après le tone mapping. Rapide, mais un fil plus fin qu'un pixel reste en pointillés.

Shader : [`fxaa.frag`](../../oxydoras-core/src/rendering/passes/shaders/fxaa.frag).

### Netteté

![Netteté](images/effets/sharpen.jpg)

Compare chaque pixel à la moyenne de ses quatre voisins, et augmente la différence. À mettre après l'anticrénelage, qui adoucit un peu.

Shader : [`sharpen.frag`](../../oxydoras-core/src/rendering/passes/shaders/sharpen.frag).

### Flou

![Flou](images/effets/blur.jpg)

Un flou sur toute l'image, par exemple derrière un menu. Horizontal, puis vertical : 26 lectures par pixel donnent le même résultat que 169 d'un seul coup. Marche aussi avant le tone mapping.

Shader : [`gaussian.frag`](../../oxydoras-core/src/rendering/passes/shaders/gaussian.frag).

### Flou de vitesse

![Flou de vitesse](images/effets/radial-blur.jpg)

L'image s'étire vers les bords, comme quand on accélère : 24 lectures sur la ligne qui mène au centre.

Shader : [`radial_blur.frag`](../../oxydoras-core/src/rendering/passes/shaders/radial_blur.frag).

### Maquette

![Maquette](images/effets/tilt-shift.jpg)

Net sur une bande au milieu, flou au-dessus et au-dessous, avec des couleurs vives : l'œil croit voir une maquette de près. Surtout réussi vu d'en haut.

Shader : [`tilt_shift.frag`](../../oxydoras-core/src/rendering/passes/shaders/tilt_shift.frag).

### Grand angle

![Grand angle](images/effets/fisheye.jpg)

Un objectif *fisheye* : le milieu gonfle, et les lignes droites se courbent. Plus on s'éloigne du centre, plus on lit loin.

Shader : [`fisheye.frag`](../../oxydoras-core/src/rendering/passes/shaders/fisheye.frag).

### Aberration chromatique

![Aberration chromatique](images/effets/chromatic-aberration.jpg)

Une lentille bon marché ne dévie pas toutes les couleurs autant. Neuf lectures, du rouge au bleu, donnent une frange en arc-en-ciel, de plus en plus large vers les bords.

Shader : [`chromatic_aberration.frag`](../../oxydoras-core/src/rendering/passes/shaders/chromatic_aberration.frag).

### Vignette

![Vignette](images/effets/vignette.jpg)

Des coins plus sombres, qui ramènent le regard au milieu.

Shader : [`vignette.frag`](../../oxydoras-core/src/rendering/passes/shaders/vignette.frag).

### Grain de pellicule

![Grain de pellicule](images/effets/film-grain.jpg)

Un hasard différent pour chaque pixel, 24 fois par seconde. Surtout dans les tons moyens, comme sur une vraie pellicule.

Animé. Shader : [`film_grain.frag`](../../oxydoras-core/src/rendering/passes/shaders/film_grain.frag).

## Entre la caméra et la scène

| Effet | Créer | Nom de la passe | Lui donner |
| --- | --- | --- | --- |
| [Sous l'eau](#sous-leau) | `FullScreenPass::underwater` | `sous l'eau` | L'image |
| [Pluie sur la vitre](#pluie-sur-la-vitre) | `FullScreenPass::rain` | `pluie sur la vitre` | L'image |
| [Kaléidoscope](#kaléidoscope) | `FullScreenPass::kaleidoscope` | `kaléidoscope` | L'image |

### Sous l'eau

![Sous l'eau](images/effets/underwater.jpg)

Deux vagues déplacent la lecture, l'eau retire surtout le rouge, et les reflets de la surface apparaissent là où deux hasards doux se croisent.

Animé. Shader : [`underwater.frag`](../../oxydoras-core/src/rendering/passes/shaders/underwater.frag).

### Pluie sur la vitre

![Pluie sur la vitre](images/effets/rain.jpg)

Deux couches de gouttes, chacune dans sa case d'une grille qui descend. Une goutte est une petite lentille : elle montre l'image à l'envers, et nettoie la buée derrière elle.

Animé. Shader : [`rain.frag`](../../oxydoras-core/src/rendering/passes/shaders/rain.frag).

### Kaléidoscope

![Kaléidoscope](images/effets/kaleidoscope.jpg)

L'angle autour du centre est replié en six parts, chacune pliée en deux comme dans un miroir.

Shader : [`kaleidoscope.frag`](../../oxydoras-core/src/rendering/passes/shaders/kaleidoscope.frag).

## Dessin

| Effet | Créer | Nom de la passe | Lui donner |
| --- | --- | --- | --- |
| [Bande dessinée](#bande-dessinée) | `FullScreenPass::comic` | `bande dessinée` | L'image |
| [Peinture à l'huile](#peinture-à-lhuile) | `FullScreenPass::oil_painting` | `peinture à l'huile` | L'image |
| [Vitrail](#vitrail) | `FullScreenPass::stained_glass` | `vitrail` | L'image |
| [Crayon](#crayon) | `FullScreenPass::pencil` | `crayon` | L'image |
| [Trame d'imprimerie](#trame-dimprimerie) | `FullScreenPass::halftone` | `trame d'imprimerie` | L'image |
| [Relief](#relief) | `FullScreenPass::emboss` | `relief` | L'image |
| [Néon](#néon) | `FullScreenPass::neon` | `néon` | L'image |

### Bande dessinée

![Bande dessinée](images/effets/comic.jpg)

Quatre paliers de lumière au lieu d'un dégradé, des couleurs plus vives, et un trait noir sur les bords.

Shader : [`comic.frag`](../../oxydoras-core/src/rendering/passes/shaders/comic.frag).

### Peinture à l'huile

![Peinture à l'huile](images/effets/oil-painting.jpg)

Le filtre de Kuwahara : autour de chaque pixel, regarder quatre carrés et garder la couleur moyenne du plus uni. Les détails fondent, les bords restent nets. Un des plus coûteux : 100 lectures par pixel.

Shader : [`oil_painting.frag`](../../oxydoras-core/src/rendering/passes/shaders/oil_painting.frag).

### Vitrail

![Vitrail](images/effets/stained-glass.jpg)

Un point au hasard dans chaque case d'une grille. Chaque pixel prend la couleur de l'image au point le plus proche, et le plomb suit la ligne à égale distance de deux points : un diagramme de Voronoï.

Shader : [`stained_glass.frag`](../../oxydoras-core/src/rendering/passes/shaders/stained_glass.frag).

### Crayon

![Crayon](images/effets/pencil.jpg)

Des traits parallèles un peu tremblés. Plus c'est sombre, plus il y a de couches, chacune dans un autre sens. Le contour des objets est appuyé.

Shader : [`pencil.frag`](../../oxydoras-core/src/rendering/passes/shaders/pencil.frag).

### Trame d'imprimerie

![Trame d'imprimerie](images/effets/halftone.jpg)

Les points d'encre d'un journal en couleurs : cyan, magenta, jaune et noir, chacun dans une trame tournée d'un angle différent. Plus il faut d'encre, plus le point est gros.

Shader : [`halftone.frag`](../../oxydoras-core/src/rendering/passes/shaders/halftone.frag).

### Relief

![Relief](images/effets/emboss.jpg)

Une plaque gravée : clair d'un côté de chaque bord, sombre de l'autre.

Shader : [`emboss.frag`](../../oxydoras-core/src/rendering/passes/shaders/emboss.frag).

### Néon

![Néon](images/effets/neon.jpg)

Seulement les bords, avec la teinte de l'objet poussée à fond, et une lueur mesurée de plus loin.

Shader : [`neon.frag`](../../oxydoras-core/src/rendering/passes/shaders/neon.frag).

## Couleurs

| Effet | Créer | Nom de la passe | Lui donner |
| --- | --- | --- | --- |
| [Cinéma](#cinéma) | `FullScreenPass::cinema` | `cinéma` | L'image |
| [Noir et blanc](#noir-et-blanc) | `FullScreenPass::black_and_white` | `noir et blanc` | L'image |
| [Négatif](#négatif) | `FullScreenPass::negative` | `négatif` | L'image |
| [Vision nocturne](#vision-nocturne) | `FullScreenPass::night_vision` | `vision nocturne` | L'image |
| [Vision thermique](#vision-thermique) | `FullScreenPass::thermal_vision` | `vision thermique` | L'image |

### Cinéma

![Cinéma](images/effets/cinema.jpg)

Des ombres bleutées, des lumières orangées, plus de contraste, et les bandes noires d'un film.

Shader : [`cinema.frag`](../../oxydoras-core/src/rendering/passes/shaders/cinema.frag).

### Noir et blanc

![Noir et blanc](images/effets/black-and-white.jpg)

La luminosité seule, un peu plus contrastée.

Shader : [`black_and_white.frag`](../../oxydoras-core/src/rendering/passes/shaders/black_and_white.frag).

### Négatif

![Négatif](images/effets/negative.jpg)

1 moins la couleur, calculé avec des valeurs régulières pour l'œil.

Shader : [`negative.frag`](../../oxydoras-core/src/rendering/passes/shaders/negative.frag).

### Vision nocturne

![Vision nocturne](images/effets/night-vision.jpg)

La lumière est très amplifiée, en vert, avec du bruit et le bord rond des jumelles. Faite pour une scène sombre.

Animé. Shader : [`night_vision.frag`](../../oxydoras-core/src/rendering/passes/shaders/night_vision.frag).

### Vision thermique

![Vision thermique](images/effets/thermal-vision.jpg)

Du violet au blanc. Le moteur ne connaît pas la chaleur des objets : les plus clairs et les plus rouges ont l'air chauds.

Shader : [`thermal_vision.frag`](../../oxydoras-core/src/rendering/passes/shaders/thermal_vision.frag).

## Écrans

À mettre en dernier, juste avant l'interface : ils montrent une image déjà finie.

| Effet | Créer | Nom de la passe | Lui donner |
| --- | --- | --- | --- |
| [Console de poche](#console-de-poche) | `FullScreenPass::game_boy` | `console de poche` | L'image |
| [Un bit](#un-bit) | `FullScreenPass::one_bit` | `un bit` | L'image |
| [Texte](#texte) | `FullScreenPass::ascii` | `texte` | L'image |
| [Mur de lampes](#mur-de-lampes) | `FullScreenPass::led_wall` | `mur de lampes` | L'image |
| [Panne](#panne) | `FullScreenPass::glitch` | `panne` | L'image |
| [Cassette vidéo](#cassette-vidéo) | `FullScreenPass::vhs` | `cassette vidéo` | L'image |

### Console de poche

![Console de poche](images/effets/game-boy.jpg)

144 pixels de haut et quatre verts, avec une trame de 2 sur 2 et une ligne claire entre les pixels.

Shader : [`game_boy.frag`](../../oxydoras-core/src/rendering/passes/shaders/game_boy.frag).

### Un bit

![Un bit](images/effets/one-bit.jpg)

Deux couleurs en tout. Une trame de points imite les autres, et un trait clair entoure les objets sombres.

Shader : [`one_bit.frag`](../../oxydoras-core/src/rendering/passes/shaders/one_bit.frag).

### Texte

![Texte](images/effets/ascii.jpg)

72 lignes de signes, du plus vide au plus plein : « . », « : », « * », « o », « & », « @ », « # ». Chaque signe est un nombre dont 25 bits disent quels points allumer.

Shader : [`ascii.frag`](../../oxydoras-core/src/rendering/passes/shaders/ascii.frag).

### Mur de lampes

![Mur de lampes](images/effets/led-wall.jpg)

Une lampe ronde par case, de la couleur moyenne de l'image à cet endroit.

Shader : [`led_wall.frag`](../../oxydoras-core/src/rendering/passes/shaders/led_wall.frag).

### Panne

![Panne](images/effets/glitch.jpg)

Une vidéo mal reçue : des bandes glissent, des blocs lisent ailleurs, le rouge et le bleu se décollent. Un nouveau tirage 12 fois par seconde, avec des moments de calme.

Animé. Shader : [`glitch.frag`](../../oxydoras-core/src/rendering/passes/shaders/glitch.frag).

### Cassette vidéo

![Cassette vidéo](images/effets/vhs.jpg)

La lumière reste nette, mais les couleurs bavent vers la droite. S'y ajoutent du bruit, des lignes qui tremblent, et une bande abîmée qui traverse l'image.

Animé. Shader : [`vhs.frag`](../../oxydoras-core/src/rendering/passes/shaders/vhs.frag).

## Ce qui n'y est pas

| Effet | Ce qu'il lui manque |
| --- | --- |
| Anticrénelage dans le temps (*TAA*) | Relire l'image de la frame précédente, et connaître le mouvement de chaque objet |
| Reflets dans le sol (*SSR*) | Les normales et la rugosité de chaque pixel, que la passe de la scène n'écrit pas |
| Exposition automatique, comme un œil qui s'habitue | La lumière moyenne des frames précédentes |
| Ombres | Dessiner la scène depuis la lumière : ce n'est pas un effet d'image |

## Voir aussi

- L'exemple [`1029_effects`](../../oxydoras-example/examples/1029_effects/main.rs). Sa liste, dans [`effects.rs`](../../oxydoras-example/examples/1029_effects/effects.rs), a une ligne par effet, à recopier.
- Le test [`037_effects.rs`](../../oxydoras-core/tests/037_effects.rs).
- Ce que les shaders partagent : [`common.glsl`](../../oxydoras-core/src/rendering/passes/shaders/common.glsl) et [`depth.glsl`](../../oxydoras-core/src/rendering/passes/shaders/depth.glsl).
