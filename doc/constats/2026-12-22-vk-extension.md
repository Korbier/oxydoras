# Constat : relecture de vk_extension

| Date du constat | Commit relu | Répertoires vérifiés |
| --- | --- | --- |
| 2026-12-22 | [`6d3e88e`](https://github.com/Korbier/oxydoras/commit/6d3e88e8e7f7ef4595ab26076c921784f5f84b00) | `oxydoras-vulkan/src/binding/vk_extension/` |

Les chemins partent de ce répertoire. Les numéros de ligne correspondent au commit relu.

## Sommaire

- [Ce qui a été vérifié](#ce-qui-a-été-vérifié)
- [Sujet 1 : adapter le module à main](#sujet-1--adapter-le-module-à-main)
- [Sujet 2 : surface et swapchain](#sujet-2--surface-et-swapchain)
- [Sujet 3 : messages de debug](#sujet-3--messages-de-debug)
- [Mineur : types et noms](#mineur--types-et-noms)
- [Déjà suivi ailleurs](#déjà-suivi-ailleurs)

## Ce qui a été vérifié

- **Compilation :** `main` ne compile pas avec ce module (voir sujet 1).
- **Registre Khronos 1.4.372 :** `tools/verif-binding` trouve 5 erreurs et 8 avertissements dans ce module. Ils sont repris ci-dessous, sauf `VK_RESERVED` (`vk_debug_utils/vk_flags.rs:7`), un nom maison sans conséquence. Les autres types, signatures et valeurs de constantes comparés sont justes.
- **Exécution :** dans une copie de travail, avec les adaptations minimales du sujet 1, le pilote logiciel lavapipe et les validation layers. Le messager de debug, les quatre requêtes de surface, la création et la destruction du swapchain, la liste des images et l'acquisition d'une image fonctionnent.
- **Pas testé :** la création d'une surface Win32 (pas de Windows ici, une surface sans fenêtre l'a remplacée), `vk_queue_present_khr`, et un vrai GPU.

## Sujet 1 : adapter le module à main

- **Bloquant.** Le module ne compile pas : `vk_debug_utils/vk_extension.rs:47`, `vk_khr_surface/vk_extension.rs:29`, `vk_khr_swapchain/vk_extension.rs:20`.
- **Bloquant.** Les fonctions de debug survivent à la bibliothèque : `vk_debug_utils/vk_extension.rs:19`. Segfault reproduit.
- **Bloquant.** `VkPresentInfoKHR`, `VkSwapchainCreateInfoKHR` et `VkDebugUtilsMessengerCreateInfoEXT` perdent la durée de vie de leurs pointeurs : `vk_khr_swapchain/vk_present_info_khr.rs:7`, `vk_khr_swapchain/vk_swapchain_create_info_khr.rs:16`, `vk_debug_utils/vk_debug_utils_messenger_create_info_ext.rs:12`.
- **Mineur (performance).** Chaque appel recherche sa fonction par son nom : `vk_khr_swapchain/vk_extension.rs:102` et `:113`.

### Pourquoi il ne compile pas

Le module a été écrit avant les corrections du chargement. Il y a 13 erreurs, puis 26 autres une fois les premières corrigées. Trois changements suffisent :

| Avant | Maintenant |
| --- | --- |
| `vk_vulkan.vk_vulkan_1_0` | `vk_vulkan.v1_0()` |
| `b"vkCreateSwapchainKHR\0"` | `c"vkCreateSwapchainKHR"` |
| `vk_get_instance_proc` rend la fonction | elle rend un `Result`, et l'appel est `unsafe` |

Le `Result` compte : si l'extension n'a pas été activée à la création de l'instance ou du device, la fonction est introuvable. Avec `unwrap()`, le moteur s'arrêterait (reproduit avec `VK_EXT_debug_utils`).

### Pourquoi la table de debug survit à la bibliothèque

La règle est celle du premier constat : une adresse de fonction n'est valable que tant que la bibliothèque est chargée. `VkExtension` copie deux adresses et ne garde aucun lien avec `VkVulkan`. Si `VkVulkan` est détruit avant l'appel à `destroy`, le programme saute dans de la mémoire libérée.

### Pourquoi les structures sont concernées

`vk_queue_present_khr` est une fonction sûre, mais elle suit des pointeurs publics (`p_swapchains`, `p_image_indices`, `p_wait_semaphores`). Si l'un vise une variable déjà détruite, Vulkan lit n'importe quoi et le compilateur ne dit rien. C'est le problème de l'issue #10, déjà réglé pour le reste du binding.

### Correction proposée

Charger chaque extension une seule fois, dans une table privée rangée dans `VkVulkan`. Il reste ainsi une seule structure à transporter, et les tables ne peuvent plus survivre à la bibliothèque.

```rust
// Exemple d'utilisation, noms à choisir
let swapchain = vulkan.khr_swapchain()?; // erreur claire si l'extension n'est pas activée
swapchain.vk_queue_present(&queue, &present_info);
```

- Les fonctions de surface et de debug se chargent avec l'instance. Celles du swapchain se chargent avec le device, dans `for_device`, ce qui évite aussi le relais du loader.
- Les structures reçoivent `'a`, des pointeurs privés et des setters, comme les autres. `impl_tagged_structure!` et `impl_extends!` les déclarent pour `push_next`.
- La recherche par nom coûte environ 0,5 µs ici, donc 1 µs par image affichée. Ce n'est pas un problème de vitesse en soi : le gain est surtout d'avoir l'erreur au démarrage et non pendant le rendu.

## Sujet 2 : surface et swapchain

- **Important.** Le `hinstance` reçoit le handle de la fenêtre : `vk_khr_surface/vk_extension.rs:27`.
- **Important.** `old_swapchain` a le mauvais type : `vk_khr_swapchain/vk_swapchain_create_info_khr.rs:34`.
- **Important.** Les valeurs par défaut du swapchain sont invalides : `vk_khr_swapchain/vk_swapchain_create_info_khr.rs:50`, `:53` à `:55`.
- **Important.** `#[repr(C)]` manque sur `VkSurfaceFormatKHR` : `vk_khr_surface/vk_surface_format_khr.rs:5`.

### Le hinstance

`VkWin32SurfaceCreateInfoKHR::from(window_handle, window_handle)` passe deux fois la fenêtre. Vulkan demande un `HINSTANCE` valide, celui du programme. Un pilote qui ne s'en sert pas ne dira rien, un autre peut échouer.

**Correction :** recevoir les deux handles séparément. `raw-window-handle` fournit la fenêtre et, en option, le `hinstance`. S'il est absent, `GetModuleHandleW(null)` donne celui du programme.

### old_swapchain

Ce champ sert à recréer le swapchain quand la fenêtre change de taille. Un swapchain est un `VkNonDispatchableHandle`, or le champ est un `VkHandle` : on ne peut pas y mettre l'ancien sans conversion à la main. **Correction :** changer le type.

### Les valeurs par défaut

Avec `default()`, complété seulement par la surface, le format, la taille et l'usage, les validation layers signalent `preTransform` et `compositeAlpha` à zéro, et un partage `CONCURRENT` sans liste de familles de queues.

**Correction :**

- `image_sharing_mode` : `EXCLUSIVE`, le bon choix avec une seule queue.
- `present_mode` : `FIFO`, le seul mode garanti partout. `IMMEDIATE` manque sur certaines machines, dont le pilote de test.
- `pre_transform` : `IDENTITY`, à remplacer par `current_transform` de la surface.
- `composite_alpha` : `OPAQUE`.

### VkSurfaceFormatKHR

Vulkan écrit directement dans un tableau de ces structures. Sans `#[repr(C)]`, Rust peut échanger `format` et `color_space`. Le résultat est juste avec le compilateur actuel, mais rien ne le garantit.

## Sujet 3 : messages de debug

- **Important.** L'échec de `vkCreateDebugUtilsMessengerEXT` est perdu : `vk_debug_utils/vk_extension.rs:54`. Le moteur tourne alors sans messages de validation, et rien ne l'indique. Renvoyer un `Result`.
- **Important.** Le callback utilise `println!`, qui panique si la sortie standard est fermée : `vk_debug_utils/vk_extension.rs:103`. Une panique ne peut pas traverser une fonction `extern "system"` : le programme est tué. Reproduit en branchant la sortie sur `head`.
- **Mineur.** Les messages de création et de destruction de l'instance sont perdus : `vk_debug_utils/vk_extension.rs:40`. Le messager n'existe qu'après la première et doit être détruit avant la seconde.

### Correction proposée

- Remplacer `println!` par `tracing`, déjà dans les dépendances, avec un niveau par gravité : `error!`, `warn!`, `info!`. L'application choisit alors ce qu'elle affiche.
- Retirer `INFO` des gravités par défaut, ou le laisser au filtre de `tracing` : le loader envoie des dizaines de lignes à chaque démarrage.
- Déclarer `VkDebugUtilsMessengerCreateInfoEXT` comme extension de `VkInstanceCreateInfo` avec `impl_extends!`, puis l'ajouter avec `push_next`. Vulkan l'utilise pendant `vkCreateInstance` et `vkDestroyInstance`.

## Mineur : types et noms

- `VkSharingMode` n'a pas `#[repr(transparent)]`, alors qu'il est passé à Vulkan : `vk_khr_swapchain/vk_types.rs:9`. Il appartient aussi à Vulkan 1.0, pas au swapchain : `VkBufferCreateInfo` et `VkImageCreateInfo` vont le chercher dans l'extension. Le déplacer dans `vk_vulkan_1_0`.
- Six constantes n'ont pas le préfixe `VK_STRUCTURE_TYPE_` : `vk_debug_utils/vk_types.rs:4` à `:8`, `vk_khr_surface/vk_types.rs:4`. Leurs valeurs sont justes. Les renommer retire 2 erreurs et 6 avertissements de l'action GitHub.
- `vkQueuePresentKHR` prend un `*const VkPresentInfoKHR`, pas `*mut` : `vk_khr_swapchain/vk_extension.rs:112`. Le wrapper peut donc recevoir une référence simple.
- `vk_get_physical_device_surface_support_khr` écrit dans un `*mut u32` : `vk_khr_surface/vk_extension.rs:63`. Avec `&mut VkBool32`, elle n'aurait plus besoin d'être `unsafe`.
- `vk_create_surface_khr` ne crée que des surfaces Windows : `vk_khr_surface/vk_extension.rs:13`. `vk_create_win32_surface_khr` serait plus clair, et laisserait la place aux autres systèmes.

## Déjà suivi ailleurs

La liste des formats, des modes de présentation et des images du swapchain passe par `two_step_call`. Une surface perdue (`VK_ERROR_SURFACE_LOST_KHR`) y donne donc `Ok` avec une liste fausse. C'est l'issue #12.
