//! Le render graph : enchaîner plusieurs passes, où l'une dessine une image que la suivante relit.
//!
//! Une passe est un objet qui implémente [`Pass`]. Elle dit ce qu'elle lit et ce qu'elle écrit, et le [`RenderGraph`] fait le reste : créer les
//! images, les adapter à la fenêtre, faire attendre une passe quand elle lit le travail d'une autre, et effacer une image avant sa première
//! écriture.
//!
//! ```text
//! ScenePass ──▶ scène ──▶ FullScreenPass ──▶ fenêtre
//! ```
//!
//! Les passes s'exécutent dans l'ordre où elles sont ajoutées. Le graphe ne les trie pas : le code se lit dans l'ordre où le GPU l'exécute.
//!
//! Les passes fournies par le moteur sont dans [`passes`](crate::rendering::passes).

mod gpu_timers;
mod images;
mod pass;
mod render_graph;

pub(super) use gpu_timers::GpuTimers;
pub use images::GraphImage;
pub use pass::{Pass, PassFrame};
pub use render_graph::RenderGraph;
