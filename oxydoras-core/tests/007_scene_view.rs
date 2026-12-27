//! Exemple : montrer au rendu ce que contient le jeu.
//!
//! Chaque état visible complète la vue de la frame. Le `Renderer` la reçoit dans `RenderFrame::view`.

use std::time::Duration;

use oxydoras_core::error::{CoreError, GameError};
use oxydoras_core::application::game_state::{FrameContext, GameState, GameStateCommands, GameStateManager};
use oxydoras_core::glam::Vec3;
use oxydoras_core::scene::{Cameras, SceneView};

const STEP: Duration = Duration::from_millis(10);

/// Un train filmé de l'intérieur : la caméra avance d'un mètre à chaque pas de simulation.
#[derive(Default)]
struct Train {
    previous: f32,
    current: f32,
    /// Ce qui se pose dessus à la prochaine frame.
    next: Option<Box<dyn GameState>>,
}

impl GameState for Train {
    fn input(&mut self, _: &FrameContext, commands: &mut GameStateCommands) -> Result<(), GameError> {
        if let Some(state) = self.next.take() {
            commands.push(state);
        }
        Ok(())
    }

    fn update(&mut self, _: Duration, _: &mut GameStateCommands) -> Result<(), GameError> {
        self.previous = self.current;
        self.current += 1.0;
        Ok(())
    }

    fn build_view(&mut self, interpolation: f32, view: &mut SceneView) -> Result<(), GameError> {
        view.cameras.main_mut().position = Vec3::X * (self.previous + (self.current - self.previous) * interpolation);
        Ok(())
    }
}

/// Un état posé sur le train, qui ne montre rien lui-même.
struct Overlay {
    blocks_update_below: bool,
    blocks_render_below: bool,
}

impl GameState for Overlay {
    fn blocks_update_below(&self) -> bool {
        self.blocks_update_below
    }

    fn blocks_render_below(&self) -> bool {
        self.blocks_render_below
    }
}

/// Fait avancer le train de deux pas, puis pose un état dessus.
fn train_below(next: Box<dyn GameState>) -> Result<GameStateManager, CoreError> {
    let mut states = GameStateManager::new(Box::new(Train { next: Some(next), ..Default::default() }))?;
    states.update(STEP)?;
    states.update(STEP)?;
    states.input(&FrameContext::default())?;
    Ok(states)
}

fn camera_x(states: &mut GameStateManager, interpolation: f32) -> Result<f32, CoreError> {
    Ok(states.build_view(interpolation)?.cameras.main().position.x)
}

#[test]
fn shows_a_moving_state_between_two_steps() -> Result<(), CoreError> {
    let mut states = GameStateManager::new(Box::new(Train::default()))?;
    states.update(STEP)?;
    states.update(STEP)?;

    assert_eq!(camera_x(&mut states, 0.0)?, 1.0);
    assert_eq!(camera_x(&mut states, 0.5)?, 1.5);
    Ok(())
}

#[test]
fn keeps_a_paused_game_visible_and_still() -> Result<(), CoreError> {
    let mut states = train_below(Box::new(Overlay { blocks_update_below: true, blocks_render_below: false }))?;

    // L'horloge continue pendant la pause, mais le train ne doit pas trembler.
    for interpolation in [0.0, 0.7, 0.3] {
        states.update(STEP)?;
        assert_eq!(camera_x(&mut states, interpolation)?, 2.0);
    }
    Ok(())
}

#[test]
fn shows_the_game_below_a_score() -> Result<(), CoreError> {
    let mut states = train_below(Box::new(Overlay { blocks_update_below: false, blocks_render_below: false }))?;

    // Le train avance encore : il est toujours affiché entre deux pas.
    states.update(STEP)?;
    assert_eq!(camera_x(&mut states, 0.5)?, 2.5);
    Ok(())
}

#[test]
fn hides_what_is_below_a_full_screen() -> Result<(), CoreError> {
    let mut states = train_below(Box::new(Overlay { blocks_update_below: true, blocks_render_below: true }))?;
    assert_eq!(states.build_view(0.5)?.cameras, Cameras::default());
    Ok(())
}

#[test]
fn passes_on_the_errors_of_a_state() -> Result<(), CoreError> {
    struct Broken;

    impl GameState for Broken {
        fn build_view(&mut self, _: f32, _: &mut SceneView) -> Result<(), GameError> {
            Err("carte introuvable".into())
        }
    }

    let mut states = GameStateManager::new(Box::new(Broken))?;
    assert!(matches!(states.build_view(0.0), Err(CoreError::Game { cause }) if cause.to_string() == "carte introuvable"));
    Ok(())
}

/// La vue pourra partir un jour dans un thread de rendu : elle ne garde aucun lien avec le jeu.
#[test]
fn can_be_sent_to_another_thread() {
    fn check<T: Send + 'static>() {}
    check::<SceneView>();
}
