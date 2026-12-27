# 03. Démarrage

[Sommaire](README.md) · Précédent : [À savoir](02-a-savoir.md) · Suivant : [Mémoire et ressources](04-memoire-et-ressources.md)

Avant de dessiner, il faut charger Vulkan, choisir un GPU et ouvrir une connexion avec lui, le *device*.

```mermaid
flowchart LR
    lib["VkLibrary"] --> vk["VkVulkan"] --> inst["Instance"]
    inst --> surf["Surface"]
    inst --> phys["PhysicalDevice"]
    phys --> sel["DeviceSelector"]
    surf --> sel
    sel --> dev["Device"] --> q["Queue"]
```

Avec une fenêtre, [`Context`](#context) fait tout à partir de `VkVulkan`. Sans fenêtre, il y a [trois appels à écrire](#sans-fenêtre).

## Charger Vulkan

`VkLibrary` charge la bibliothèque installée avec le pilote graphique, et `VkVulkan` y trouve les fonctions.

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::vk::{VkLibrary, VkVulkan};

fn load_vulkan() -> Result<VkVulkan, VkError> {
    Ok(VkVulkan::new(VkLibrary::system()?)?)
}
```

L'erreur la plus courante est un PC sans pilote Vulkan : `VkLoadError::Library`. `VkLibrary::new(chemin)` charge une autre bibliothèque. Elle est `unsafe`, car charger une bibliothèque exécute son code.

`VkVulkan` ne sert qu'à créer l'instance. Tu peux ensuite l'oublier : les objets gardent la bibliothèque chargée.

## Context

Ce qu'un programme avec fenêtre crée une seule fois : l'instance, la surface et le device.

```rust
use std::ffi::c_void;
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::device::DeviceDescription;
use oxydoras_ext_vulkan::toolkit::context::instance::DebuggerDescription;
use oxydoras_ext_vulkan::toolkit::context::surface::Surface;
use oxydoras_ext_vulkan::toolkit::context::{Context, ContextDescription};
use oxydoras_ext_vulkan::toolkit::vk::{KHR_WIN32_SURFACE_NAME, VkLibrary, VkName, VkVulkan};

/// # Safety
/// `hinstance` et `hwnd` sont valides, et la fenêtre reste ouverte tant que le `Context` et ses swapchains existent.
unsafe fn create_context(hinstance: *mut c_void, hwnd: *mut c_void) -> Result<Context, VkError> {
    let vulkan = VkVulkan::new(VkLibrary::system()?)?;

    let description = ContextDescription {
        application_name: c"mon programme",
        application_version: 1,
        surface_extensions: &[VkName::new(KHR_WIN32_SURFACE_NAME)],
        device: DeviceDescription::default(),
        // Pendant le développement seulement : les validation layers viennent du SDK Vulkan.
        debugger: cfg!(debug_assertions).then(DebuggerDescription::default),
    };

    // SAFETY: garanti par l'appelant.
    Context::new(&vulkan, &description, |instance| unsafe { Surface::from_win32(instance, hinstance, hwnd) })
}
```

`Context` ajoute lui-même les extensions `VK_KHR_surface` et `VK_KHR_swapchain`. Il donne ensuite `device()`, `surface()` et `instance()`.

Le swapchain n'en fait pas partie, car il change avec la fenêtre : voir [Fenêtre et frames](08-fenetre-et-frames.md).

Avec winit, `hinstance` et `hwnd` viennent de `window_handle()`. L'exemple [`2001_triangle_toolkit`](../../oxydoras-example/examples/2001_triangle_toolkit/renderer.rs) montre comment les lire.

## Sans fenêtre

Pour un test ou un calcul, crée les objets toi-même. Aucune surface, donc aucune extension.

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_ext_vulkan::toolkit::context::device_selector::DeviceSelector;
use oxydoras_ext_vulkan::toolkit::context::instance::{DebuggerDescription, Instance, InstanceDescription};
use oxydoras_ext_vulkan::toolkit::vk::{VkLibrary, VkVulkan};

fn create_device() -> Result<(Device, Instance), VkError> {
    let vulkan = VkVulkan::new(VkLibrary::system()?)?;

    let description = InstanceDescription {
        application_name: c"sans fenêtre",
        application_version: 1,
        extensions: &[],
        debugger: Some(DebuggerDescription::default()),
    };
    let instance = Instance::new(&vulkan, &description)?;

    let (physical_device, description) = DeviceSelector::select(&instance, None, &DeviceDescription::default())?;
    let device = Device::new(physical_device, &description)?;

    Ok((device, instance))
}
```

Garde l'`Instance` jusqu'à la fin. Le device n'en a pas besoin pour vivre, mais les messages s'arrêtent avec elle.

## Instance

La connexion entre ton programme et Vulkan. Elle active les extensions d'instance et, avec `debugger`, les validation layers. L'exemple précédent en crée une.

## DebuggerDescription

Dit quels messages de Vulkan recevoir. `DebuggerDescription::default()` prend les avertissements et les erreurs, et les envoie à [`tracing`](https://docs.rs/tracing).

**Sans abonné `tracing`, rien ne s'affiche.** Ton programme doit en installer un, une fois, au début de `main`. Avec le crate `tracing-subscriber` :

```rust,ignore
tracing_subscriber::fmt().init();
```

Pour recevoir plus de messages, par exemple quand Vulkan ne trouve pas une layer :

```rust
use oxydoras_ext_vulkan::toolkit::context::instance::DebuggerDescription;
use oxydoras_ext_vulkan::toolkit::vk::VkDebugUtilsMessageSeverityFlagBitsEXT;

fn chatty_debugger() -> DebuggerDescription {
    // Pas de `..Default::default()` ici : un des champs est privé.
    let mut debugger = DebuggerDescription::default();
    debugger.severities |= VkDebugUtilsMessageSeverityFlagBitsEXT::VK_DEBUG_UTILS_MESSAGE_SEVERITY_INFO_BIT_EXT;
    debugger
}
```

`DebuggerDescription::new(callback)` envoie les messages à ta propre fonction. Elle est `unsafe`, car Vulkan appelle cette fonction directement. Le test [`020_debugger.rs`](../../oxydoras-ext-vulkan/tests/020_debugger.rs) en montre une.

## Surface

Le lien entre Vulkan et une fenêtre. Il y a deux façons d'en créer une, toutes deux `unsafe` car le compilateur ne sait pas si la fenêtre reste ouverte :

| Fonction | Pour |
| --- | --- |
| `Surface::from_win32(instance, hinstance, hwnd)` | Une fenêtre Windows. Demande l'extension `KHR_WIN32_SURFACE_NAME` |
| `Surface::from_handle(instance, handle)` | Une surface créée par une autre bibliothèque. `Drop` la détruira |

La fenêtre doit vivre plus longtemps que la surface. Dans une structure, Rust détruit les champs dans l'ordre où ils sont écrits : place le rendu avant la fenêtre.

## PhysicalDevice

Un GPU du PC, et ce qu'il sait faire. Il ne crée rien, il renseigne.

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::instance::Instance;
use oxydoras_ext_vulkan::toolkit::context::physical_device::PhysicalDevice;

fn print_gpus(instance: &Instance) -> Result<(), VkError> {
    for physical_device in PhysicalDevice::enumerate(instance)? {
        let properties = physical_device.properties();
        println!("{} ({})", properties.name().to_string_lossy(), properties.device_type);
        println!("  texture la plus grande : {} pixels", properties.limits.max_image_dimension2d);
        println!("  bindless : {}", physical_device.supports_descriptor_indexing());
    }
    Ok(())
}
```

Une fois le device créé, `device.physical_device()` donne celui qui a été choisi. Ses limites servent par exemple à aligner des [décalages dynamiques](07-descriptor-sets.md#un-décalage-au-moment-du-dessin).

## DeviceSelector

Choisit le GPU : une carte graphique avant un GPU intégré, et seulement s'il propose tout ce que tu demandes. Il choisit aussi les familles de queues, et les écrit dans la description renvoyée. **Donne à `Device::new` cette description, pas la tienne.**

Une option demandée est obligatoire : aucun GPU ne la propose, et `select` échoue. Pour une option facultative, choisis d'abord le GPU, puis demande-lui :

```rust
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use oxydoras_ext_vulkan::toolkit::context::device::{Device, DeviceDescription};
use oxydoras_ext_vulkan::toolkit::context::device_selector::DeviceSelector;
use oxydoras_ext_vulkan::toolkit::context::instance::Instance;
use oxydoras_ext_vulkan::toolkit::context::surface::Surface;

fn create_device(instance: &Instance, surface: Option<&Surface>) -> Result<Device, VkError> {
    // Le moteur ne peut pas s'en passer.
    let required = DeviceDescription { use_bindless_descriptor: true, ..Default::default() };
    let (physical_device, mut description) = DeviceSelector::select(instance, surface, &required)?;

    // Un plus, si le GPU le propose.
    description.use_sampler_anisotropy = physical_device.supports_sampler_anisotropy();

    Device::new(physical_device, &description)
}
```

Avec une surface, ajoute l'extension `KHR_SWAPCHAIN_EXTENSION_NAME` à `extensions`. `Context` le fait pour toi, mais il traite toutes les options comme obligatoires.

## Device

La connexion ouverte avec un GPU. Presque tous les `new` de toolkit la demandent.

| Option de `DeviceDescription` | À activer pour |
| --- | --- |
| `use_bindless_descriptor` | [`DescriptorSetLayout::bindless`](07-descriptor-sets.md#bindless) |
| `use_sampler_anisotropy` | [`SamplerDescription::max_anisotropy`](04-memoire-et-ressources.md#sampler) |
| `use_multi_draw_indirect` | Plusieurs dessins par [`draw_indexed_indirect`](06-shaders-et-pipelines.md#dessin-indirect) |
| `use_draw_indirect_first_instance` | Un `first_instance` non nul dans ces dessins |
| `prefer_draw_indirect` | Les deux options précédentes, seulement si le GPU les propose : `Device::can_draw_indirect` donne la réponse |
| `extensions` | Les extensions de device, comme `EXT_MEMORY_BUDGET_NAME` |

Le device donne ses quatre queues : `graphic_queue()`, `transfer_queue()`, `compute_queue()` et `present_queue()`. `DeviceSelector` les place dans la même famille quand c'est possible, et c'est alors la même queue sous quatre noms. Voir [`Queue`](05-commandes.md#queue).

`wait_idle()` attend que le GPU ait tout fini. À appeler avant de fermer le programme, mais jamais à chaque frame : le CPU et le GPU s'attendraient l'un l'autre.

## Pour aller plus loin

- Tests : [`014_toolkit_device.rs`](../../oxydoras-ext-vulkan/tests/014_toolkit_device.rs), [`019_gpu_selection.rs`](../../oxydoras-ext-vulkan/tests/019_gpu_selection.rs), [`031_toolkit_only.rs`](../../oxydoras-ext-vulkan/tests/031_toolkit_only.rs)
- Vulkan : [`vkCreateInstance`](https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateInstance.html), [`vkCreateDevice`](https://docs.vulkan.org/refpages/latest/refpages/source/vkCreateDevice.html), [`VkPhysicalDeviceLimits`](https://docs.vulkan.org/refpages/latest/refpages/source/VkPhysicalDeviceLimits.html)
