//! Les mesures de temps : où passe le temps d'une image, sur le CPU et sur le GPU.
//!
//! [`StatService`] reçoit les mesures, et [`Stats`] donne les résultats, une fois par seconde. Le moteur mesure déjà ses propres étapes, et le
//! render graph chacune de ses passes. Les panneaux lisent le tout dans `SceneView::frame.stats` : voir [`stats_window`](crate::rendering::debug::stats_window).
//!
//! Le jeu peut ajouter les siennes. Il crée le service, le donne au moteur avec
//! [`Application::with_stat_service`](crate::application::Application::with_stat_service), et en garde une copie :
//!
//! ```
//! use std::time::Duration;
//! use oxydoras_core::application::stats::StatService;
//!
//! let stats = StatService::default();
//! {
//!     let _timer = stats.scoped_timer("simulation::ennemis");
//!     // ... ce qu'il faut mesurer, jusqu'à la fin du bloc
//! }
//!
//! // Le moteur s'en charge à chaque image. Ici, une image d'une seconde.
//! stats.end_frame(Duration::from_secs(1));
//! assert_eq!(stats.latest().cpu[0].name, "simulation::ennemis");
//! ```
//!
//! Un nom avec `::` range une mesure sous une autre : `simulation::ennemis` est une partie de `simulation`.

mod stat_service;

pub use stat_service::{ScopedTimer, StatService};

use std::time::Duration;

/// Les mesures de la dernière seconde. Vide pendant la première.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stats {
    /// D'une image à la suivante, attente de l'écran comprise.
    pub frame: TimeStat,

    /// Ce que fait le CPU, dans l'ordre où les mesures sont apparues. Une étape est suivie de celles dont elle est faite.
    pub cpu: Vec<TimeStat>,

    /// Ce que fait le GPU : une mesure par passe du render graph, dans l'ordre. Vide s'il ne sait pas mesurer.
    pub gpu: Vec<TimeStat>,
}

impl Stats {
    /// Le nombre d'images par seconde. Zéro pendant la première seconde.
    pub fn frames_per_second(&self) -> f32 {
        if self.frame.average.is_zero() { 0.0 } else { 1.0 / self.frame.average.as_secs_f32() }
    }
}

/// Le temps pris par une étape dans une image. Si elle a tourné plusieurs fois dans la même image, ses durées s'additionnent.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TimeStat {
    pub name: String,
    pub average: Duration,
    /// L'image la plus lente : une saccade se voit ici, et pas dans la moyenne.
    pub worst: Duration,
}
