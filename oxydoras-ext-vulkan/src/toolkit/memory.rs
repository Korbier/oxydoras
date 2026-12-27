//! La mémoire du GPU, vue de toolkit. VMA la répartit : voir [`Buffer`](crate::toolkit::buffer::Buffer) et
//! [`Image`](crate::toolkit::image::Image).

pub use crate::wrappers::MemoryAccess;

/// L'état d'une des mémoires du GPU, donné par [`Device::memory_budgets`](crate::toolkit::context::device::Device::memory_budgets).
pub use oxydoras_ext_vma::vma_types::VmaBudget as MemoryBudget;
