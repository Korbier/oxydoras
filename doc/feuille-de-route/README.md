# Feuille de route du moteur

**Où on en est, et la suite : voir le [programme](programme.md).** C'est la page à jour. Il tient compte de l'ancien moteur, que ces fiches ne connaissaient pas.

Les fiches ci-dessous sont le plan de départ, écrit le 24 décembre 2026, avant la première ligne d'`oxydoras-core`. Elles disent ce qu'il fallait construire au-dessus d'`oxydoras-ext-vulkan`, dans quel ordre, et pourquoi. Presque tout est fait depuis, parfois autrement : le moteur d'aujourd'hui est décrit dans sa [documentation](../README.md), pas ici. Restent utiles les fiches [14](14-dessin-indirect.md) et [15](15-ensuite.md), qui parlent de la suite.

| Date | Commit de départ | Hypothèse |
| --- | --- | --- |
| 2026-12-24 | [`9df6f8d`](https://github.com/Korbier/oxydoras/commit/9df6f8d) | Rien n'existe en dehors de `main` |

## Sommaire

| Fiche | Ce qu'elle couvre | Dépend de |
| --- | --- | --- |
| [01. Architecture](01-architecture.md) | Les crates, les modules, les threads, les erreurs, les tests | |
| [02. Fenêtre et game loop](02-fenetre-et-game-loop.md) | winit, pas de temps fixe, ordre d'une frame | 01 |
| [03. Entrées](03-entrees.md) | Clavier, souris, actions, capture par imgui | 02 |
| [04. ECS et scène](04-ecs-et-scene.md) | bevy_ecs, hiérarchie, caméra, lumières | 02 |
| [05. Snapshot de scène](05-snapshot.md) | Séparer la simulation du rendu | 04 |
| [06. Renderer](06-renderer.md) | Frames en vol, données par frame, destruction différée, profondeur | 01 |
| [07. Ressources et matériaux](07-ressources-et-materiaux.md) | Handles, géométrie partagée, bindless, shaders | 06 |
| [08. Streaming](08-streaming.md) | Fichier vers RAM, puis RAM vers GPU par morceaux | 07 |
| [09. Chargement glTF](09-gltf.md) | Meshes, matériaux, textures, scène | 04, 07 |
| [10. Éclairage Phong](10-phong.md) | Blinn-Phong, conversion des matériaux glTF, normal maps | 07 |
| [11. Render graph](11-render-graph.md) | Passes, barrières déduites, images temporaires | 06 |
| [12. imgui](12-imgui.md) | Choix du crate, rendu, entrées, panneaux utiles | 03, 06 |
| [13. Animation](13-animation.md) | Squelettes, échantillonnage, skinning | 05, 09 |
| [14. Dessin indirect](14-dessin-indirect.md) | Un seul appel pour toute la scène, puis culling | 07 |
| [15. Ensuite](15-ensuite.md) | Outils, ombres, anti-aliasing, post-traitement, thread de rendu | tout |
| [16. Musique](16-musique.md) | Un langage inspiré de Strudel, la synthèse du son, les pistes et les paramètres en direct | |

Chaque fiche suit le même plan : le but, ce que `main` offre déjà, ce qui manque, comment faire, les pièges, et comment savoir que c'est fini.

## L'essentiel en dix lignes

1. **Un nouveau crate, `oxydoras-core`**, bâti sur toolkit. Il ne parle jamais au binding, sauf pour ses constantes et ses structures de données.
2. **La simulation ne connaît pas Vulkan, et le rendu ne connaît pas l'ECS.** Entre les deux, un snapshot : des données simples, recopiées à chaque frame.
3. **Un seul thread pour commencer**, plus un thread de chargement. Le snapshot permet d'ajouter un thread de rendu plus tard, sans tout reprendre.
4. **Le renderer reçoit un `Device` et une image où dessiner**, pas une fenêtre. Il se teste alors avec lavapipe, comme toolkit.
5. **Bindless et gros buffers partagés dès le départ.** Le dessin indirect devient une petite étape au lieu d'une réécriture.
6. **imgui tôt.** Il sert à régler et à comprendre tout ce qui vient après.
7. **Le render graph après deux ou trois passes réelles**, pas avant : on voit alors ce qu'il doit simplifier.
8. **Les mipmaps sur le CPU**, dans le thread de chargement. Toolkit suit une seule disposition par image, ce qui complique leur création par le GPU.
9. **Les crates qui bougent vite restent derrière une façade** : bevy_ecs, imgui et winit changent plusieurs fois par an.
10. **Une étape, un exemple, un test**, comme d'habitude.

## Ordre conseillé

L'ordre des fiches n'est pas celui du code. Chaque jalon ci-dessous donne quelque chose à voir à l'écran, et tient dans une branche. La taille est relative : S, M ou L.

| Jalon | Contenu | Fiches | À l'écran | Taille |
| --- | --- | --- | --- | --- |
| **J1. Le squelette** (fait) | Crate `oxydoras-core`, erreurs, fenêtre, boucle, `Renderer` repris de l'exemple `2001` | 01, 02, 06 | Le triangle, mais en 30 lignes | M |
| **J2. Un monde en 3D** (fait) | Profondeur, caméra, entrées, données par frame | 03, 06 | Un cube, une caméra libre | M |
| **J3. Une scène** (fait) | bevy_ecs, hiérarchie, snapshot | 04, 05 | Un système solaire de cubes | M |
| **J4. Des objets** (fait) | Handles, géométrie partagée, matériaux, bindless | 07 | Plusieurs meshes texturés | L |
| **J9. Plusieurs passes** (fait) | Render graph, HDR, tone mapping | 11 | Une image mieux exposée | L |
| **J5. Un tableau de bord** (fait) | imgui, mesures de temps | 12, 15 | Des panneaux de réglage | M |
| **J6. La lumière** (fait) | Blinn-Phong, plusieurs lumières | 10 | Une scène éclairée | S |
| **J7. De vrais modèles** (fait) | glTF sans animation, chargement bloquant | 09 | Un modèle du dépôt Khronos | L |
| **J8. Sans accroc** (fait) | Thread de chargement, envoi par morceaux | 08 | Une grosse scène arrive sans saccade | L |
| **J10. Du mouvement** (fait) | Animations, skinning | 13 | Un personnage qui marche | L |
| **J11. Beaucoup d'objets** | Dessin indirect, culling | 14 | 10 000 objets | M |

Deux choix d'ordre à noter :

- **glTF bloquant avant le streaming.** J7 charge tout au démarrage, avec les mêmes fonctions de lecture que J8. On débogue ainsi le format et la synchronisation séparément.
- **Le render graph avant imgui.** Décidé par Stéphane : J9 passe avant J5, et imgui devient une passe de plus. Les jalons gardent leur numéro.

## Ce qui manque dans `oxydoras-ext-vulkan`

Ces ajouts se font au moment où une fiche en a besoin.

| Ajout | Où | Pour | Quand |
| --- | --- | --- | --- |
| `TimestampPool`, pour les *query pools* (**fait**) | wrappers, toolkit | Mesurer le temps du GPU : [fiche 15](15-ensuite.md) | J5 |
| `vkCmdBeginDebugUtilsLabelEXT`, `vkSetDebugUtilsObjectNameEXT` | binding, toolkit | Lire une capture RenderDoc, situer une erreur de validation | Au premier défaut de rendu difficile à trouver |
| `texture_compression_bc` dans `DeviceDescription` | toolkit | Textures BC7 : [fiche 08](08-streaming.md) | après J8 |
| `vkGetPhysicalDeviceFormatProperties` | binding, `PhysicalDevice` | Savoir si un format convient à un usage | Quand on voudra un format HDR plus léger |
| Compute : `vkCreateComputePipelines`, `vkCmdDispatch`, étape compute dans `layout_usage` | les trois couches | Culling et skinning par le GPU | après J11 |
| `vkCmdDrawIndexedIndirectCount` et son option | les trois couches | Le GPU choisit combien d'objets dessiner | après J11 |
| Lignes et fil de fer (`topology`, `polygon_mode`) | `PipelineDescription` | Dessiner des repères de débogage | au besoin |
| Biais de profondeur, choix de la comparaison | `PipelineDescription` | Ombres | [fiche 15](15-ensuite.md) |
| Nombre d'échantillons | `ImageDescription`, `PipelineDescription` | MSAA | [fiche 15](15-ensuite.md) |
| Fonctions du cache de pipelines (issue 88) | les trois couches | Démarrer plus vite | quand il y aura des dizaines de pipelines |

## Les choix de départ

Ce que ces fiches conseillaient, et que le moteur a suivi.

| Question | Choix | Pourquoi | Fiche |
| --- | --- | --- | --- |
| Thread de rendu séparé ? | Pas au début, mais tout préparer pour | Un seul thread se débogue mieux, et le snapshot garde la porte ouverte | [01](01-architecture.md) |
| bevy_ecs partout, ou caché ? | Visible dans l'API de core, jamais dans le renderer | Le cacher en entier reviendrait à réécrire son interface | [04](04-ecs-et-scene.md) |
| Quel imgui ? | `dear-imgui-rs`, version figée | `imgui` n'a pas eu de nouvelle version depuis mai 2024 | [12](12-imgui.md) |
| Mipmaps : CPU ou GPU ? | CPU, à la lecture du fichier | Pas de nouvelle commande, pas de disposition par niveau | [08](08-streaming.md) |
| Phong ou PBR ? | Blinn-Phong, avec des matériaux déjà prêts pour le PBR | Le modèle que tu connais, et on ne changera qu'un shader | [10](10-phong.md) |
| Render graph : tri automatique ? | Non, l'ordre d'écriture des passes | Une seule queue : trier n'apporte presque rien | [11](11-render-graph.md) |

## À propos des extraits de code

Les extraits en Rust ont été compilés ensemble, dans un projet à part, avec Rust 1.97, `oxydoras-ext-vulkan` à `9df6f8d`, bevy_ecs 0.20.1, winit 0.30.13, glam 0.34.4 et gltf 1.4.1. Leur logique a été testée. L'envoi de textures par morceaux a tourné sur lavapipe, sans message des validation layers ni de la validation de synchronisation. Les shaders passent dans `glslangValidator`.

Ce sont des points de départ, pas du code fini : ils ne sont pas dans le workspace, et aucun n'a dessiné dans une vraie fenêtre. Les versions citées sont celles du 24 décembre 2026. Ce qui concerne `dear-imgui-rs` vient de la lecture de ses sources, sans essai.
