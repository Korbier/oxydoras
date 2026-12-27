//! Exemple : faire avancer le jeu à la même vitesse sur toutes les machines.

use std::time::Duration;

use oxydoras_core::application::frame_clock::FrameClock;

const STEP: Duration = Duration::from_millis(10);

#[test]
fn waits_until_a_step_is_due() {
    let mut clock = FrameClock::new(STEP);
    assert_eq!(clock.advance(Duration::from_millis(4)), 0);
    assert_eq!(clock.advance(Duration::from_millis(4)), 0);
    assert_eq!(clock.advance(Duration::from_millis(7)), 1); // 15 ms en tout : un pas, et la moitié du suivant
    assert_eq!(clock.interpolation(), 0.5);
}

#[test]
fn simulates_the_same_time_at_any_frame_rate() {
    // Une seconde d'affichage, à des cadences différentes : toujours 100 pas de 10 ms.
    for frames_per_second in [25, 50, 100, 1000] {
        let mut clock = FrameClock::new(STEP);
        let steps: u32 = (0..frames_per_second).map(|_| clock.advance(Duration::from_secs(1) / frames_per_second)).sum();
        assert_eq!(steps, 100, "à {frames_per_second} images par seconde");
    }
}

#[test]
fn gives_up_catching_up_after_a_long_freeze() {
    let mut clock = FrameClock::new(STEP);
    assert_eq!(clock.advance(Duration::from_secs(60)), FrameClock::MAX_STEPS_PER_FRAME);

    // Ce qui avance à chaque image doit suivre la même limite : le moteur l'applique à `FrameContext::elapsed`.
    assert_eq!(clock.max_elapsed(), STEP * FrameClock::MAX_STEPS_PER_FRAME);

    // Le retard est oublié, pas reporté sur la frame suivante.
    assert_eq!(clock.advance(STEP), 1);
}

#[test]
#[should_panic(expected = "nul")]
fn rejects_an_empty_step() {
    FrameClock::new(Duration::ZERO);
}
