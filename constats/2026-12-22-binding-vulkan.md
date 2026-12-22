# Constat : relecture du binding Vulkan

| Date du constat | Commit relu | Répertoires vérifiés |
| --- | --- | --- |
| 2026-12-22 | [`c6bc579`](https://github.com/Korbier/oxydoras/commit/c6bc5790071d8428f8afd89c1b38012187d1a664) | `oxydoras-vulkan/` (tout le module, dont `binding/`) |

Les chemins partent de `oxydoras-vulkan/binding/`, et `1_0/` abrège `vk_vulkan_1_0/`. Les numéros de ligne correspondent au commit relu.

## Sommaire

- [Ce qui a été vérifié](#ce-qui-a-été-vérifié)
- [Sujet 1 : chargement de la bibliothèque](#sujet-1--chargement-de-la-bibliothèque)
- [Sujet 2 : pointeurs vers des données déjà détruites](#sujet-2--pointeurs-vers-des-données-déjà-détruites)
- [Sujet 3 : erreurs perdues](#sujet-3--erreurs-perdues)
- [Sujet 4 : signatures fausses](#sujet-4--signatures-fausses)
- [Sujet 5 : fonctions sûres qui peuvent sortir des limites](#sujet-5--fonctions-sûres-qui-peuvent-sortir-des-limites)
- [Mineur : types et noms](#mineur--types-et-noms)
- [Ce qui manque simplement](#ce-qui-manque-simplement)

## Ce qui a été vérifié

- 93 structures : taille, alignement et position de chaque champ identiques aux headers Khronos (x86-64 Linux).
- 844 constantes : toutes les valeurs présentes dans le header sont justes. Les autres sont surtout des noms différents (voir Mineur), dont les 51 de `vk_constants.rs` ont été vérifiées.
- 88 signatures de fonctions comparées : nombre de paramètres correct partout. Les écarts sont listés plus bas.
- Testé avec de fausses bibliothèques, sans GPU ni pilote Vulkan.

## Sujet 1 : chargement de la bibliothèque

- **Bloquant.** Les pointeurs de fonctions survivent à la bibliothèque : `vk_library.rs:17`, `vk_vulkan.rs:14`. Segfault reproduit sans aucun `unsafe` côté appelant.
- **Important.** `expect` si un symbole manque : `vk_library.rs:18`. Arrêt brutal avec un loader antérieur à Vulkan 1.3.
- **Important.** `get<T>` est une fonction sûre alors qu'elle accepte n'importe quel type `T` : `vk_library.rs:17`. Même chose pour `vk_get_instance_proc<T>` : `1_0/vk_vulkan.rs:764`.
- **Important.** `from_bytes_with_nul_unchecked` sur un `&[u8]` quelconque, dans une fonction sûre : `1_0/vk_vulkan.rs:798`. Sans zéro final, lecture hors limites. Prendre un `&CStr`.
- **Mineur.** L'erreur de chargement est perdue (`.ok()`) : `vk_library.rs:14`.
- **Mineur (performance).** Les fonctions de device passent par le relais du loader. `vkGetDeviceProcAddr` l'évite.

### Pourquoi les fonctions survivent à la bibliothèque

Un pointeur de fonction n'est valable que tant que la bibliothèque reste chargée. `libloading` renvoie un `Symbol` lié à la durée de vie de la bibliothèque, mais le `*` devant `vk_library.get(...)` en copie le pointeur brut, et ce lien disparaît. Si `VkLibrary` est détruite avant `VkVulkan`, l'appel suivant saute dans de la mémoire libérée.

### Correction proposée

`VkVulkan` devient propriétaire de la bibliothèque, et le chargement renvoie une erreur au lieu de paniquer.

```rust
pub struct VkVulkan {
    // ... les tables de fonctions, en champs privés
    _library: VkLibrary, // reste chargée aussi longtemps que les pointeurs
}

impl VkVulkan {
    pub fn new(library: VkLibrary) -> Result<Self, libloading::Error> { /* ... */ }
}

// Dans VkLibrary : `unsafe`, car rien ne vérifie que T est la bonne signature
pub(crate) unsafe fn get<T: Copy>(&self, symbol: &CStr) -> Result<T, libloading::Error> {
    unsafe { self.library.get::<T>(symbol.to_bytes_with_nul()) }.map(|s| *s)
}
```

Les tables doivent rester privées : une table publique pourrait être sortie de `VkVulkan`, puis utilisée après la fermeture de la bibliothèque.

## Sujet 2 : pointeurs vers des données déjà détruites

- **Bloquant.** `VkPipelineViewportStateCreateInfo::new` garde l'adresse de deux temporaires : `1_0/vk_pipeline_viewport_state_create_info.rs:25` et `:27`. Valeurs aléatoires constatées en debug et en release. Sans effet si viewport et scissor sont tous deux dynamiques.
- **Bloquant.** Les setters prennent une référence et n'en gardent que l'adresse : `1_0/vk_instance_create_info.rs:43`, `:48`, `:54`, `1_0/vk_application_info.rs:18`, `:28`, `1_0/vk_device_create_info.rs:24`, `:30`, `:36`. Le compilateur ne protège plus.
- `vk_chain.rs` décrit la bonne solution (durée de vie `'a`), mais n'est pas déclaré dans `mod.rs` et aucune structure ne porte encore `'a`.

## Sujet 3 : erreurs perdues

- **Important.** `two_step_call` ne reconnaît que `VK_INCOMPLETE` : `mod.rs:22`. Tout autre échec donne `Ok`, avec parfois des handles nuls. Le résultat du premier appel est ignoré, et la liste n'est pas raccourcie si le second appel renvoie moins d'éléments. `two_step_call_void` (`mod.rs:38`) ne raccourcit pas non plus.
- **Important.** `vk_create_graphics_pipelines` jette son `VkResult` : `1_0/vk_vulkan.rs:984`.
- **Mineur.** `vk_free_descriptor_sets` aussi : `1_0/vk_vulkan.rs:1321`.

## Sujet 4 : signatures fausses

- **Important.** 28 fonctions renvoient `void` en C mais sont déclarées avec un retour : 17 avec `VkVoidResult`, 11 avec `VkResult` (types à partir de `1_0/vk_vulkan.rs:252` et `vk_vulkan_1_1/vk_vulkan.rs:25`). La valeur lue est un reste de registre. C'est un comportement indéfini, même si cela passe en général sur x86-64.
- **Important.** `vkCmdWriteTimestamp` est chargée avec la signature de `vkCmdWriteTimestamp2` : `vk_vulkan_1_3/vk_vulkan.rs:19` et `:33`. Les étapes au-delà de 32 bits (`COPY`, `BLIT`, etc.) sont tronquées. Charger `vkCmdWriteTimestamp2` demande aussi d'activer `synchronization2`.

## Sujet 5 : fonctions sûres qui peuvent sortir des limites

- **Important.** Le nombre est passé à part de la slice : `1_0/vk_vulkan.rs:1054` (viewports), `:1061` (scissors), `:1230` (vertex buffers). Utiliser `len()`.
- **Important.** `vk_allocate_descriptor_sets` reçoit un seul handle, alors que Vulkan en écrit `descriptor_set_count` : `1_0/vk_vulkan.rs:1314`.
- **Important.** Tailles non vérifiées pour `vk_allocate_command_buffers` (`:1026`) et `vk_create_graphics_pipelines` (`:984`).

## Mineur : types et noms

- `VkOffset2D` et `VkOffset3D` en `u32`, signés en C (`i32`) : `1_0/vk_types.rs:60`, `:81`. Impossible d'exprimer un décalage négatif.
- `VkMemoryHeap.flags` utilise `VkMemoryPropertyFlags` au lieu de `VkMemoryHeapFlags` : `1_0/vk_types.rs:268`.
- `VkBufferCreateInfo.flags` utilise `VkBufferUsageFlags` au lieu de `VkBufferCreateFlags` : `1_0/vk_buffer_create_info.rs:13`.
- `1_0/vk_command_buffer_inheritance_info.rs:9` : la structure s'appelle `VkCommandPoolCreateInfo`, et `render_pass` / `frame_buffer` sont des pointeurs vers des handles au lieu de handles. `p_inheritance_info` a aussi le mauvais type : `1_0/vk_command_buffer_begin_info.rs:11`.
- `VK_BLEND_FACTOR_SRC_COLO` et `VK_BLEND_FACTOR_CONSTANT_COLO` : il manque le R final, `1_0/vk_constants.rs:851`, `:859`.
- Sept codes d'erreur sans `ERROR_` dans le nom (`VK_OUT_OF_HOST_MEMORY`, etc.) : `1_0/vk_constants.rs`, à partir de la ligne 53.
- `api_version` vaut 0 par défaut, ce que Vulkan traite comme 1.0 : `1_0/vk_application_info.rs:53`.
- `VkNonDispatchableHandle` est un pointeur : juste en 64 bits, faux en 32 bits. Un `compile_error!` hors 64 bits suffirait.

## Ce qui manque simplement

- `vk_extension` (déclaré dans `mod.rs:8`, utilisé pour `VkSharingMode`).
- Dans `Cargo.toml`, une section `[lib]` avec `path = "lib.rs"`, ou un dossier `src/`.
- Un `.gitignore` avec `/target`.
