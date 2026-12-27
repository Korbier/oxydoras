use std::time::Duration;
use tracing::trace;

/// Transforme le temps réel, irrégulier, en pas de simulation qui durent tous pareil.
///
/// Le jeu avance ainsi à la même vitesse sur toutes les machines. Selon la frame, il y a zéro, un ou plusieurs pas à simuler.
///
/// ```
/// use std::time::Duration;
/// use oxydoras_core::application::frame_clock::FrameClock;
///
/// let mut clock = FrameClock::new(Duration::from_millis(10));
/// assert_eq!(clock.advance(Duration::from_millis(25)), 2); // deux pas, et 5 ms gardées pour la suite
/// assert_eq!(clock.interpolation(), 0.5);
/// assert_eq!(clock.advance(Duration::from_millis(5)), 1);
/// ```
#[derive(Debug)]
pub struct FrameClock {
    step: Duration,
    /// Le temps écoulé qui n'a pas encore été simulé.
    accumulator: Duration,
}

impl Default for FrameClock {
    fn default() -> Self {
        Self::new(Self::DEFAULT_STEP)
    }
}

impl FrameClock {
    /// 60 pas par seconde.
    pub const DEFAULT_STEP: Duration = Duration::from_nanos(16_666_667);

    /// Au-delà, le jeu ralentit au lieu de courir après son retard. Sinon, quand simuler un pas prend plus de temps qu'il n'en
    /// représente, chaque frame demande plus de pas que la précédente, jusqu'au blocage.
    pub const MAX_STEPS_PER_FRAME: u32 = 5;

    /// # Panics
    ///
    /// Si `step` est nul : il en faudrait une infinité.
    pub fn new(step: Duration) -> Self {
        assert!(!step.is_zero(), "un pas de simulation ne peut pas être nul");
        Self { step, accumulator: Duration::ZERO }
    }

    /// Le nombre de pas à simuler pour cette frame. `elapsed` est le temps écoulé depuis la précédente.
    pub fn advance(&mut self, elapsed: Duration) -> u32 {
        let max_lag = self.max_elapsed();
        self.accumulator += elapsed;
        if self.accumulator > max_lag {
            trace!("Frame trop longue ({elapsed:.2?}) : retard ramené de {:.2?} à {max_lag:.2?}", self.accumulator);
            self.accumulator = max_lag;
        }

        let mut steps = 0;
        while self.accumulator >= self.step {
            self.accumulator -= self.step;
            steps += 1;
        }
        steps
    }

    /// Le temps que la simulation accepte de rattraper en une frame. Au-delà, il est oublié.
    pub fn max_elapsed(&self) -> Duration {
        self.step * Self::MAX_STEPS_PER_FRAME
    }

    /// La durée d'un pas.
    pub fn step(&self) -> Duration {
        self.step
    }

    /// Où se trouve la frame entre les deux derniers pas, de 0 à 1. Sert à afficher les objets entre leurs deux dernières positions :
    /// sans cela, ils avancent par à-coups quand l'écran est plus rapide que la simulation.
    pub fn interpolation(&self) -> f32 {
        self.accumulator.as_secs_f32() / self.step.as_secs_f32()
    }
}
