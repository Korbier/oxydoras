# 15. Ensuite

[Sommaire](README.md) · Précédent : [Dessin indirect](14-dessin-indirect.md) · Suivant : [Musique](16-musique.md)

Ce qui vient après, ou à côté. Moins détaillé : chaque sujet aura sa fiche quand son tour viendra.

## Outils

À faire tôt : ils servent à tout le reste.

- **Temps du GPU.** Le binding a `vkCreateQueryPool`, `vkCmdWriteTimestamp2` et `vkGetQueryPoolResults`, montrés dans le test [`008_timestamp.rs`](../../oxydoras-ext-vulkan/tests/008_timestamp.rs). **Fait** le 26 décembre 2026 : `TimestampPool` dans toolkit, et une mesure par passe dans le render graph. Lire les résultats de la frame dont on vient d'attendre la fence, jamais ceux de la frame en cours.
- **Noms et étiquettes.** `vkSetDebugUtilsObjectNameEXT` et `vkCmdBeginDebugUtilsLabelEXT`. « Image "hdr" » au lieu de « VkImage 0x5a3c » dans un message de validation : peu de code, beaucoup de temps gagné.
- **RenderDoc.** Il marche déjà, sans rien ajouter. À apprendre dès le premier cube.
- **Temps du CPU.** Le moteur utilise déjà `tracing`. Un `span` par étape, et `tracing-tracy` les affiche sur une frise.
- **Captures d'écran.** `vkCmdCopyImageToBuffer` n'est pas dans le binding, et `tests/common` la charge lui-même. L'ajouter donne les captures, et des tests de rendu plus simples.

## Ombres

1. Une passe depuis la lumière, avec la profondeur seule, dans une image `D32_SFLOAT` de 2048 × 2048.
2. La scène compare chaque point à cette image. `SamplerDescription::compare_op` est déjà là pour cela.
3. Un biais, pour éviter les rayures. Il se règle dans le pipeline : à exposer dans `PipelineDescription`.
4. Plusieurs cascades pour les grandes scènes : une image à plusieurs couches, et une vue par couche avec `Image::create_view`.

Une seule cascade suffit à une petite scène. C'est la suite la plus visible après Phong.

## Profondeur inversée

**Fait** le 26 décembre 2026. La profondeur vaut 1 près de la caméra et 0 au plus loin, ce qui répartit bien mieux la précision d'un format flottant. Trois endroits suivent cette règle : `Projection`, la comparaison `GREATER` de `Pipeline` et la valeur d'effacement de `VkRenderingAttachmentInfo::depth`. Les ombres et la sélection doivent la suivre aussi.

## Anti-aliasing

| Méthode | Coût | Demande |
| --- | --- | --- |
| **FXAA** | Très faible | Une passe après le tone mapping |
| **MSAA ×4** | Moyen, surtout en mémoire | Un nombre d'échantillons dans `ImageDescription` et le pipeline. `resolve_image_view` est déjà dans `VkRenderingAttachmentInfo` |
| **TAA** | Moyen | Les positions de la frame précédente, et de la patience pour les traînées |

FXAA d'abord, puis MSAA, qui va bien avec le rendu direct choisi ici.

## PBR

Remplacer Blinn-Phong par le modèle de glTF. Les données sont déjà là si la [fiche 10](10-phong.md) garde le métal et la rugosité. Le shader est la partie facile. L'éclairage par une image d'environnement, qui donne tout son intérêt aux métaux, demande des cubemaps et du compute.

## Thread de rendu

Quand la mesure montre que la simulation et le rendu ne tiennent plus ensemble dans une frame :

1. Le thread principal garde la fenêtre, les entrées, l'ECS et l'interface.
2. Le thread de rendu crée le `Context`, le swapchain et tout le reste : les objets Vulkan ne changent jamais de thread.
3. Deux canaux d'une place : les snapshots pleins dans un sens, les vides dans l'autre.

Un détail à connaître sous Windows : winit refuse de donner le handle de la fenêtre hors du thread principal. Il faut donc lire `hwnd` et `hinstance` **avant** de créer le thread, et lui passer ces deux nombres. La fenêtre doit survivre au thread de rendu, donc attendre sa fin avant de la fermer.

## Et aussi

- **Sélection à la souris** : écrire le numéro de l'objet dans une image `R32_UINT`, relire un pixel deux frames plus tard. Indispensable à un éditeur.
- **Repères de débogage** : lignes, boîtes, axes. Demande la topologie en lignes dans `PipelineDescription`.
- **Autres systèmes** : le binding ne crée de surface que sous Windows. Linux demande `VK_KHR_xlib_surface` et `VK_KHR_wayland_surface`. Peu de code, si le besoin existe.
- **Physique** : le crate `rapier3d`, dans `FixedUpdate`, avec deux systèmes pour recopier les positions.
- **Son** : la musique et les bruitages écrits en Strudel sont **faits** : voir la [fiche 16](16-musique.md). Il reste à lire des sons enregistrés, en WAV.
- **Cache de pipelines** (issue 88) : quand le démarrage devient lent. `vk_create_graphics_pipelines` prend déjà le paramètre.
- **Interface du jeu** : pas imgui. Du texte et des images dans une passe 2D suffisent longtemps.

## Ce que je ne ferais pas

- **Un éditeur.** Blender pour les scènes, et imgui pour les réglages.
- **Plusieurs queues.** Ton GPU n'en a qu'une, et le gain est faible ailleurs avant d'avoir beaucoup de compute.
- **Du ray tracing.** Hors de portée de la majorité des PC visés.
- **Un format de fichier maison**, tant que glTF fait l'affaire.
