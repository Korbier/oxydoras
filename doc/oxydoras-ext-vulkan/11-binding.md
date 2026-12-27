# 11. Le binding

[Sommaire](README.md) · Précédent : [Les wrappers](10-wrappers.md) · Suivant : [Liens utiles](12-liens.md)

Le module `binding` décrit Vulkan à Rust : ses fonctions, ses structures, ses constantes. Il est écrit à la main, au fur et à mesure des besoins. **Il est donc incomplet, et c'est normal.**

Un programme qui utilise toolkit n'appelle jamais ces fonctions. Cette page sert à comprendre ce qu'il y a dessous, et à ajouter ce qui manque.

## VkVulkan

Toutes les fonctions, rangées par version de Vulkan et par extension :

| Accès | Contenu | Disponible après |
| --- | --- | --- |
| `v1_0()` à `v1_4()` | Les fonctions de chaque version | `VkVulkan::new` |
| `khr_surface()`, `khr_win32_surface()`, `ext_debug_utils()` | Les extensions d'instance | `for_instance` |
| `khr_swapchain()` | L'extension de device | `for_device` |

Une extension absente donne une erreur `VkLoadError::Extension`. Les tables de fonctions sont vides pour `v1_2` et `v1_4` : le moteur n'en a pas encore besoin.

`for_device` renvoie un `VkVulkan` dont les fonctions mènent **directement au pilote**, sans passer par un relais. En debug, un avertissement signale un oubli. Les wrappers s'en occupent : `RawDevice::vulkan()` donne le bon.

```rust
use oxydoras_ext_vulkan::binding::constants::versions::VK_VERSION_1_3;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_application_info::VkApplicationInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_handle::VkHandle;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_instance_create_info::VkInstanceCreateInfo;
use oxydoras_ext_vulkan::binding::vk_library::VkLibrary;
use oxydoras_ext_vulkan::binding::vk_vulkan::VkVulkan;
use oxydoras_ext_vulkan::errors::vk_error::VkError;

/// Compte les GPU sans toolkit ni wrapper.
fn count_gpus() -> Result<usize, VkError> {
    let vulkan = VkVulkan::new(VkLibrary::system()?)?;

    // `info` ne garde que l'adresse d'`application` : le compilateur vérifie qu'elle vit assez longtemps.
    let application = VkApplicationInfo::default().application_name(c"compteur").api_version(VK_VERSION_1_3);
    let info = VkInstanceCreateInfo::default().application_info(&application);

    let mut instance = VkHandle::null();
    // SAFETY: la description est valide pendant l'appel.
    unsafe { vulkan.v1_0().vk_create_instance(&info, &mut instance) }.into_result()?;

    // SAFETY: l'instance vient d'être créée. Elle est détruite une seule fois, et plus rien ne s'en sert ensuite.
    let gpus = unsafe { vulkan.v1_0().vk_enumerate_physical_devices(&instance) };
    unsafe { vulkan.v1_0().vk_destroy_instance(&instance) };
    Ok(gpus?.len())
}
```

## Pourquoi unsafe

Vulkan ne vérifie presque rien. Un handle détruit mène à un comportement indéfini, pas à une erreur. Écrire `unsafe { … }`, c'est garantir toi-même les règles que le compilateur ne voit pas. Elles sont listées en tête de [`binding/mod.rs`](../../oxydoras-ext-vulkan/src/binding/mod.rs), et la section `# Safety` de chaque fonction ajoute les siennes.

## Les types

| Type | Rôle |
| --- | --- |
| `VkHandle` | Un objet *dispatchable* : instance, GPU, device, queue, command buffer |
| `VkNonDispatchableHandle` | Tous les autres : buffer, image, pipeline |
| `VkResult` | Le code de retour. Le compilateur avertit s'il est ignoré, et `into_result()` le change en `Result` |
| `VkXxxCreateInfo<'a>` | Une description. `'a` garantit que les données pointées vivent assez longtemps |
| `VkXxxFlags` | Des options à combiner avec `\|` |
| `VkName<'a>` | Un nom de layer ou d'extension |
| `VkBool32` | Un booléen sur 32 bits. `from_bool` et `as_bool` font la conversion |

### Étendre une structure

Vulkan ajoute des options à une structure en la chaînant à une autre, avec `p_next`. Ici, `push_next` n'accepte que les combinaisons permises : une erreur se voit à la compilation.

