//! La couche à utiliser en priorité : des objets prêts à l'emploi, bâtis sur les [wrappers](crate::wrappers).
//!
//! Un wrapper (`RawBuffer`) gère un seul objet Vulkan et laisse tous les réglages à l'appelant. Ici, un type (`Buffer`) peut
//! en posséder plusieurs, comme un buffer et sa mémoire, et fait les choix courants. Son wrapper reste accessible, par
//! exemple avec `Buffer::raw_buffer`, pour ce que toolkit ne propose pas.
//!
//! # Par où commencer
//!
//! 1. Créer un [`Context`](context::Context) : il crée l'instance et la surface de la fenêtre, choisit le GPU, puis crée le
//!    [`Device`](context::device::Device). Pendant le développement, il active aussi les validation layers.
//! 2. Sans fenêtre, faire ces étapes soi-même : `RawInstance`, puis
//!    [`DeviceSelector::select`](context::device_selector::DeviceSelector::select) et `Device::new`.
//! 3. Créer les ressources : [`Buffer`](buffer::Buffer), [`Image`](image::Image), [`ShaderModule`](shader_module::ShaderModule),
//!    `RawSampler`. Buffers et images se partagent de gros blocs de mémoire, gérés par VMA. Il choisit la mémoire selon l'usage
//!    et [`MemoryAccess`](crate::wrappers::MemoryAccess).
//! 4. Pour une fenêtre, créer un [`SwapChain`](swap_chain::SwapChain). À chaque frame : `acquire`, `submit`, `present`. Quand la
//!    fenêtre change, `recreate`.
//! 5. Décrire ce que lisent les shaders avec un [`DescriptorSetLayout`](descriptor_set::descriptor_set_layout::DescriptorSetLayout).
//!    Un [`DescriptorPool`](descriptor_set::descriptor_pool::DescriptorPool) fournit les
//!    [`DescriptorSet`](descriptor_set::DescriptorSet), où `link` place buffers et textures.
//! 6. Créer un [`PipelineLayout`](pipeline::pipeline_layout::PipelineLayout), puis un [`Pipeline`](pipeline::Pipeline) par façon
//!    de dessiner.
//! 7. Créer un [`CommandPool`](command::command_pool::CommandPool), et enregistrer les commandes dans les
//!    [`CommandBuffer`](command::command_buffer::CommandBuffer) qu'il fournit. Une [`Queue`](context::queue::Queue) du device
//!    les envoie au GPU.
//!
//! L'exemple `001_triangle_toolkit` d'`oxydoras-example` les enchaîne dans un petit programme. Les tests `014` à `019`, puis `022`
//! à `029`, montrent chaque étape séparément.
//!
//! # Durée de vie
//!
//! `new` crée, `Drop` détruit, et chaque objet garde en vie ceux dont il dépend. Il reste à attendre que le GPU ait fini avant
//! de laisser partir un objet qu'il utilise : voir la liste complète dans [`wrappers`](crate::wrappers).

pub mod buffer;
pub mod command;
pub mod context;
pub mod descriptor_set;
pub mod image;
pub mod image_resource;
pub mod pipeline;
pub mod shader_module;
pub mod swap_chain;
