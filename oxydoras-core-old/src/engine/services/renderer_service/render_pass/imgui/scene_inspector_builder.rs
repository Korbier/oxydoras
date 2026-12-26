use imgui::{Id, TableColumnFlags, TableColumnSetup, TableFlags, Ui, WindowFlags};
use crate::common::resources::Resources;
use crate::engine::services::renderer_service::render_pass::imgui::gui_builders::{GameStateGuiBuilder};
use crate::frame::frame_context::FrameContext;
use crate::game_state::scene::command::scene_command::SceneCommand;

pub struct SceneInspectorBuilder;

impl SceneInspectorBuilder {

    pub fn build() -> Box<GameStateGuiBuilder> {
        Box::new(|client_context, frame_context, ui| {
            SceneInspectorBuilder::raw_build(client_context, frame_context, ui);
        })
    }

    pub fn raw_build(_client_context: &mut Resources, frame_context: &mut FrameContext, ui: &Ui) {
        let available = ui.io().display_size;
        ui.window("Scene Inspector")
            .flags(WindowFlags::NO_COLLAPSE | WindowFlags::NO_SCROLLBAR)
            .size([available[0] - 220.0 - 10.0, available[1] - 20.0], imgui::Condition::FirstUseEver)
            .position([220.0, 10.0], imgui::Condition::FirstUseEver)
            .build(|| {

                if let Some(scene_view) = &frame_context.scene_views.first() {

                    if ui.collapsing_header(format!("Models : {:>}", scene_view.models.len()), imgui::TreeNodeFlags::empty()) {
                        if let Some(table) = ui.begin_table_with_flags("models", 5, TableFlags::BORDERS | TableFlags::ROW_BG | TableFlags::SIZING_STRETCH_SAME) {

                            ui.table_setup_column_with(TableColumnSetup { name: "ECS Id.", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 80.0, user_id: Id::default(), }, );
                            ui.table_setup_column_with(TableColumnSetup { name: "Model", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 160.0, user_id: Id::default(), }, );
                            ui.table_setup_column_with(TableColumnSetup { name: "Animation", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 220.0, user_id: Id::default(), }, );
                            ui.table_setup_column_with(TableColumnSetup { name: "Material", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 220.0, user_id: Id::default(), }, );
                            ui.table_setup_column_with(TableColumnSetup { name: "Enabled ?", flags: TableColumnFlags::WIDTH_STRETCH, init_width_or_weight: 60.0, user_id: Id::default(), }, );
                            ui.table_headers_row();

                            for model in &scene_view.models {

                                let id_token = ui.push_id(format!("{}", model.ecs_entity.index()));

                                ui.table_next_column();
                                ui.text(format!("{}", model.ecs_entity.index()));
                                ui.table_next_column();
                                ui.text(format!("{:?}", model.model));
                                ui.table_next_column();

                                if let Some(animation) = &model.animation {
                                    let preview = animation.clip_names.get(animation.clip_index).map(String::as_str).unwrap_or("-");
                                    ui.set_next_item_width(-1.0);
                                    if let Some(combo) = ui.begin_combo("##animation", preview) {
                                        for (index, name) in animation.clip_names.iter().enumerate() {
                                            if ui.selectable_config(name).selected(index == animation.clip_index).build() {
                                                frame_context.commands.scene_commands.push(SceneCommand::AnimationSelect(model.ecs_entity, index));
                                            }
                                        }
                                        combo.end();
                                    }
                                } else {
                                    ui.text("-");
                                }
                                ui.table_next_column();

                                if let Some(combo) = ui.begin_combo("##material", "material") {
                                    for (index, material) in scene_view.materials.iter().enumerate() {
                                        if ui.selectable_config(material.name.clone()).selected(index == material.index).build() {
                                            frame_context.commands.scene_commands.push(SceneCommand::MaterialSelect(model.ecs_entity, material.handle.clone()));
                                        }
                                    }
                                    combo.end();
                                }
                                ui.table_next_column();

                                let mut checked: bool = model.visible;
                                if ui.checkbox("Enabled", &mut checked) {
                                    if model.visible {
                                        frame_context.commands.scene_commands.push(SceneCommand::EntityHide(model.ecs_entity));
                                    } else {
                                        frame_context.commands.scene_commands.push(SceneCommand::EntityShow(model.ecs_entity));
                                    }
                                }

                                id_token.end();

                            }

                            table.end();

                        }
                    }

                    if ui.collapsing_header(format!("Directional lights : {:>}", scene_view.directional_lights.len()), imgui::TreeNodeFlags::empty()) {

                        if let Some(table) = ui.begin_table_with_flags("directional lights", 5, TableFlags::BORDERS | TableFlags::ROW_BG | TableFlags::SIZING_STRETCH_SAME) {

                            ui.table_setup_column_with(TableColumnSetup { name: "ECS Id.", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 80.0, user_id: Id::default(), }, );
                            ui.table_setup_column_with(TableColumnSetup { name: "Direction", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 160.0, user_id: Id::default(), }, );
                            ui.table_setup_column_with(TableColumnSetup { name: "Intensity", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 80.0, user_id: Id::default(), }, );
                            ui.table_setup_column_with(TableColumnSetup { name: "Color", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 60.0, user_id: Id::default(), }, );
                            ui.table_setup_column_with(TableColumnSetup { name: "Enabled ?", flags: TableColumnFlags::WIDTH_STRETCH, init_width_or_weight: 60.0, user_id: Id::default(), }, );
                            ui.table_headers_row();

                            for light in &scene_view.directional_lights {

                                let id_token = ui.push_id(format!("{}", light.ecs_entity.index()));

                                ui.table_next_column();
                                ui.text(format!("{}", light.ecs_entity.index()));
                                ui.table_next_column();
                                ui.text(format!("{}", light.direction));
                                ui.table_next_column();
                                ui.text(light.intensity.to_string());
                                ui.table_next_column();
                                ui.color_button("Light color", [light.color[0], light.color[1], light.color[2], 1.0]);
                                ui.table_next_column();

                                let mut checked: bool = light.visible;
                                if ui.checkbox("Enabled", &mut checked) {
                                    if light.visible {
                                        frame_context.commands.scene_commands.push(SceneCommand::EntityHide(light.ecs_entity));
                                    } else {
                                        frame_context.commands.scene_commands.push(SceneCommand::EntityShow(light.ecs_entity));
                                    }
                                }

                                id_token.end();

                            }

                            table.end();

                        }

                    }

                    if ui.collapsing_header(format!("Point lights : {:>}", scene_view.point_lights.len()), imgui::TreeNodeFlags::empty()) {

                        if let Some(table) = ui.begin_table_with_flags("point lights", 5, TableFlags::BORDERS | TableFlags::ROW_BG | TableFlags::SIZING_STRETCH_SAME) {

                            ui.table_setup_column_with(TableColumnSetup { name: "ECS Id.", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 80.0, user_id: Id::default(), }, );
                            ui.table_setup_column_with(TableColumnSetup { name: "Position", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 80.0, user_id: Id::default(), }, );
                            ui.table_setup_column_with(TableColumnSetup { name: "Intensity", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 80.0, user_id: Id::default(), }, );
                            ui.table_setup_column_with(TableColumnSetup { name: "Color", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 60.0, user_id: Id::default(), }, );
                            ui.table_setup_column_with(TableColumnSetup { name: "Enabled ?", flags: TableColumnFlags::WIDTH_STRETCH, init_width_or_weight: 60.0, user_id: Id::default(), }, );
                            ui.table_headers_row();

                            for light in &scene_view.point_lights {

                                let id_token = ui.push_id(format!("{}", light.ecs_entity.index()));

                                ui.table_next_column();
                                ui.text(format!("{}", light.ecs_entity.index()));
                                ui.table_next_column();
                                ui.text(format!("{}", light.position));
                                ui.table_next_column();
                                ui.text(light.intensity.to_string());
                                ui.table_next_column();
                                ui.color_button("Light color", [light.color[0], light.color[1], light.color[2], 1.0]);
                                ui.table_next_column();

                                let mut checked: bool = light.visible;
                                if ui.checkbox("Enabled", &mut checked) {
                                    if light.visible {
                                        frame_context.commands.scene_commands.push(SceneCommand::EntityHide(light.ecs_entity));
                                    } else {
                                        frame_context.commands.scene_commands.push(SceneCommand::EntityShow(light.ecs_entity));
                                    }
                                }

                                id_token.end();

                            }

                            table.end();

                        }

                    }

                    if ui.collapsing_header(format!("Spot lights : {:>}", scene_view.spot_lights.len()), imgui::TreeNodeFlags::empty()) {

                        if let Some(table) = ui.begin_table_with_flags("spot lights", 6, TableFlags::BORDERS | TableFlags::ROW_BG | TableFlags::SIZING_STRETCH_SAME) {

                            ui.table_setup_column_with(TableColumnSetup { name: "ECS Id.", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 80.0, user_id: Id::default(), }, );
                            ui.table_setup_column_with(TableColumnSetup { name: "Position", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 80.0, user_id: Id::default(), }, );
                            ui.table_setup_column_with(TableColumnSetup { name: "Direction", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 80.0, user_id: Id::default(), }, );
                            ui.table_setup_column_with(TableColumnSetup { name: "Intensity", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 80.0, user_id: Id::default(), }, );
                            ui.table_setup_column_with(TableColumnSetup { name: "Color", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 60.0, user_id: Id::default(), }, );
                            ui.table_setup_column_with(TableColumnSetup { name: "Enabled ?", flags: TableColumnFlags::WIDTH_STRETCH, init_width_or_weight: 60.0, user_id: Id::default(), }, );
                            ui.table_headers_row();

                            for light in &scene_view.spot_lights {

                                let id_token = ui.push_id(format!("{}", light.ecs_entity.index()));

                                ui.table_next_column();
                                ui.text(format!("{}", light.ecs_entity.index()));
                                ui.table_next_column();
                                ui.text(format!("{}", light.position));
                                ui.table_next_column();
                                ui.text(format!("{}", light.direction));
                                ui.table_next_column();
                                ui.text(light.intensity.to_string());
                                ui.table_next_column();
                                ui.color_button("Light color", [light.color[0], light.color[1], light.color[2], 1.0]);
                                ui.table_next_column();

                                let mut checked: bool = light.visible;
                                if ui.checkbox("Enabled", &mut checked) {
                                    if light.visible {
                                        frame_context.commands.scene_commands.push(SceneCommand::EntityHide(light.ecs_entity));
                                    } else {
                                        frame_context.commands.scene_commands.push(SceneCommand::EntityShow(light.ecs_entity));
                                    }
                                }

                                id_token.end();
                            }

                            table.end();

                        }
                    }

                }

            });

    }

}