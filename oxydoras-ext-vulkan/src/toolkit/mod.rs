//! La couche à utiliser en priorité : des objets prêts à l'emploi, bâtis sur les wrappers.
//!
//! Un wrapper (`RawBuffer`) gère un seul objet Vulkan et laisse tous les réglages à l'appelant. Ici, un type (`Buffer`) peut
//! en posséder plusieurs, comme un buffer et sa mémoire, et fait les choix courants.
//!
//! Les autres crates n'ont besoin que de ce module : les types de Vulkan utiles sont dans [`vk`], et les wrappers sont privés. La
//! feature `low-level` les rend publics, pour les tests d'`oxydoras-ext-vulkan`. La méthode `raw()` donne le wrapper d'un objet :
//! ailleurs que dans ces tests, c'est le signe qu'il manque quelque chose à toolkit.
//!
//! La documentation complète, avec un exemple par objet, est dans `doc/oxydoras-ext-vulkan`.
//!
//! # Par où commencer
//!
//! 1. Créer un [`Context`](context::Context) : il crée l'instance et la surface de la fenêtre, choisit le GPU, puis crée le
//!    [`Device`](context::device::Device). Pendant le développement, il active aussi les validation layers.
//! 2. Sans fenêtre, faire ces étapes soi-même : [`Instance`](context::instance::Instance), puis
//!    [`DeviceSelector::select`](context::device_selector::DeviceSelector::select) et `Device::new`.
//! 3. Créer les ressources : [`Buffer`](buffer::Buffer), [`Image`](image::Image), [`ShaderModule`](pipeline::shader_module::ShaderModule),
//!    [`Sampler`](image::sampler::Sampler). Buffers et images se partagent de gros blocs de mémoire, gérés par
//!    VMA. Il choisit la mémoire selon l'usage et [`MemoryAccess`](memory::MemoryAccess).
//! 4. Pour une fenêtre, créer un [`SwapChain`](swap_chain::SwapChain). À chaque frame : `acquire`, `submit`, `present`. Quand la
//!    fenêtre change, `recreate`.
//! 5. Décrire ce que lisent les shaders avec un [`DescriptorSetLayout`](descriptor_set::descriptor_set_layout::DescriptorSetLayout).
//!    Un [`DescriptorPool`](descriptor_set::descriptor_pool::DescriptorPool) fournit les
//!    [`DescriptorSet`](descriptor_set::DescriptorSet), où `link` place buffers et textures.
//! 6. Créer un [`PipelineLayout`](pipeline::pipeline_layout::PipelineLayout), puis un [`Pipeline`](pipeline::Pipeline) par façon
//!    de dessiner.
//! 7. Créer un [`CommandPool`](command::command_pool::CommandPool), et enregistrer les commandes dans les
//!    [`CommandBuffer`](command::command_buffer::CommandBuffer) qu'il fournit. Une [`Queue`](context::queue::Queue) du device
//!    les envoie au GPU. Une [`Fence`](sync::fence::Fence) dit au CPU quand il a fini, et un
//!    [`Semaphore`](sync::semaphore::Semaphore) fait attendre un envoi par un autre.
//!
//! L'exemple `2001_triangle_toolkit` d'`oxydoras-example` les enchaîne dans un petit programme. Les tests `014` à `019`, puis `022`
//! à `032`, montrent chaque étape séparément.
//!
//! # Durée de vie
//!
//! `new` crée, `Drop` détruit, et chaque objet garde en vie ceux dont il dépend. L'ordre de destruction n'a donc
//! pas d'importance.
//!
//! # Ce qui reste à l'appelant
//!
//! Le compilateur ne peut pas vérifier ces points. Les validation layers les signalent pendant l'exécution :
//!
//! - attendre que le GPU ait fini, avec une `Fence` ou `Device::wait_idle`, avant de laisser partir un objet qu'il utilise ;
//! - ne combiner que des objets du même device ;
//! - donner des descriptions permises par Vulkan et par le GPU : tailles, formats, extensions activées ;
//! - donner du SPIR-V valide à `ShaderModule` et à `Pipeline`, qui ne vérifient que son en-tête.

pub mod buffer;
pub mod command;
pub mod context;
pub mod descriptor_set;
pub mod image;
pub mod memory;
pub mod pipeline;
pub mod swap_chain;
pub mod sync;
pub mod timestamp_pool;
pub mod vk;
