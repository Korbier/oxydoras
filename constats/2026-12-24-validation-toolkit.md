# Constat : passe de validation après toolkit

| Date du constat | Commit relu | Répertoires vérifiés |
| --- | --- | --- |
| 2026-12-24 | [`6fff11d`](https://github.com/Korbier/oxydoras/commit/6fff11d) | `oxydoras-vulkan/src/` (wrappers, toolkit et erreurs en entier ; binding : seulement ce qui a changé depuis [`ca4fb69`](https://github.com/Korbier/oxydoras/commit/ca4fb69)), `oxydoras-ext-vma/` (Rust et `build.rs`), `oxydoras-example/examples/001_triangle_toolkit/`, `.github/workflows/` |

Les chemins partent de `oxydoras-vulkan/src/toolkit/`, sauf mention contraire. Les numéros de ligne correspondent au commit relu.

## Sommaire

- [En bref](#en-bref)
- [Ce qui est solide](#ce-qui-est-solide)
- [I1. Une copie n'attend pas ceux qui lisent encore le buffer](#i1-une-copie-nattend-pas-ceux-qui-lisent-encore-le-buffer)
- [M1. Un descriptor set accepte une partie qui sort du buffer](#m1-un-descriptor-set-accepte-une-partie-qui-sort-du-buffer)
- [M2. Un command buffer abandonné n'est jamais rendu](#m2-un-command-buffer-abandonné-nest-jamais-rendu)
- [M3. Deux commandes de dessin allouent de la mémoire à chaque appel](#m3-deux-commandes-de-dessin-allouent-de-la-mémoire-à-chaque-appel)
- [M4. Le stencil se règle, mais ne peut pas servir](#m4-le-stencil-se-règle-mais-ne-peut-pas-servir)
- [M5. Finitions](#m5-finitions)
- [Déjà connu, pas relevé](#déjà-connu-pas-relevé)
- [Ce qui a été vérifié, et ce qui ne l'a pas été](#ce-qui-a-été-vérifié-et-ce-qui-ne-la-pas-été)

## En bref

| Axe | Avis | Points relevés |
| --- | --- | --- |
| Sécurité | La mémoire et la destruction des objets sont solides. Il reste un trou de synchronisation dans les copies, et une vérification de bornes oubliée. | I1, M1 |
| Performance | Rien de coûteux dans une frame. Trois points deviendront visibles avec de vraies scènes : une barrière par copie, les command buffers jamais rendus, et deux allocations par objet dessiné. | I1, M2, M3 |
| Qualité | Code régulier, documenté et testé. Quelques réglages trompeurs. | M4, M5 |

Aucun point bloquant, 1 important, 5 mineurs. Le triangle de l'exemple n'est touché par aucun d'eux.

Ordre conseillé : I1 avant d'écrire le streaming dans `oxydoras-core`, avec M1, très court. M2 avant de créer un command buffer par envoi. Le reste peut attendre.

## Ce qui est solide

- **Les points des constats précédents sont corrigés**, et chacun a son test.
- **Destruction.** Chaque objet garde un `Arc` vers ce dont il dépend, pool, swapchain et allocateur compris. Une création qui échoue en route nettoie ce qui existe déjà.
- **Images.** Les barrières sont déduites des deux dispositions. La validation de synchronisation passe sur tous les tests.
- **Boucle de frame.** `acquire`, `submit` et `present` traitent la fenêtre réduite, le swapchain dépassé et l'échec de `recreate`. Le sémaphore de présentation est bien par image.
- **Copies.** Bornes, alignement, niveau, couche et disposition vérifiés avant d'appeler Vulkan.
- **VMA.** Mapping et libération vont par deux, et la ressource est détruite avant sa mémoire.

## Important

### I1. Une copie n'attend pas ceux qui lisent encore le buffer

**Important, à régler avant le streaming.** `command/command_buffer.rs:193`. Reproduit avec la validation de synchronisation.

- **La règle.** Le GPU peut exécuter deux commandes en même temps, même venues de deux envois. Pour réécrire un buffer, il faut une barrière *avant* la copie, qui attend les lectures et les écritures précédentes.
- **Ce qui casse.** `transfer_buffer_to_buffer` place une barrière après la copie, jamais avant.

| Cas | Message de la validation |
| --- | --- |
| La frame 1 dessine avec un vertex buffer, la frame 2 le remplace sans attendre la fence de la 1 | `SYNC-HAZARD-WRITE-AFTER-READ` |
| Deux copies de suite au même endroit | `SYNC-HAZARD-WRITE-AFTER-WRITE` |

- **Conséquence.** Avec deux frames en vol, la frame 1 peut dessiner avec un mélange d'anciens et de nouveaux sommets. Sans validation de synchronisation, qui n'est pas activée par défaut, rien ne le signale.
- **Pas touché.** Remplir une partie du buffer que personne n'a encore utilisée. C'est le cas du chargement initial, et du test `024`.
- **Aujourd'hui sans issue dans toolkit.** `CommandBuffer` n'a pas de barrière de buffer : l'appelant doit passer par le binding.
- **Côté performance.** La barrière d'après est posée à chaque copie. Dix chunks dans une frame font dix barrières, là où une seule suffit.
- **Correction proposée.** Le même déroulé que pour les images : préparer, copier autant de fois que nécessaire, puis rendre visible. La copie ne pose alors plus de barrière elle-même.

```rust
/// Attend `from`, puis rend le buffer visible à `to`. Chacun est une étape et ses accès.
pub fn buffer_barrier(&self, buffer: &Buffer, from: (VkPipelineStageFlags, VkAccessFlags), to: (VkPipelineStageFlags, VkAccessFlags)) { /* vkCmdPipelineBarrier */ }

commandes.buffer_barrier(&sommets, LECTURE_SOMMETS, COPIE);
for region in regions {
    commandes.transfer_buffer_to_buffer(&source, &sommets, region)?;
}
commandes.buffer_barrier(&sommets, COPIE, LECTURE_SOMMETS);
```

- **Essayé.** Avec une barrière avant la copie, trois envois de suite sans attente ne donnent plus aucun message.

## Mineurs

### M1. Un descriptor set accepte une partie qui sort du buffer

**Mineur.** `descriptor_set/mod.rs:71`, `descriptor_set/descriptor_set_linkable.rs:59`. Reproduit, signalé par les validation layers.

- **Hors du buffer.** `DescriptorResource::Buffer { offset: 0, size: 4096, .. }` sur un buffer de 64 octets : `link` répond `Ok`, et le shader pourrait lire hors du buffer. Les copies, elles, vérifient leurs bornes. Le même `check_copy`, renommé, suffit.
- **Buffer entier et décalage dynamique.** `link(0, &buffer)` lie tout le buffer. Sur un binding `..._DYNAMIC`, le moindre décalage non nul en fait alors sortir. Le test `028` donne la bonne façon, une partie seulement, mais la documentation du trait n'en parle pas. Une phrase suffit.

### M2. Un command buffer abandonné n'est jamais rendu

**Mineur (performance).** `command/command_pool.rs:37`, `wrappers/command/buffer.rs`. Mesuré.

- **La règle.** Un pool garde la mémoire de ses command buffers jusqu'à `vkFreeCommandBuffers`, ou jusqu'à sa destruction.
- **Ce qui casse.** Créer un command buffer par envoi, puis le laisser partir, fait grossir le pool sans fin : environ 6,4 Kio chacun sur lavapipe, avec une seule copie dedans. 15 000 en consomment 94 Mio. Rien dans toolkit ne permet de les rendre.
- **Pas touché.** Réutiliser les mêmes à chaque frame, comme l'exemple `001`.
- **Correction proposée.** Un `Drop` dans `RawCommandBuffer`, avec `vkFreeCommandBuffers`, absent du binding. C'est le modèle des autres wrappers, et la règle « attendre que le GPU ait fini » ne change pas.

### M3. Deux commandes de dessin allouent de la mémoire à chaque appel

**Mineur (performance).** `command/command_buffer.rs:106` et `:144`. Mesuré.

- **Ce qui coûte.** `bind_vertex_buffers` crée deux `Vec` par appel, et `bind_graphic_descriptor_sets` un. Ce sont les fonctions appelées pour chaque objet dessiné.

| Un élément lié, durée médiane par appel | toolkit | binding, sans `Vec` |
| --- | --- | --- |
| `bind_vertex_buffers`, release | 190 ns | 115 à 120 ns |
| `bind_vertex_buffers`, debug | 440 à 450 ns | 120 à 130 ns |
| `bind_graphic_descriptor_sets`, release | écart de 5 à 15 ns, proche du bruit de mesure | |
| `bind_graphic_descriptor_sets`, debug | 390 à 430 ns | 170 à 200 ns |

- **En pratique.** Pour 10 000 objets, environ 0,7 ms par frame en release pour les vertex buffers. Négligeable aujourd'hui, à corriger quand la scène grossira.
- **Correction proposée.** Un tableau sur la pile, de 8 éléments par exemple, et le `Vec` seulement au-delà. L'interface ne change pas.
- **À savoir.** `submit` crée aussi quelques `Vec`, mais une seule fois par frame : à laisser tel quel.

### M4. Le stencil se règle, mais ne peut pas servir

**Mineur.** `pipeline/mod.rs:38`, `command/command_buffer.rs:77`, `wrappers/pipeline/mod.rs:142`. Déduit à la lecture.

- **La règle.** Un pipeline créé avec un format de stencil attend une image de stencil dans `begin_rendering`.
- **Ce qui casse.** `PipelineDescription` propose `rendering_stencil_attachment_format`, mais `begin_rendering` ne prend que la profondeur, et aucun pipeline n'active le test de stencil. Le réglage ne peut donc que créer un désaccord avec le rendu. Les validation layers installées ici ne l'ont pas signalé.
- **Correction proposée.** Retirer ce champ de toolkit jusqu'à ce qu'un effet en ait besoin. Le wrapper le garde.

### M5. Finitions

**Mineur.**

- **Dynamic rendering facultatif.** `context/device.rs:27` : `use_dynamic_rendering` vaut `false` par défaut, alors que `Pipeline` et `begin_rendering` ne marchent pas sans. Reproduit : sans lui, `Pipeline::new` échoue sous validation. Vulkan 1.3, déjà exigé, le garantit, comme `synchronization2` : `Device` peut toujours activer les deux.
- **Messages d'erreur avec des numéros.** `errors/vk_error.rs` affiche `layout VkImageLayout(5)` et `de type VkDescriptorType(1)`. `VkResult` et `VkFormat` savent déjà donner leur nom.
- **Bindless et `..._DYNAMIC`.** `descriptor_set/descriptor_set_layout.rs:28` : Vulkan interdit de les mélanger avec une texture dans un même layout bindless, or `bindless` répond `Ok`. Reproduit, signalé par la validation. Une phrase dans la documentation, ou une erreur.
- **Chemins des shaders.** `pipeline/mod.rs:21` demande un `&str`, alors que `ShaderModule::new` accepte tout `AsRef<Path>`. Un `&Path` conviendrait mieux.
- **Shaders relus.** `pipeline/mod.rs:87` : chaque pipeline relit ses fichiers, même s'il partage ses shaders avec un autre. Sans importance au chargement, à revoir avec le cache de pipelines.

## Déjà connu, pas relevé

- **Cache de pipelines.** Issue 88 : le paramètre existe, Stéphane ajoute les fonctions quand le moteur en aura besoin.
- **`min + 3` images dans le swapchain.** Gardé, à mesurer sur une vraie fenêtre.
- **Pool de commandes par frame**, plus rapide à vider en une fois. À voir avec les frames en vol, dans `oxydoras-core`. C'est aussi le conseil de la couche « best practices ».
- **Compute shader, mipmaps générés par le GPU.** Pas encore prévus par toolkit, et documentés comme tels.
- **`recreate` et la présentation.** `vkDeviceWaitIdle` n'attend pas officiellement la fin de l'affichage. C'est l'usage courant, faute de mieux sans extension récente.

## Ce qui a été vérifié, et ce qui ne l'a pas été

- **Exécuté :** format et clippy (Rust 1.100, la version de la CI), les 78 tests en debug et en release, puis en debug avec la validation de synchronisation, `cargo doc`, clippy des exemples pour Windows, comparaison avec le registre Khronos 1.4.372 (103 structures, 992 constantes, 108 fonctions : 0 erreur), `cargo audit`. Tout passe. Le seul avertissement d'audit vise `ttf-parser`, plus maintenu : il vient de `winit`, donc des exemples.
- **Reproduit ou mesuré** avec un programme à part, sur lavapipe : I1, M1, M2, M3, et les trois premiers points de M5.
- **Déduit à la lecture :** M4 et les deux derniers points de M5.
- **Pas relu :** le code C++ de VMA, le binding inchangé depuis le 23 décembre, `tools/verif-binding` (lancé seulement).
- **Pas testé :** un vrai GPU, une vraie fenêtre, plusieurs familles de queues. Les durées de M3 viennent d'un pilote sur CPU : seul l'écart entre les deux colonnes compte.
