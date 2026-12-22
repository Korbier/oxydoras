# Constat : vue d'ensemble de la première couche

| Date du constat | Commit relu | Répertoires vérifiés |
| --- | --- | --- |
| 2026-12-22 | [`5414b62`](https://github.com/Korbier/oxydoras/commit/5414b625e59bd845b96b3c518adc9112fd41fcb2) | `oxydoras-vulkan/` (binding, extensions, tests, exemple), `tools/verif-binding/`, `.github/workflows/` |

Les chemins partent de `oxydoras-vulkan/src/binding/`, et `1_0/` abrège `vk_vulkan_1_0/`. Les numéros de ligne correspondent au commit relu.

## Sommaire

- [En bref](#en-bref)
- [Ce qui est solide](#ce-qui-est-solide)
- [Sécurité](#sécurité)
- [Performance](#performance)
- [Qualité de code](#qualité-de-code)
- [Ce qui a été vérifié, et ce qui ne l'a pas été](#ce-qui-a-été-vérifié-et-ce-qui-ne-la-pas-été)

## En bref

| Sujet | Avis | Points relevés |
| --- | --- | --- |
| Sécurité | Les déclarations sont justes. Les wrappers se disent sûrs, mais laissent encore planter le programme quand on s'en sert mal. | 4 importants, 3 mineurs |
| Performance | Le binding ne coûte presque rien : moins de 1 ns par appel en release. | 2 mineurs |
| Qualité | Code régulier, testé et vérifié. Il reste surtout de la finition. | 6 mineurs |

Aucun point n'est bloquant : utilisé correctement, le binding fonctionne. Les quatre points importants portent sur la même question : qui garantit que les handles et les pointeurs sont valides ? Mieux vaut y répondre avant d'adapter core, car la réponse change la façon d'appeler le binding.

Ordre conseillé : S2 (handles typés), S3 et S4 (pointeurs et compteurs), puis S1 (`unsafe`). Le reste peut attendre.

## Ce qui est solide

- **Conformité à Vulkan.** 103 structures, 991 constantes et 108 fonctions comparées au registre Khronos : 0 erreur, 0 avertissement. L'outil ne vérifie pas les liens `pNext` déclarés par `VkExtends` : les 10 ont été comparés à `vk.xml` pour ce constat, tous justes.
- **Chargement.** Les tables de fonctions sont privées et la bibliothèque reste chargée aussi longtemps qu'elles. Les deux segfaults des constats précédents ne sont plus possibles.
- **Durées de vie.** Les structures qui ont un `'a` ne peuvent pas survivre aux données qu'elles désignent. Les tests de chaînage passent aussi sous Miri, l'outil qui détecte les comportements indéfinis en Rust.
- **Erreurs.** `VkResult` est `#[must_use]`, et `two_step_call` transmet les échecs.
- **Tests.** 30 tests et un exemple de documentation passent, avec la validation de synchronisation activée. Chaque test échoue si un objet n'est pas détruit.
- **Dépendances.** `cargo audit` ne trouve aucune vulnérabilité. Son seul avertissement vise `ttf-parser`, qui n'est plus maintenu. Il vient de `winit`, donc de l'exemple, et pas du binding.

## Sécurité

En Rust, une fonction sans `unsafe` fait une promesse : aucun appel, même absurde, ne provoque de comportement indéfini. Les reproductions ci-dessous sont compilées avec `#![forbid(unsafe_code)]` et tournent sur lavapipe, sans validation layers.

### S1. Les wrappers sont sûrs alors qu'ils ne peuvent pas tout vérifier

**Important.** Presque toutes les fonctions de `1_0/vk_vulkan.rs`, `vk_vulkan_1_1`, `vk_vulkan_1_3` et `vk_extension`.

- **La règle.** Vulkan ne vérifie pas les handles. C'est à l'appelant de garantir que l'objet existe, qu'il vient du bon device et que le GPU ne s'en sert plus.
- **Ce qui casse.** Détruire deux fois le device provoque un segfault. Avec un device nul, le loader arrête le programme.

```rust
vk.vk_destroy_device(&device);
vk.vk_destroy_device(&device); // segfault, sans aucun `unsafe`
```

- **Correction proposée.** Déclarer ces wrappers `unsafe fn`, avec une section `# Safety`, comme le fait la bibliothèque `ash`. core devient alors la couche sûre : il possède les objets, les détruit une seule fois avec `Drop`, et contient les blocs `unsafe`.
- **Le prix.** Chaque appel depuis core et les tests demande un bloc `unsafe`. L'autre choix est de garder des fonctions sûres et d'écrire le contrat dans la documentation : plus confortable, mais le compilateur n'aide plus à repérer les appels à risque.

### S2. Tous les objets ont le même type

**Important.** `1_0/vk_non_dispatchable_handle.rs:6`, `1_0/vk_handle.rs:6`.

- **La règle.** En C sur 64 bits, `VkImage` et `VkBuffer` sont des types distincts : le compilateur refuse de les échanger.
- **Ce qui casse.** Ici, image, buffer, sampler et pipeline sont tous des `VkNonDispatchableHandle`. Donner un sampler à `vk_get_image_memory_requirements` compile et renvoie des valeurs fausses. Le donner à `vk_destroy_command_pool` provoque un segfault. Instance, device, queue et command buffer se confondent de la même façon dans `VkHandle`.
- **Cas voisin.** Deux champs sont même de simples pointeurs : `image` (`1_0/vk_image_view_create_info.rs:11`) et `command_pool` (`1_0/vk_command_buffer_allocate_info.rs:9`). Il faut donc y écrire `handle.0`.
- **Correction proposée.** Une macro qui crée un type par objet, sans aucun coût à l'exécution. `tools/verif-binding` devra reconnaître ces types.

```rust
define_handle!(VkImage, VkBuffer, VkSampler /* ... */);

pub fn vk_destroy_image(&self, device: &VkDevice, image: VkImage) { /* ... */ }
```

### S3. Des pointeurs `p_next` restent publics

**Important.** 22 structures sans durée de vie, par exemple `vk_vulkan_1_1/vk_physical_device_properties_2.rs:10`, `vk_vulkan_1_3/vk_rendering_attachment_info.rs:11`. S'y ajoute `p_inheritance_info` : `1_0/vk_command_buffer_begin_info.rs:12`.

- **Pourquoi.** Le premier constat a fermé cette porte pour les structures qui désignent des données. Celles qui n'ont que `p_next` ont été laissées de côté.
- **Ce qui casse.** `VkPhysicalDeviceProperties2 { p_next: 16 as *mut _, ..Default::default() }`, passé à la fonction sûre, provoque un segfault. C'est le cas le plus gênant, car Vulkan **écrit** à cette adresse.
- **Correction proposée.** Rendre `p_next` privé partout. Ajouter `'a` et `push_next` là où une extension est utile, à commencer par `VkPhysicalDeviceProperties2`.
- **À prévoir.** Un champ privé interdit l'écriture `Structure { champ: valeur, ..Default::default() }` hors du crate, utilisée par les tests et l'exemple. Il faudra des setters, comme ailleurs.

### S4. Un compteur peut dépasser son tableau

**Important.** `1_0/vk_descriptor_set_layout_binding.rs:11` et `:28`, `1_0/vk_write_descriptor_set.rs:48`, `:55`, `:62`.

- **Ce qui casse, premier cas.** `immutable_samplers` fixe `descriptor_count`, mais le setter suivant peut le changer. Vulkan lit alors au-delà de la slice.

```rust
binding.immutable_samplers(&un_seul_sampler).descriptor_count(100_000) // segfault à la création du layout
```

- **Ce qui casse, second cas.** Les trois setters de `VkWriteDescriptorSet` partagent un seul compteur. `buffer_infos` avec 1 élément, suivi de `texel_buffer_views` avec 100 000, fait lire 100 000 `buffer_infos`. Segfault. Les mêmes programmes sans le second appel fonctionnent.
- **Correction proposée.** Rendre `descriptor_count` privé. Dans le layout, `descriptor_count(n)` remet `p_immutable_samplers` à nul. Dans `VkWriteDescriptorSet`, chaque setter remet les deux autres pointeurs à nul.
- **Cas voisin, déduit et non testé.** `VkDescriptorSetLayoutBindingFlagsCreateInfo` doit avoir autant d'éléments que le layout a de bindings. Rien ne le vérifie.

### S5. Les noms de layers et d'extensions sont des pointeurs bruts

**Mineur.** `1_0/vk_instance_create_info.rs:44`, `:50`, `1_0/vk_device_create_info.rs:38`.

- **Ce qui casse.** La documentation prévient que les chaînes doivent rester en vie, mais le compilateur ne le vérifie pas. Avec des `CString` déjà détruites, la création de l'instance échoue avec `VK_ERROR_EXTENSION_NOT_PRESENT` pour une extension pourtant présente.
- **Correction proposée.** Un type `#[repr(transparent)]` qui contient le pointeur et une durée de vie, construit à partir d'un `&'a CStr`. La disposition en mémoire ne change pas.

### S6. Afficher un GPU peut lire hors du nom

**Mineur.** `1_0/vk_physical_device_properties.rs:47`.

- **Ce qui casse.** `Display` utilise `CStr::from_ptr`, qui cherche un zéro final sans limite. `device_name` est public : rempli sans zéro, l'affichage déborde sur les champs suivants. Miri le confirme. Un pilote correct termine toujours le nom par un zéro.
- **Correction proposée.** `CStr::from_bytes_until_nul`, qui s'arrête à la fin du tableau. Une méthode `name()` sur les structures de propriétés éviterait aussi l'`unsafe` que chaque appelant écrit pour lire un nom.

### S7. Charger une bibliothèque est présenté comme sans risque

**Mineur.** `vk_library.rs:13`. Déduit à la lecture, pas testé sous Windows.

- **La règle.** Charger une bibliothèque exécute son code. C'est pourquoi `libloading::Library::new` est `unsafe`. Ici, `VkLibrary::new` accepte n'importe quel chemin dans une fonction sûre.
- **Ce qui peut arriver.** Avec le nom seul `vulkan-1.dll`, Windows cherche [d'abord dans le dossier du programme](https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-search-order), avant `System32`. Une fausse DLL posée à côté de l'exécutable serait chargée à la place de la vraie. Le risque est faible pour un projet personnel, plus sérieux pour un programme distribué.
- **Correction proposée.** Une fonction `VkLibrary::system()` qui connaît le nom selon le système et, sous Windows, se limite à `System32` avec [`LOAD_LIBRARY_SEARCH_SYSTEM32`](https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw). `new(path)` devient `unsafe`.

## Performance

Mesures sur la machine de test (4 cœurs, pilote lavapipe), avec 200 000 `vkCmdDrawIndexed` par série et la médiane de 30 séries. Elles donnent le coût du binding côté CPU, et ne disent rien d'un vrai GPU.

| Appel de `vkCmdDrawIndexed` | Release | Debug |
| --- | --- | --- |
| Pointeur de fonction brut | 23,0 à 23,4 ns | 29,5 à 34,0 ns |
| Binding, après `for_device` | 23,7 à 23,8 ns | 32,5 à 38,5 ns |
| Binding, par le relais du loader | 23,0 à 24,0 ns | 32,1 à 37,9 ns |

- **En release**, le wrapper ajoute moins de 1 ns, à la limite de ce que la mesure distingue. Le compilateur garde un simple appel de fonction.
- **En debug**, il ajoute 3 à 5 ns. Pour 10 000 dessins par image, cela fait 0,05 ms au plus : rien à changer.
- **`for_device`** ne montre pas de gain mesurable ici. Il reste nécessaire pour les fonctions du swapchain, et l'écart peut être différent sous Windows ou avec des layers.
- **Au démarrage**, `new`, `for_instance` et `for_device` prennent chacun 5 à 25 µs.
- **Pendant le rendu**, aucun wrapper de commande n'alloue de mémoire.

### P1. Le cache de pipelines n'est pas accessible

**Mineur.** `1_0/vk_vulkan.rs:562`. Déduit à la lecture.

- **Pourquoi.** `vk_create_graphics_pipelines` passe toujours un cache nul, et `vkCreatePipelineCache` manque au binding. Le moteur ne peut donc pas réutiliser la compilation des shaders d'un pipeline à l'autre, ni d'un lancement à l'autre. Certains pilotes ont leur propre cache, ce qui atténue le problème.
- **Correction proposée.** Un paramètre `pipeline_cache` tout de suite, puisqu'il change la signature. Les fonctions du cache peuvent attendre que core en ait besoin.

### P2. `tracing` compile des dépendances inutiles

**Mineur (temps de compilation).** `oxydoras-vulkan/Cargo.toml:12`.

- **Pourquoi.** La fonctionnalité `attributes` sert à `#[instrument]`, que le binding n'utilise pas. Elle ajoute 5 dépendances, dont `syn`.
- **Correction proposée.** `default-features = false, features = ["std"]`. Essayé dans une copie : le binding et ses tests compilent.

## Qualité de code

### Q1. Les messages d'erreur ne disent pas la cause

**Mineur.** `vk_load_error.rs:27`, `1_0/vk_constants.rs:75`.

- `VkLoadError` garde l'erreur de `libloading`, mais `source()` renvoie `None`. On lit « bibliothèque Vulkan introuvable » même si le fichier existe et que le chargement échoue pour une autre raison.
- `VkResult` s'affiche `VkResult(-6)` au lieu de `VK_ERROR_LAYER_NOT_PRESENT`. `VkFormat` a déjà une méthode `name()` : faire pareil.

### Q2. Les listes se lisent de deux façons

**Mineur.** `1_0/vk_vulkan.rs:452`, `:495`, et les fonctions de surface et de swapchain.

- Deux fonctions renvoient `Result<Vec<T>, VkResult>`. Les autres remplissent un `&mut Vec<T>` et renvoient un `VkResult`. Si le `Vec` n'était pas vide, les nouveaux éléments s'ajoutent aux anciens : un piège quand on recrée le swapchain.
- **Correction proposée.** `Result<Vec<T>, VkResult>` partout. Les deux `result.err().unwrap()` (`:461`, `:501`) disparaissent, et `?` devient utilisable.

### Q3. Le format `S8_UINT` est pris pour une couleur

**Mineur.** `1_0/vk_constants.rs:183`, `1_0/vk_image_memory_barrier.rs:41`.

- `has_stencil_component` oublie `VK_FORMAT_S8_UINT`, et `transition_layout` ne regarde le stencil que si le format a une profondeur. La barrière reçoit donc l'aspect `COLOR` au lieu de `STENCIL` (reproduit). Sans effet tant que le moteur n'utilise pas de stencil seul.

### Q4. Des fonctions utiles au moteur ne sont jamais appelées

**Mineur.** 21 fonctions n'apparaissent ni dans les tests ni dans l'exemple.

- Leur signature est vérifiée par l'outil Khronos, mais pas leur usage. Les plus importantes pour la suite sont celles des textures et des descripteurs : `vk_update_descriptor_sets`, `vk_cmd_bind_descriptor_sets`, `vk_create_sampler`, `vk_cmd_copy_buffer_to_image`.
- **Correction proposée.** Un test `011` qui dessine un rectangle texturé. Il servirait aussi d'exemple pour le chargement glTF.

### Q5. L'intégration continue ne lance ni clippy ni rustfmt

**Mineur.** `.github/workflows/tests-vulkan.yml`.

- Le formatage est bon aujourd'hui, et clippy signale 4 avertissements : deux `clone` inutiles (`1_0/vk_types.rs:166`, `:170`) et deux fonctions à plus de 7 paramètres, un nombre imposé par Vulkan.
- **Correction proposée.** Corriger les deux premiers, autoriser les deux autres avec `#[allow]`, puis ajouter `cargo fmt --check` et `cargo clippy -- -D warnings` à l'action. Les tests ne tournent que sous Linux : pour Windows, l'action vérifie seulement que l'exemple compile.

### Q6. Noms, liens et restes à nettoyer

**Mineur.**

- **Liens faux.** `vk_destroy_framebuffer` mène à `vkDestroyPipeline` (`1_0/vk_vulkan.rs:575`), `vk_queue_wait_idle` à `VkQueue` (`:659`), `vk_get_physical_device_queue_family_properties_2` à `vkGetPhysicalDeviceProperties2` (`vk_vulkan_1_1/vk_vulkan.rs:43`).
- **Noms différents de Vulkan.** `ExtensionProperties` et `AllocationCallbacks` sans `Vk`, `VkPipelineMultisampleCreateInfo` sans `State`, `vk_cmd_bind_vertex_buffer` au singulier.
- **Même nom partout.** Six structures s'appellent `VkVulkan`, et trois `VkExtension`. `VkVulkan10` ou `VkKhrSurface` se liraient mieux dans les erreurs du compilateur.
- **Inutilisés dans ce dépôt.** `VkHandleProxyTrait` (`1_0/vk_handle.rs:8`) et `ERR_EXTENT_IS_ZERO` (`1_0/vk_constants.rs:70`), un code d'erreur maison parmi ceux de Vulkan. À garder seulement si core s'en sert.
- **Valeur surprenante.** `VkClearValue::default()` est un gris destiné aux exemples (`1_0/vk_types.rs:194`), alors que `VkClearColorValue::default()` vaut zéro.
- **Commentaires.** Français et anglais se mélangent, et la plupart des blocs `unsafe` n'ont pas de `// SAFETY:`. Si S1 est retenu, les sections `# Safety` régleront l'essentiel.
- **README.** Celui de la racine tient en une phrase. Il manque ce qu'est le projet, comment le compiler et où trouver les tests.

## Ce qui a été vérifié, et ce qui ne l'a pas été

- **Exécuté :** compilation, tests, clippy, rustfmt, `cargo audit`, comparaison avec le registre Khronos 1.4.372, tests de chaînage sous Miri, et les reproductions citées. Outils : Rust 1.97, lavapipe d'Ubuntu 24.04.
- **Déduit à la lecture :** S7, P1, et le dernier point de S4.
- **Pas testé :** un vrai GPU, Windows, et l'exemple avec fenêtre.
- **Pas encore dans le dépôt :** core et alpha. Le streaming des ressources et les performances du rendu se jugeront avec eux.
