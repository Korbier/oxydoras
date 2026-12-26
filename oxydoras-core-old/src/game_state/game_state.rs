use std::time::Duration;
use crate::common::error::CoreError;
use crate::engine::engine_context::EngineContext;
use crate::frame::frame_context::{FrameContext};

pub trait GameState {

    fn on_enter(&mut self, engine: &mut EngineContext,) -> Result<(), CoreError>;

    fn on_exit(&mut self, engine: &mut EngineContext,) -> Result<(), CoreError>;

    fn input(&mut self, engine: &mut EngineContext, frame: &mut FrameContext,) -> Result<(), CoreError>;

    fn update(&mut self, engine: &mut EngineContext, frame: &mut FrameContext, dt: Duration,) -> Result<(), CoreError>;

    fn build_views(&mut self, frame: &mut FrameContext,) -> Result<(), CoreError>;

    fn execute_commands(&mut self, engine: &mut EngineContext, frame: &mut FrameContext,) -> Result<(), CoreError>;

    /// Si `true` (valeur par défaut), les états **en dessous** de celui-ci dans la pile ne reçoivent
    /// pas `update()` tant que cet état est actif — utile par exemple pour un menu pause qui doit
    /// geler la simulation du jeu derrière lui. Si `false`, l'état en dessous continue d'être mis à
    /// jour normalement (ex. un HUD ou un overlay qui ne doit pas interrompre le jeu).
    ///
    /// Par défaut à `true` (contrairement à `blocks_render_below`, par défaut à `false`) car le cas
    /// le plus courant d'empilement d'états (menu, dialogue, écran de chargement) est de vouloir
    /// geler ce qu'il y a en dessous, alors que le rendu de ce qui est en dessous reste visible par
    /// défaut (transparence/overlay).
    fn blocks_update_below(&self) -> bool {
        true
    }

    /// Si `true`, les états en dessous de celui-ci ne sont pas inclus dans `build_views()` (donc pas
    /// rendus). Si `false` (valeur par défaut), le rendu descend jusqu'à trouver un état bloquant ou
    /// le bas de la pile — ce qui permet par exemple à un menu pause de laisser voir le jeu derrière
    /// lui tout en gelant sa simulation (voir `blocks_update_below`).
    fn blocks_render_below(&self) -> bool {
        false
    }

}