```rust
use oxydoras_ext_vulkan::binding::vk_vulkan_1_0::vk_device_create_info::VkDeviceCreateInfo;
use oxydoras_ext_vulkan::binding::vk_vulkan_1_3::vk_physical_device_dynamic_rendering_features::VkPhysicalDeviceDynamicRenderingFeatures;

let mut dynamic_rendering = VkPhysicalDeviceDynamicRenderingFeatures::enabled();
let info = VkDeviceCreateInfo::default().push_next(&mut dynamic_rendering);
```

## Ajouter une fonction

Prenons `vkCmdDispatch`, qui lance un compute shader. Sa [page officielle](https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdDispatch.html) donne sa signature en C :

```c
void vkCmdDispatch(VkCommandBuffer commandBuffer, uint32_t groupCountX, uint32_t groupCountY, uint32_t groupCountZ);
```

Elle date de Vulkan 1.0, donc tout se passe dans `vk_vulkan_1_0/vk_vulkan.rs`, en quatre ajouts :

```rust,ignore
// 1. Le type, copié de la signature C. Sans valeur de retour ici : ne pas en inventer une.
type VkCmdDispatch = unsafe extern "system" fn(command_buffer: *const u8, group_count_x: u32, group_count_y: u32, group_count_z: u32);

// 2. Le champ, dans `VkVulkan10`. `VkDeviceFn` car le premier paramètre est un command buffer.
vk_cmd_dispatch: VkDeviceFn<VkCmdDispatch>,

// 3. Le chargement, dans `new`. Le nom est celui de Vulkan, à la lettre près.
vk_cmd_dispatch: unsafe { loader.get_device(c"vkCmdDispatch")? },

// 4. La méthode, avec le lien vers la page officielle et sa section `# Safety`.
#[doc = "<https://docs.vulkan.org/refpages/latest/refpages/source/vkCmdDispatch.html>"]
/// # Safety
/// `command_buffer` est en cours d'enregistrement, hors d'un rendu, et un pipeline de calcul est lié.
///
/// Voir aussi le [contrat commun](crate::binding#contrat-commun).
pub unsafe fn vk_cmd_dispatch(&self, command_buffer: &VkHandle, x: u32, y: u32, z: u32) {
    unsafe { (self.vk_cmd_dispatch)(command_buffer.raw_ptr(), x, y, z) }
}
```

| Premier paramètre de la fonction | Champ | Chargement |
| --- | --- | --- |
| Device, queue ou command buffer | `VkDeviceFn<T>` | `loader.get_device(c"…")` |
| Instance, GPU, ou aucun | `T` | `loader.get(c"…")` |

Pour une fonction qui remplit une liste de taille inconnue, `two_step_call` fait les deux appels et renvoie un `Vec`.

## Ajouter une structure

Un fichier par structure, sur le modèle de [`vk_buffer_create_info.rs`](../../oxydoras-ext-vulkan/src/binding/vk_vulkan_1_0/vk_buffer_create_info.rs) :

- `#[repr(C)]`, et les champs dans le même ordre qu'en C. C'est ce qui rend la structure lisible par Vulkan ;
- `s_type` rempli par `Default`, avec la constante qui correspond ;
- les pointeurs et les tailles **privés**, remplis ensemble par une méthode qui prend une slice. Ils ne peuvent alors pas se contredire ;
- `'a` et `PhantomData` si elle contient un pointeur ;
- si elle en étend une autre, `impl_tagged_structure!` et `impl_extends!`.

Ajoute-la à [`toolkit::vk`](../../oxydoras-ext-vulkan/src/toolkit/vk.rs) si les utilisateurs de toolkit en ont besoin.

## Vérifier

Rust croit la signature sur parole : une erreur compile, puis lit n'importe quoi. L'outil [`verif-binding`](../../tools/verif-binding/README.md) compare le binding au registre officiel de Khronos. Lance-le après chaque ajout, depuis la racine du dépôt :

```sh
git clone --depth 1 --branch v1.4.372 https://github.com/KhronosGroup/Vulkan-Headers target/vulkan-headers
cargo run --manifest-path tools/verif-binding/Cargo.toml -- --registre target/vulkan-headers/registry/vk.xml --binding oxydoras-ext-vulkan/src/binding
```

Ajoute ensuite un test. Les tests [`000`](../../oxydoras-ext-vulkan/tests/000_instance.rs) à [`012`](../../oxydoras-ext-vulkan/tests/012_formats.rs) montrent le binding seul.
