# 12. Liens utiles

[Sommaire](README.md) · Précédent : [Le binding](11-binding.md)

La plupart de ces pages sont en anglais.

## Apprendre Vulkan

| Lien | Pour |
| --- | --- |
| [Tutoriel de Khronos](https://docs.vulkan.org/tutorial/latest/00_Introduction.html) | Apprendre pas à pas, du triangle au moteur. En C++, avec le dynamic rendering comme ici |
| [Exemples de synchronisation](https://docs.vulkan.org/guide/latest/synchronization_examples.html) | Trouver la bonne barrière pour chaque situation |
| [Réutiliser les sémaphores du swapchain](https://docs.vulkan.org/guide/latest/swapchain_semaphore_reuse.html) | Comprendre pourquoi il y en a un par image |
| [Exemples de Khronos](https://docs.vulkan.org/samples/latest/samples/extensions/README.html) | Voir des techniques plus avancées |

Correspondance entre le tutoriel et cette documentation :

| Tutoriel | Ici |
| --- | --- |
| [Dynamic rendering](https://docs.vulkan.org/tutorial/latest/03_Drawing_a_triangle/02_Graphics_pipeline_basics/03_Dynamic_rendering.html) | [Pipeline](06-shaders-et-pipelines.md#pipeline) |
| [Rendering and presentation](https://docs.vulkan.org/tutorial/latest/03_Drawing_a_triangle/03_Drawing/02_Rendering_and_presentation.html), [Frames in flight](https://docs.vulkan.org/tutorial/latest/03_Drawing_a_triangle/03_Drawing/03_Frames_in_flight.html) | [Fenêtre et frames](08-fenetre-et-frames.md) |
| [Staging buffer](https://docs.vulkan.org/tutorial/latest/04_Vertex_buffers/02_Staging_buffer.html) | [Remplir un buffer réservé au GPU](04-memoire-et-ressources.md#remplir-un-buffer-réservé-au-gpu) |
| [Descriptor layout](https://docs.vulkan.org/tutorial/latest/05_Uniform_buffers/00_Descriptor_set_layout_and_buffer.html), [pool and sets](https://docs.vulkan.org/tutorial/latest/05_Uniform_buffers/01_Descriptor_pool_and_sets.html) | [Descriptor sets](07-descriptor-sets.md) |

## Consulter

| Lien | Pour |
| --- | --- |
| [Spécification](https://docs.vulkan.org/spec/latest/) | La règle exacte, et les identifiants `VUID-…` des validation layers |
| Pages de référence | Une fonction ou une structure. L'adresse se devine : `https://docs.vulkan.org/refpages/latest/refpages/source/` suivi du nom et de `.html`, comme [`vkCmdDraw`](https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdDraw.html) |
| [Formats](https://docs.vulkan.org/spec/latest/chapters/formats.html) | La liste des formats d'image |
| [vulkan.gpuinfo.org](https://vulkan.gpuinfo.org/) | Ce que propose chaque GPU : options, extensions, limites |

## Outils

| Lien | Pour |
| --- | --- |
| [SDK Vulkan](https://vulkan.lunarg.com/) | Validation layers, Vulkan Configurator, `glslangValidator` |
| [RenderDoc](https://renderdoc.org/) | Capturer une frame et examiner chaque dessin |
| [Validation layers](https://github.com/KhronosGroup/Vulkan-ValidationLayers) | Leur documentation, dont la [validation de la synchronisation](https://github.com/KhronosGroup/Vulkan-ValidationLayers/blob/main/docs/syncval_usage.md) |
| [Vulkan Memory Allocator](https://github.com/GPUOpen-LibrariesAndSDKs/VulkanMemoryAllocator) | La bibliothèque qui répartit la mémoire du GPU |
| [Vulkan-Headers](https://github.com/KhronosGroup/Vulkan-Headers) | Le registre officiel, auquel le binding est comparé |

## Rust

| Lien | Pour |
| --- | --- |
| [`tracing`](https://docs.rs/tracing) et [`tracing-subscriber`](https://docs.rs/tracing-subscriber) | Afficher les messages de Vulkan |
| [`winit`](https://docs.rs/winit) | Ouvrir une fenêtre |
| [`bitflags`](https://docs.rs/bitflags) | Les opérations possibles sur les types `…Flags` |
