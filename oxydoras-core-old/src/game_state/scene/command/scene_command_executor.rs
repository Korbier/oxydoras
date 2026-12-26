use crate::game_state::scene::command::scene_command::SceneCommand;
use crate::game_state::scene::components::animation_player_component::AnimationPlayerComponent;
use crate::game_state::scene::components::model_component::MaterialOverrideComponent;
use crate::game_state::scene::components::visible_component::VisibilityComponent;
use crate::game_state::scene::scene::Scene;

pub struct SceneCommandExecutor;

impl SceneCommandExecutor {

    pub fn execute(scene: &mut Scene, commands: &mut Vec<SceneCommand>) {

        while let Some(command) = commands.pop() {
            match command {
                SceneCommand::EntityHide(entity) => {
                    if let Some(mut entity) = scene.ecs_world.get_mut::<VisibilityComponent>(entity) {
                        entity.visible = false;
                    }
                }
                SceneCommand::EntityShow(entity) => {
                    if let Some(mut entity) = scene.ecs_world.get_mut::<VisibilityComponent>(entity) {
                        entity.visible = true;
                    }
                }
                SceneCommand::AnimationSelect(entity, clip_index) => {
                    if let Some(mut player) = scene.ecs_world.get_mut::<AnimationPlayerComponent>(entity) {
                        player.select_clip(clip_index);
                    }
                }
                SceneCommand::MaterialSelect(entity, material_handle) => {
                    if let Some(mut material_override) = scene.ecs_world.get_mut::<MaterialOverrideComponent>(entity) {
                        material_override.handle = material_handle;
                    }
                }
            }
        }

    }

}