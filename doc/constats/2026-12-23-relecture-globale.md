# Constat : relecture globale

| Date du constat | Commit relu | Répertoires vérifiés |
| --- | --- | --- |
| 2026-12-23 | [`ca4fb69`](https://github.com/Korbier/oxydoras/commit/ca4fb69) | `oxydoras-vulkan/` (binding, wrappers, toolkit, erreurs, tests, exemple), `tools/verif-binding/` (lancé, pas relu), `.github/workflows/` |

Les chemins partent de `oxydoras-vulkan/src/`. Les numéros de ligne correspondent au commit relu.

## Sommaire

- [En bref](#en-bref)
- [Ce qui est solide](#ce-qui-est-solide)
- [I1. Un fichier qui n'est pas un shader fait planter le programme](#i1-un-fichier-qui-nest-pas-un-shader-fait-planter-le-programme)
- [I2. La taille d'un buffer n'est pas celle demandée](#i2-la-taille-dun-buffer-nest-pas-celle-demandée)
- [I3. Un command buffer peut survivre à son pool](#i3-un-command-buffer-peut-survivre-à-son-pool)
- [I4. Chaque ressource a sa propre allocation](#i4-chaque-ressource-a-sa-propre-allocation)
- [M1. La vue par défaut d'une image peut être fausse](#m1-la-vue-par-défaut-dune-image-peut-être-fausse)
- [M2. Deux réglages acceptent des valeurs impossibles](#m2-deux-réglages-acceptent-des-valeurs-impossibles)
- [M3. Rien n'aide à choisir un GPU](#m3-rien-naide-à-choisir-un-gpu)
- [M4. Certaines options du device ne peuvent pas être activées](#m4-certaines-options-du-device-ne-peuvent-pas-être-activées)
- [M5. Le debugger ne laisse pas choisir ses messages](#m5-le-debugger-ne-laisse-pas-choisir-ses-messages)
- [M6. Un swapchain remplacé ne peut plus servir, même après un échec](#m6-un-swapchain-remplacé-ne-peut-plus-servir-même-après-un-échec)
- [M7. Finitions](#m7-finitions)
- [Déjà décidé, pas relevé](#déjà-décidé-pas-relevé)
- [Ce qui a été vérifié, et ce qui ne l'a pas été](#ce-qui-a-été-vérifié-et-ce-qui-ne-la-pas-été)

## En bref

| Sujet | Avis | Points relevés |
| --- | --- | --- |
| Sécurité | Le binding et la destruction des objets sont solides. Un fichier de shader invalide fait encore planter le programme, et deux wrappers n'offrent pas la garantie annoncée. | I1, I3, M2, M6 |
| Performance | Rien de coûteux dans le code actuel. Le modèle « une allocation par ressource » est la limite à lever avant de charger de vraies scènes. | I4 |
| Qualité | Code régulier et testé. Il reste une taille de buffer trompeuse et des réglages manquants. | I2, M1, M3, M4, M5, M7 |

Aucun point bloquant, 4 importants, 7 mineurs. Le triangle et le swapchain ne sont touchés par aucun d'eux.

Ordre conseillé : I1 et I2, courts et indépendants. Puis I3 avant d'écrire l'enregistrement des commandes, et I4 avant le streaming des ressources. Les mineurs peuvent attendre d'être utiles.

## Ce qui est solide

- **Les défauts des constats précédents sont corrigés.** Plus de pointeur vers une donnée détruite, plus de création dont l'échec est ignoré.
- **Destruction.** Chaque objet qui a un `Drop` garde un `Arc` vers son parent. L'ordre dans lequel on les lâche ne compte pas, et les échecs en cours de création nettoient ce qui existe déjà.
- **Écriture dans un buffer.** Bornes vérifiées sans débordement de calcul, copie en octets, mémoire cohérente.
- **Swapchain.** Fenêtre réduite, taille imposée par la surface, formats de repli et nombre maximal d'images sont traités.
- **Conformité.** 103 structures, 991 constantes et 108 fonctions comparées au registre Khronos : 0 erreur, 0 avertissement.
- **Actions GitHub.** Droits en lecture seule, actions fixées par commit, versions des outils fixées.

## Importants

### I1. Un fichier qui n'est pas un shader fait planter le programme

**Important.** `toolkit/shader_module.rs:33`, `wrappers/shader_module.rs:26`. Reproduit.

- **La règle.** Vulkan ne vérifie pas le SPIR-V. Un contenu invalide donne un comportement indéfini, et c'est à l'appelant de l'éviter.
- **Ce qui casse.** `read_source` refuse seulement une taille qui n'est pas un multiple de 4. Un fichier de 32 octets de texte GLSL, donné à la place du `.spv`, passe : `ShaderModule::new` répond `Ok`, puis `RawPipeline::new` fait un **segfault** sur lavapipe, sans aucun `unsafe` dans l'appel. Se tromper entre `triangle.vert` et `triangle.vert.spv` suffit, une fois sur quatre.
- **Correction proposée.** Tout fichier SPIR-V commence par le mot `0x07230203`, dans un en-tête de 5 mots. Le vérifier dans `RawShaderModule::new`, pour couvrir les deux couches, et renvoyer une erreur claire.

```rust
const SPIRV_MAGIC: u32 = 0x0723_0203;

if description.source.len() < 5 || description.source[0] != SPIRV_MAGIC {
    return Err(VkError::ShaderModuleInvalidSpirv);
}
```

- **Limite.** Un fichier SPIR-V abîmé plus loin passera encore. À écrire dans « Ce qui reste à l'appelant », en tête de `wrappers/mod.rs`.

### I2. La taille d'un buffer n'est pas celle demandée

**Important.** `wrappers/buffer.rs:58` et `:79`, `toolkit/buffer.rs:91`. Déduit à la lecture : lavapipe donne la même valeur aux deux.

- **La règle.** `VkMemoryRequirements::size` est la mémoire à réserver. Le pilote a le droit de l'arrondir au-dessus de la taille du buffer.
- **Ce qui casse.** `RawBuffer::size()` renvoie cette valeur arrondie. Pour un buffer de 10 octets arrondi à 16, `write_at(10, ..)` répond `Ok` alors que les données tombent hors du buffer : le GPU ne les verra pas. Donner `size()` à une copie ou à un descriptor dépasse aussi le buffer, ce que Vulkan interdit.
- **Pourquoi c'est gênant.** L'erreur dépend du GPU. Les tests sous lavapipe ne peuvent pas la montrer.
- **Correction proposée.** `size()` renvoie la taille demandée, et `requested_size()` disparaît. La taille de la mémoire se lit déjà dans `memory_requirements().size`. `write_at` devient juste sans autre changement. Même nom trompeur pour `RawImage::size()` (`wrappers/image.rs:110`).

### I3. Un command buffer peut survivre à son pool

**Important, à régler avant d'écrire l'enregistrement des commandes.** `wrappers/command_buffer.rs:6`, `wrappers/descriptor_set.rs:6`.

- **La règle.** Détruire un pool détruit tout ce qu'il a fourni.
- **Ce qui casse.** `wrappers/mod.rs:16-17` promet qu'un handle est valide tant que son wrapper existe, et que ses parents vivent plus longtemps. `RawCommandBuffer` ne contient que son handle : après `drop(pool)`, il désigne un objet détruit. `RawDescriptorSet` a la même forme.
- **Aujourd'hui.** Sans conséquence, car aucune fonction sûre ne s'en sert. Dès que `begin` ou `draw` existeront, ce sera un accès à un objet détruit, sans `unsafe`.
- **Correction proposée.** Le modèle des autres wrappers : un `Arc<RawCommandPool>` dans chaque command buffer. `RawDescriptorSet` devra faire de même avec son pool, et perdre `Copy` : copier un `Arc` demande un `clone`.
- **À prévoir.** Une réinitialisation du pool invalide aussi ses descriptor sets. Cette fonction devra donc être `unsafe`, ou prendre possession des sets.

### I4. Chaque ressource a sa propre allocation

**Important (performance), à régler avant le streaming des ressources.** `toolkit/buffer.rs`, `toolkit/image.rs`, `wrappers/buffer.rs:102`, `wrappers/image.rs:141`.

- **La règle.** Le nombre d'allocations simultanées est limité par `maxMemoryAllocationCount`. Vulkan n'en garantit que 4096, et chacune est coûteuse : mieux vaut en faire peu, et grandes.
- **Ce qui casse.** Une scène glTF de 1500 meshes, avec un buffer de sommets et un d'indices chacun, en consomme déjà 3000, sans les textures. Au-delà de la limite, `vkAllocateMemory` échoue. lavapipe n'a pas de limite : 5000 buffers y passent, donc les tests ne montreront rien.
- **Ce qui bloque la solution.** `bind` associe toujours au début de la mémoire (offset 0). Et `Buffer::map` mappe la mémoire lui-même, alors que Vulkan n'accepte qu'un mapping à la fois par allocation : deux buffers qui la partagent ne pourraient pas être mappés ensemble.
- **Correction proposée.** En trois pas : un paramètre `offset` dans `bind`, le mapping déplacé dans `RawDeviceMemory`, puis un allocateur simple dans toolkit, qui découpe de gros blocs par type de mémoire. `Buffer::new` et `Image::new` gardent la même signature.
- **Alternative plus courte.** Un grand buffer pour tous les sommets et un autre pour tous les indices. Cela suffit pour les meshes, et réduit aussi les changements de buffer pendant le dessin.

## Mineurs

### M1. La vue par défaut d'une image peut être fausse

**Mineur.** `toolkit/image.rs:28` et `:81`. Reproduit, signalé par les validation layers.

- **Aspect.** Il est déduit de l'usage, pas du format. Une image `D32_SFLOAT` seulement lue par un shader reçoit une vue `COLOR`, et une image `S8_UINT` une vue `DEPTH`. `Image::new` répond quand même `Ok`.
- **Usage.** Une image qui ne sert qu'à des copies (`TRANSFER_SRC`, `TRANSFER_DST`) n'a pas le droit d'avoir une vue, or `Image::new` en crée toujours une.
- **Correction proposée.** Déduire l'aspect du format, avec `has_depth_component()` et `has_stencil_component()`, déjà dans le binding. Pour un format profondeur et stencil, garder `DEPTH` seul : un shader ne peut lire qu'un aspect à la fois. Pour les copies, une vue facultative.

### M2. Deux réglages acceptent des valeurs impossibles

**Mineur.** `wrappers/buffer.rs:17`, `wrappers/descriptor_set_layout.rs:17`. Reproduit, signalé par les validation layers.

- **`sharing_mode`.** `CONCURRENT` exige la liste des familles de queues, que `RawBufferDescription` ne permet pas de donner. La valeur est donc toujours fausse. Avec une seule queue, le champ peut disparaître.
- **`binding_flags`.** La documentation demande un élément par binding, mais rien ne le vérifie. Un pilote peut lire au-delà de la slice si elle est trop courte. Un test de longueur suffit, avec une erreur ou un `assert_eq!`, comme dans le binding.

### M3. Rien n'aide à choisir un GPU

**Mineur.** `toolkit/context/physical_device.rs`, `errors/vk_error.rs`. Déduit à la lecture.

- **Version.** Le moteur demande Vulkan 1.3. Sur un GPU plus ancien, `Device::new` échoue avec « commande Vulkan indisponible : vkCmdBeginRendering », au lieu de dire que le GPU est trop ancien.
- **Présentation.** Vulkan impose de vérifier qu'une famille de queues sait présenter sur la surface. Les tests 015 et 016 doivent passer par le binding pour le faire.
- **Erreurs jamais produites.** Sept variantes de `VkError` attendent ce code : `DeviceNotFound`, les quatre `Device...QueueNotSupported`, `PhysicalDeviceFeatureNotSupported` et `SurfaceCreationError`.
- **Correction proposée.** Dans toolkit, une fonction qui choisit le GPU et ses familles à partir d'une surface et des options voulues, et qui utilise ces erreurs. Supprimer celles qui restent inutiles.

### M4. Certaines options du device ne peuvent pas être activées

**Mineur.** `wrappers/device.rs:20` et `:119`, `toolkit/context/device.rs:13` et `:47`. Déduit à la lecture.

- **`synchronization2`.** Le binding propose `vk_cmd_write_timestamp_2`, qui l'exige, mais ni `RawDeviceDescription` ni `DeviceDescription` ne permettent de l'activer. Un device créé par les wrappers ne peut donc pas mesurer le temps du GPU.
- **Les autres.** `DeviceDescription` n'expose que l'anisotropie parmi les options de Vulkan 1.0.
- **Correction proposée.** Ajouter `use_synchronization2` tout de suite, sur le modèle de `use_dynamic_rendering`. Les suivantes viendront au besoin.

### M5. Le debugger ne laisse pas choisir ses messages

**Mineur.** `wrappers/debugger.rs:8`, `wrappers/instance.rs:27`. Mesuré.

- **Trop de messages.** Le niveau `INFO` est toujours actif : 34 messages ici avant la première ressource, qui ne parlent pas du moteur. `RawDebuggerDescription` n'a pas de champ pour les gravités ou les types.
- **Un angle mort.** Le messager est créé après l'instance et détruit avant elle. Les fautes de `vkCreateInstance` et `vkDestroyInstance` ne passent donc pas par lui. Le binding sait déjà chaîner un messager à la création de l'instance.
- **Correction proposée.** Deux champs dans la description, avec avertissements et erreurs par défaut, et un messager facultatif dans `RawInstanceDescription`.

### M6. Un swapchain remplacé ne peut plus servir, même après un échec

**Mineur.** `toolkit/swap_chain/mod.rs:32`, `wrappers/swap_chain.rs:33`. Le refus d'un second usage est reproduit ; le cas de l'échec est déduit de la spécification.

- **La règle.** `vkCreateSwapchainKHR` retire l'ancien swapchain dès l'appel, même si la création échoue.
- **Ce qui casse.** La documentation dit « une seule fois », sans parler de l'échec. Un code qui réessaie avec le même ancien swapchain commet une faute. `SwapChainZeroExtent` n'est pas concernée : elle est renvoyée avant l'appel.
- **Correction proposée.** Une phrase dans la documentation, ou un `Cell<bool>` dans `RawSwapChain` qui renvoie une erreur au second usage.

### M7. Finitions

**Mineur.**

- `toolkit/context/physical_device.rs:39` : `support_sampler_anysotropy` s'écrit `anisotropy`. Les autres méthodes hésitent entre `support_` et `supports_`.
- `toolkit/shader_module.rs:15` : le chemin est un `&str`. `impl AsRef<Path>` accepterait aussi un `PathBuf`, sans conversion.
- `errors/vk_error.rs` : messages en anglais, alors que `VkLoadError` parle français.
- `toolkit/mod.rs` : pas de documentation, au contraire de `wrappers/mod.rs`. C'est pourtant la couche à utiliser en priorité.
- `README.md` à la racine : `oxydoras-vulkan` y est décrit comme un binding, sans les wrappers ni toolkit.

## Déjà décidé, pas relevé

- **`submit`, `present`, acquisition d'image** : à écrire quand le moteur en aura besoin.
- **Un seul type de handle** dans le binding : les wrappers font la distinction.
- **`min + 3` images dans le swapchain** : gardé, à mesurer. À titre de repère, lavapipe annonce un minimum de 4 et en reçoit 7, soit environ 230 Mo en 4K. En FIFO, une file plus longue peut aussi retarder l'affichage.

## Ce qui a été vérifié, et ce qui ne l'a pas été

- **Exécuté :** format, clippy (1.97 et 1.100, la version de la CI), les 47 tests et les 3 exemples de documentation en debug et en release, `cargo doc`, comparaison avec le registre Khronos 1.4.372, `cargo audit`. Tout passe. Le seul avertissement d'audit vise `ttf-parser`, plus maintenu : il vient de `winit`, donc de l'exemple.
- **Reproduit** avec un programme à part, sur lavapipe : I1, M1, M2, M5 et le second usage de M6.
- **Déduit à la lecture :** I2, I3, I4, M3, M4.
- **Pas testé :** un vrai GPU, Windows, une vraie fenêtre.
- **CI :** en échec sur ce commit, faute de quota GitHub. Les vérifications ci-dessus la remplacent.
