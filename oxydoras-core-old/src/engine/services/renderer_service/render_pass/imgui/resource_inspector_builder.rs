use std::collections::HashMap;
use imgui::{ColorEditFlags, Id, Image, TableBgTarget, TableColumnFlags, TableColumnSetup, TableFlags, TableRowFlags, TextureId, Ui, WindowFlags};
use crate::common::formaters::Formaters;
use crate::common::resources::Resources;
use crate::engine::services::asset_service::asset_resource::AssetResource;
use crate::engine::services::asset_service::asset_service::AssetService;
use crate::engine::services::asset_service::assets::material::{MaterialProperty, MaterialPropertyType};
use crate::engine::services::asset_service::assets::node_tree::NodeTree;
use crate::engine::services::asset_service::handles::{MaterialHandle, MeshHandle, ModelHandle, TextureHandle};
use crate::engine::services::renderer_service::gpu_resource_manager::bindless_registry::BindlessHandle;
use crate::engine::services::renderer_service::gpu_resource_manager::gpu_resource::{GpuMaterial, GpuResource};
use crate::engine::services::renderer_service::gpu_resource_manager::gpu_resource_manager::GpuResourceManager;
use crate::engine::services::renderer_service::render_pass::imgui::gui_builders::{RendererGuiBuilder};

pub struct ResourceInspectorBuilder;

impl ResourceInspectorBuilder {
    pub fn build() -> Box<RendererGuiBuilder> {
        Box::new(|client_context, asset_service, gpu_resource_manager, ui| {
            ResourceInspectorBuilder::raw_build(client_context, asset_service, gpu_resource_manager, ui);
        })
    }

    pub fn raw_build(client_context: &mut Resources, asset_service: &AssetService, gpu_resource_manager: &mut GpuResourceManager, ui: &Ui) {
        let available = ui.io().display_size;
        ui.window("Resource Inspector")
            .flags(WindowFlags::NO_COLLAPSE | WindowFlags::NO_SCROLLBAR)
            .size([available[0] - 220.0 - 10.0, available[1] - 20.0], imgui::Condition::FirstUseEver)
            .position([220.0, 10.0], imgui::Condition::FirstUseEver)
            .build(|| {
                if let Some(table) = ui.begin_table_with_flags("resources", 2, TableFlags::RESIZABLE | TableFlags::BORDERS_INNER_V | TableFlags::SIZING_STRETCH_PROP) {
                    let available = ui.content_region_avail();
                    let right_width = 35.0 * available[0] / 100.0;

                    ui.table_setup_column_with(TableColumnSetup {
                        name: "Resources",
                        flags: TableColumnFlags::WIDTH_STRETCH,
                        init_width_or_weight: 100.0,
                        user_id: Id::default(),
                    }, );
                    ui.table_setup_column_with(TableColumnSetup {
                        name: "Details",
                        flags: TableColumnFlags::WIDTH_FIXED,
                        init_width_or_weight: right_width,
                        user_id: Id::default(),
                    }, );

                    ui.table_next_column();
                    ui.child_window("left")
                        .size([0.0, 0.0])
                        .build(|| {
                            ResourceInspectorBuilder::build_left_panel(client_context, asset_service, gpu_resource_manager, ui);
                        });

                    ui.table_next_column();
                    ui.child_window("right")
                        .size([0.0, 0.0])
                        .build(|| {
                            ResourceInspectorBuilder::build_right_panel(client_context, asset_service, gpu_resource_manager, ui)
                        });

                    table.end();
                }

                ResourceInspectorBuilder::build_info_panel(client_context, asset_service, gpu_resource_manager, ui);

            });
    }
}

impl ResourceInspectorBuilder {

    fn build_info_panel(_client_context: &mut Resources, _asset_service: &AssetService, _gpu_resource_manager: &GpuResourceManager, ui: &Ui) {
        if let Some(_table) = ui.begin_table_with_flags("infos", 2, TableFlags::NO_BORDERS_IN_BODY ) {
        }
    }

    fn build_left_panel(client_context: &mut Resources, asset_service: &AssetService, gpu_resource_manager: &mut GpuResourceManager, ui: &Ui) {
        if let Some(tab_bar_token) = ui.tab_bar("gpu_resource_tab_bar") {

            if let Some(item_token) = ui.tab_item("Models") {
                ResourceInspectorBuilder::build_model_list(client_context, asset_service, gpu_resource_manager, ui);
                item_token.end();
            }

            if let Some(item_token) = ui.tab_item("Meshes") {
                ResourceInspectorBuilder::build_mesh_list(client_context, asset_service, gpu_resource_manager, ui);
                item_token.end();
            }

            if let Some(item_token) = ui.tab_item("Materials") {
                ResourceInspectorBuilder::build_material_list(client_context, asset_service, gpu_resource_manager, ui);
                item_token.end();
            }

            if let Some(item_token) = ui.tab_item("Textures") {
                ResourceInspectorBuilder::build_texture_list(client_context, asset_service, gpu_resource_manager, ui);
                item_token.end();
            }

            tab_bar_token.end();

        }
    }

    fn build_right_panel(client_context: &mut Resources, asset_service: &AssetService, gpu_resource_manager: &GpuResourceManager, ui: &Ui) {

        if let Some(model) = ResourceInspectorBuilder::get_selected_model(client_context) {
            ui.text("Model Details");
            ui.separator();
            ResourceInspectorBuilder::build_model_detail(asset_service, ui, model);
        }
        if let Some(mesh) = ResourceInspectorBuilder::get_selected_mesh(client_context) {
            ui.text("Mesh Details");
            ui.separator();
            ResourceInspectorBuilder::build_mesh_detail(client_context, asset_service, gpu_resource_manager, ui, mesh);
        }
        if let Some(material) = ResourceInspectorBuilder::get_selected_material(client_context) {
            ui.text("Material Details");
            ui.separator();
            ResourceInspectorBuilder::build_material_detail(client_context, asset_service, gpu_resource_manager, ui, material);
        }
        if let Some(texture) = ResourceInspectorBuilder::get_selected_texture(client_context) {
            ui.text("Texture Details");
            ui.separator();
            ResourceInspectorBuilder::build_texture_detail(client_context, asset_service, gpu_resource_manager, ui, texture);
        }
    }

    fn build_model_list(client_context: &mut Resources, asset_service: &AssetService, gpu_resource_manager: &mut GpuResourceManager, ui: &Ui) {

        if let Some(table) = ui.begin_table_with_flags("resources_models", 4, TableFlags::BORDERS | TableFlags::ROW_BG | TableFlags::SIZING_STRETCH_SAME) {

            ui.table_setup_column_with(TableColumnSetup { name: "Identifier", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 120.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "CPU Status", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 80.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "Filename", flags: TableColumnFlags::WIDTH_STRETCH, init_width_or_weight: 80.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "GPU Action", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 90.0, user_id: Id::default(), }, );
            ui.table_headers_row();

            for (handle, model) in asset_service.cache.iter_all_models() {

                let _id_token = ui.push_id(format!("CPU#{}", handle));
                let is_selected = ResourceInspectorBuilder::is_selected_model(client_context, &handle);

                let (cpu_status, cpu_status_color, filename) = {
                    match model {
                        AssetResource::Ready(model) => ("Ready", [0.2901961, 0.6392157, 0.14901961], model.filename.clone().unwrap_or("-".to_string())),
                        AssetResource::Loading(filename) => ("Loading",[0.92941177, 0.5294118, 0.0], filename.clone()),
                    }
                };
                let model_meshes = match model {
                    AssetResource::Ready(model) => Some(model.meshes.clone()),
                    AssetResource::Loading(_) => None,
                };

                ui.table_next_row_with_height(TableRowFlags::empty(), 20.0);
                ui.table_next_column();
                if ui.selectable_config(format!("{}", handle)).selected(is_selected).build() {
                    client_context.insert(GpuResourceExplorerState::select_model(handle.clone()));
                }

                ui.table_next_column();
                ui.table_set_bg_color(TableBgTarget::CELL_BG, cpu_status_color);
                ui.text(format!("{:}", cpu_status));

                ui.table_next_column();
                ui.text(format!("{:}", filename));

                ui.table_next_column();
                if let Some(mesh_handles) = model_meshes && ui.button("Unload GPU") {
                    for mesh_handle in mesh_handles {
                        gpu_resource_manager.unload_mesh(asset_service, &mesh_handle);
                    }
                }

            }

            table.end();

        }
    }

    fn build_mesh_list(client_context: &mut Resources, asset_service: &AssetService, gpu_resource_manager: &mut GpuResourceManager, ui: &Ui) {

        if let Some(table) = ui.begin_table_with_flags("resources_meshes", 7, TableFlags::BORDERS | TableFlags::ROW_BG | TableFlags::SIZING_STRETCH_SAME) {

            ui.table_setup_column_with(TableColumnSetup { name: "Identifier", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 120.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "CPU Status", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 80.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "GPU Status", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 80.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "Vertices Count", flags: TableColumnFlags::WIDTH_STRETCH, init_width_or_weight: 60.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "Indices Count", flags: TableColumnFlags::WIDTH_STRETCH, init_width_or_weight: 60.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "Material", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 120.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "GPU Action", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 90.0, user_id: Id::default(), }, );
            ui.table_headers_row();

            for (handle, mesh) in asset_service.cache.iter_all_meshes() {

                let _id_token = ui.push_id(format!("CPU#{}", handle));
                let is_selected = ResourceInspectorBuilder::is_selected_mesh(client_context, &handle);

                let (cpu_status, cpu_status_color, material) = {
                    match mesh {
                        AssetResource::Ready(mesh) => ("Ready", [0.2901961, 0.6392157, 0.14901961], mesh.material_handle.unwrap_or(MaterialHandle(u64::MAX))),
                        AssetResource::Loading(_) => ("Loading",[0.92941177, 0.5294118, 0.0], MaterialHandle(u64::MAX)),
                    }
                };

                let (gpu_status, gpu_status_color, vertices_count, indices_count) = {

                    let gpu_mesh = gpu_resource_manager.mesh(&handle);

                    if let Some(gpu_mesh) = gpu_mesh {
                        match gpu_mesh {
                            GpuResource::Ready(gpu_mesh) => ("ready", [0.2901961, 0.6392157, 0.14901961], gpu_mesh.vertex_count, gpu_mesh.index_count),
                            _ => ("Loading", [0.92941177, 0.5294118, 0.0],0, 0),
                        }
                    } else {
                        ("N.A.", [0.0,0.0,0.0], 0, 0)
                    }

                };

                ui.table_next_row_with_height(TableRowFlags::empty(), 20.0);
                ui.table_next_column();
                if ui.selectable_config(format!("{}", handle)).selected(is_selected).build() {
                    client_context.insert(GpuResourceExplorerState::select_mesh(handle.clone()));
                }

                ui.table_next_column();
                ui.table_set_bg_color(TableBgTarget::CELL_BG, cpu_status_color);
                ui.text(cpu_status);

                ui.table_next_column();
                ui.table_set_bg_color(TableBgTarget::CELL_BG, gpu_status_color);
                ui.text(gpu_status);

                ui.table_next_column();
                ui.text(format!("{:}", vertices_count));

                ui.table_next_column();
                ui.text(format!("{:}", indices_count));

                ui.table_next_column();
                ui.text(format!("{:}", material));

                ui.table_next_column();
                if ui.button("Unload GPU") {
                    gpu_resource_manager.unload_mesh(asset_service, &handle);
                }

            }

            table.end();

        }

    }

    fn build_material_list(client_context: &mut Resources, asset_service: &AssetService, gpu_resource_manager: &mut GpuResourceManager, ui: &Ui) {

        if let Some(table) = ui.begin_table_with_flags("resources_materials", 5, TableFlags::BORDERS | TableFlags::ROW_BG | TableFlags::SIZING_STRETCH_SAME) {

            ui.table_setup_column_with(TableColumnSetup { name: "Identifier", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 120.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "CPU Status", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 80.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "GPU Status", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 80.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "Bindless Handle", flags: TableColumnFlags::WIDTH_STRETCH, init_width_or_weight: 120.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "GPU Action", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 90.0, user_id: Id::default(), }, );
            ui.table_headers_row();

            for (handle, material) in asset_service.cache.iter_all_materials() {

                let _id_token = ui.push_id(format!("CPU#{}", handle));
                let is_selected = ResourceInspectorBuilder::is_selected_material(client_context, &handle);

                let (cpu_status, cpu_status_color, _) = {
                    match material {
                        AssetResource::Ready(material) => ("Ready", [0.2901961, 0.6392157, 0.14901961], material.name.clone().unwrap_or("-".to_string())),
                        AssetResource::Loading(filename) => ("Loading",[0.92941177, 0.5294118, 0.0], filename.clone()),
                    }
                };

                let (gpu_status, gpu_status_color, bindless_handle) = {

                    let gpu_material = gpu_resource_manager.material(&handle);

                    if let Some(gpu_material) = gpu_material {
                        match gpu_material {
                            GpuResource::Ready(gpu_material) => ("ready", [0.2901961, 0.6392157, 0.14901961], gpu_material.handle),
                            _ => ("Loading", [0.92941177, 0.5294118, 0.0], BindlessHandle::new(u32::MAX)),
                        }
                    } else {
                        ("N.A.", [0.0,0.0,0.0], BindlessHandle::new(u32::MAX))
                    }

                };

                ui.table_next_row_with_height(TableRowFlags::empty(), 20.0);
                ui.table_next_column();
                if ui.selectable_config(format!("{}", handle)).selected(is_selected).build() {
                    client_context.insert(GpuResourceExplorerState::select_material(handle.clone()));
                }

                ui.table_next_column();
                ui.table_set_bg_color(TableBgTarget::CELL_BG, cpu_status_color);
                ui.text(cpu_status);

                ui.table_next_column();
                ui.table_set_bg_color(TableBgTarget::CELL_BG, gpu_status_color);
                ui.text(gpu_status);

                ui.table_next_column();
                ui.text(format!("{:}", bindless_handle));

                ui.table_next_column();
                if ui.button("Unload GPU") {
                    gpu_resource_manager.unload_material(asset_service, &handle);
                }

            }

            table.end();

        }

    }

    fn build_texture_list(client_context: &mut Resources, asset_service: &AssetService, gpu_resource_manager: &mut GpuResourceManager, ui: &Ui) {

        if let Some(table) = ui.begin_table_with_flags("resources_textures", 7, TableFlags::BORDERS | TableFlags::ROW_BG | TableFlags::SIZING_STRETCH_SAME) {
            ui.table_setup_column_with(TableColumnSetup { name: "Identifier", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 120.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "CPU Status", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 80.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "GPU Status", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 80.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "Filename", flags: TableColumnFlags::WIDTH_STRETCH, init_width_or_weight: 80.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "Bindless H.", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 80.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "VkFormat", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 180.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "GPU Action", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 90.0, user_id: Id::default(), }, );

            ui.table_headers_row();

            for (handle, texture) in asset_service.cache.iter_all_textures() {

                let _id_token = ui.push_id(format!("CPU#{}", handle));
                let is_selected = ResourceInspectorBuilder::is_selected_texture(client_context, &handle);

                let (cpu_status, cpu_status_color, filename) = {
                    match texture {
                        AssetResource::Ready(texture) => ("Ready", [0.2901961, 0.6392157, 0.14901961], texture.filename.clone().unwrap_or("-".to_string())),
                        AssetResource::Loading(filename) => ("Loading",[0.92941177, 0.5294118, 0.0], filename.clone()),
                    }
                };

                let (gpu_status, gpu_status_color, gpu_bindless_handle, gpu_format) = {

                    let gpu_texture = gpu_resource_manager.texture(&handle);

                    if let Some(gpu_texture) = gpu_texture {
                        match gpu_texture {
                            GpuResource::Ready(gpu_texture) => ("ready", [0.2901961, 0.6392157, 0.14901961], gpu_texture.handle, gpu_texture.resource.image.format().name()),
                            _ => ("Loading", [0.92941177, 0.5294118, 0.0], BindlessHandle::new(u32::MAX), "-"),
                        }
                    } else {
                        ("N.A.", [0.0,0.0,0.0], BindlessHandle::new(u32::MAX), "-")
                    }

                };

                ui.table_next_row_with_height(TableRowFlags::empty(), 20.0);
                ui.table_next_column();
                if ui.selectable_config(format!("{}", handle)).selected(is_selected).build() {
                    client_context.insert(GpuResourceExplorerState::select_texture(handle.clone()));
                }

                ui.table_next_column();
                ui.table_set_bg_color(TableBgTarget::CELL_BG, cpu_status_color);
                ui.text(cpu_status);

                ui.table_next_column();
                ui.table_set_bg_color(TableBgTarget::CELL_BG, gpu_status_color);
                ui.text(gpu_status);

                ui.table_next_column();
                ui.text(filename);

                ui.table_next_column();
                ui.text(format!("{:}", gpu_bindless_handle));

                ui.table_next_column();
                ui.text(format!("{:}", gpu_format));

                ui.table_next_column();
                if ui.button("Unload GPU") {
                    gpu_resource_manager.unload_texture(asset_service, &handle);
                }

            }

            table.end();

        }
    }

    fn build_model_detail(asset_service: &AssetService, ui: &Ui, model: ModelHandle) {

        let Some(model) = asset_service.cache.get_model(&model) else {
            ui.text("Loading...");
            return;
        };

        ui.text(format!("Meshes : {}", model.meshes.len()));
        ui.text(format!("Animations : {}", model.animations.len()));
        ui.text(format!("Skins : {}", model.skins.len()));

        if !model.node_tree.roots.is_empty() {
            if ui.collapsing_header("Hierarchy", imgui::TreeNodeFlags::DEFAULT_OPEN) {
                for &root in &model.node_tree.roots {
                    Self::build_node_tree(ui, &model.node_tree, root);
                }
            }
        }

        if model.animations.is_empty() {
            return;
        }

        if let Some(table) = ui.begin_table_with_flags("resources_models_animations", 4, TableFlags::BORDERS | TableFlags::ROW_BG | TableFlags::SIZING_STRETCH_SAME) {

            ui.table_setup_column_with(TableColumnSetup { name: "#", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 30.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "Name", flags: TableColumnFlags::WIDTH_STRETCH, init_width_or_weight: 100.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "Duration", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 70.0, user_id: Id::default(), }, );
            ui.table_setup_column_with(TableColumnSetup { name: "Channels", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 70.0, user_id: Id::default(), }, );
            ui.table_headers_row();

            for (index, animation) in model.animations.iter().enumerate() {
                ui.table_next_row_with_height(TableRowFlags::empty(), 20.0);
                ui.table_next_column();
                ui.text(format!("{}", index));
                ui.table_next_column();
                ui.text(animation.name.as_deref().unwrap_or("-"));
                ui.table_next_column();
                ui.text(format!("{:.2} s", animation.duration));
                ui.table_next_column();
                ui.text(format!("{}", animation.channels.len()));
            }

            table.end();

        }
    }

    /// Affiche un nœud, ses meshes (feuilles) puis ses enfants, récursivement.
    /// L'indice du nœud sert d'identifiant ImGui : les noms de nœuds glTF peuvent être absents ou dupliqués.
    fn build_node_tree(ui: &Ui, node_tree: &NodeTree, index: usize) {

        let node = &node_tree.nodes[index];
        let label = format!("{}##node{}", node.name.as_deref().unwrap_or("(unnamed)"), index);
        let is_leaf = node.children.is_empty() && node.meshes.is_empty();

        let token = ui.tree_node_config(&label)
            .default_open(true)
            .leaf(is_leaf)
            .push();

        if let Some(_token) = token {
            for (mesh_index, mesh) in node.meshes.iter().enumerate() {
                let mesh_label = format!("Mesh {}##node{}_mesh{}", mesh, index, mesh_index);
                let _leaf = ui.tree_node_config(&mesh_label).leaf(true).push();
            }
            for &child in &node.children {
                Self::build_node_tree(ui, node_tree, child);
            }
        }
    }

    fn build_mesh_detail(_client_context: &mut Resources, asset_service: &AssetService, gpu_resource_manager: &GpuResourceManager, ui: &Ui, mesh: MeshHandle) {

        let cpu_mesh = &asset_service.cache.get_mesh(&mesh);
        let gpu_mesh = gpu_resource_manager.mesh(&mesh);

        if let Some(cpu_mesh) = cpu_mesh && let Some(gpu_mesh) = gpu_mesh {

            let (cpu_status, cpu_indices_count, cpu_vertices_count, material) = {
                match cpu_mesh {
                    AssetResource::Loading(_) => ("Loading", 0, 0, MaterialHandle(u64::MAX)),
                    AssetResource::Ready(cpu_mesh) => ("Ready", cpu_mesh.indices.len(), cpu_mesh.vertices.len(), cpu_mesh.material_handle.unwrap_or(MaterialHandle(u64::MAX)))
                }
            };

            let (gpu_status, gpu_indices_size, gpu_vertices_size) = {
                match gpu_mesh {
                    GpuResource::Ready(gpu_mesh) => ("Ready", gpu_mesh.index_buffer.size(), gpu_mesh.vertex_buffer.size()),
                    GpuResource::Failed => ("Error", 0, 0),
                    GpuResource::Queued => ("Queued", 0, 0),
                    GpuResource::Missing => ("Missing", 0, 0),
                    _ => ("N.A.", 0, 0),
                }
            };

            ui.text(format!("Handle: {}", mesh));
            ui.text(format!("CPU Status: {}", cpu_status));
            ui.text(format!("GPU Status: {}", gpu_status));
            ui.text(format!("Material : {}", material));
            ui.text(format!("Vertices Count : {}", Formaters::format_number(cpu_vertices_count as _)));
            ui.text(format!("Vertices Buffer Size : {}", Formaters::format_bytes(gpu_vertices_size)));
            ui.text(format!("Indices Count : {}", Formaters::format_number(cpu_indices_count as _)));
            ui.text(format!("Indices Buffer Size : {}", Formaters::format_bytes(gpu_indices_size)));

        }
    }

    fn build_material_detail(client_context: &mut Resources, asset_service: &AssetService, gpu_resource_manager: &GpuResourceManager, ui: &Ui, material: MaterialHandle) {

        let cpu_material = &asset_service.cache.get_material(&material);
        let gpu_material = gpu_resource_manager.material(&material);

        if let Some(cpu_material) = cpu_material && let Some(gpu_material) = gpu_material {

            let (cpu_status, cpu_name, cpu_properties) = {
                match cpu_material {
                    AssetResource::Loading(name) => ("Loading", name, &HashMap::default()),
                    AssetResource::Ready(cpu_material) => ("Ready", &cpu_material.name.clone().unwrap_or("-".to_string()), &cpu_material.properties)
                }
            };

            let (gpu_status, gpu_bindless_handle, gpu_material) = {
                match gpu_material {
                    GpuResource::Ready(gpu_material) => ("Ready", gpu_material.handle, gpu_material.resource),
                    GpuResource::Failed => ("Error", BindlessHandle::new(u32::MAX), GpuMaterial::default()) ,
                    GpuResource::Queued => ("Queued", BindlessHandle::new(u32::MAX), GpuMaterial::default()),
                    GpuResource::Missing => ("Missing", BindlessHandle::new(u32::MAX), GpuMaterial::default()),
                    _ => ("N.A.", BindlessHandle::new(u32::MAX), GpuMaterial::default()),
                }
            };

            ui.text(format!("Handle: {}", material));
            ui.text(format!("Bindless Handle: {}", gpu_bindless_handle));
            ui.text(format!("Filename: {}", cpu_name));
            ui.text(format!("CPU Status: {}", cpu_status));
            ui.text(format!("GPU Status: {}", gpu_status));

            if let Some(table) = ui.begin_table_with_flags("resources_materials_detail", 3, TableFlags::BORDERS | TableFlags::ROW_BG | TableFlags::SIZING_STRETCH_SAME) {

                ui.table_setup_column_with(TableColumnSetup { name: "Property", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 140.0, user_id: Id::default(), }, );
                ui.table_setup_column_with(TableColumnSetup { name: "Type", flags: TableColumnFlags::WIDTH_FIXED, init_width_or_weight: 80.0, user_id: Id::default(), }, );
                ui.table_setup_column_with(TableColumnSetup { name: "Value", flags: TableColumnFlags::WIDTH_STRETCH, init_width_or_weight: 60.0, user_id: Id::default(), }, );
                ui.table_headers_row();

                let cpu_albedo = cpu_properties.get(&MaterialProperty::TEXTURE_ALBEDO);
                let cpu_emissive = cpu_properties.get(&MaterialProperty::TEXTURE_EMISSIVE);
                let cpu_normal_map = cpu_properties.get(&MaterialProperty::TEXTURE_NORMAL_MAP);
                let cpu_metallic_roughness_ao = cpu_properties.get(&MaterialProperty::TEXTURE_METALLIC_ROUGHNESS_AO);

                ResourceInspectorBuilder::build_color_property(ui, "Base color", gpu_material.base_color);
                ResourceInspectorBuilder::build_texture_property(ui, client_context, "Albedo", cpu_albedo, gpu_material.albedo_texture_index);
                ResourceInspectorBuilder::build_texture_property(ui, client_context, "Normal map", cpu_normal_map, gpu_material.normal_map_texture_index);
                ResourceInspectorBuilder::build_color_property(ui, "Emissive", gpu_material.emissive_factor_color);
                ResourceInspectorBuilder::build_texture_property(ui, client_context, "Emissive", cpu_emissive, gpu_material.emissive_texture_index);
                ResourceInspectorBuilder::build_texture_property(ui, client_context, "Metallic Roughness AO", cpu_metallic_roughness_ao, gpu_material.metallic_roughness_ao_texture_index);
                ResourceInspectorBuilder::build_factor_property(ui, "Metallic", gpu_material.metallic_factor);
                ResourceInspectorBuilder::build_factor_property(ui, "Roughness", gpu_material.roughness_factor);
                ResourceInspectorBuilder::build_factor_property(ui, "Occlusion Strength", gpu_material.occlusion_strength_factor);
                ResourceInspectorBuilder::build_factor_property(ui, "Alpha Cutoff", gpu_material.alpha_cutoff_factor);

                table.end();

            }
        }

    }

    fn build_texture_detail(_client_context: &mut Resources, asset_service: &AssetService, gpu_resource_manager: &GpuResourceManager, ui: &Ui, texture: TextureHandle) {
        if
            let Some(cpu_texture) = &asset_service.cache.get_texture(&texture)
            && let Some(gpu_texture) = gpu_resource_manager.ready_texture(&texture)
        {
            let available = ui.content_region_avail();
            let scale_x = available[0] / cpu_texture.size.width() as f32;
            let scale_y = available[1] / cpu_texture.size.height() as f32;
            let scale = scale_x.min(scale_y);
            Image::new(
                TextureId::new(gpu_texture.handle.index as _),
                [cpu_texture.size.width() as f32 * scale, cpu_texture.size.height() as f32 * scale]
            ).build(ui);
        }
    }

    fn build_texture_property(ui: &Ui, client_context: &mut Resources, name: &str, texture_cpu_handle: Option<&MaterialPropertyType>, texture_gpu_handle: u32) {

        ui.table_next_row_with_height(TableRowFlags::empty(), 20.0);

        if texture_gpu_handle == u32::MAX {
            ui.table_next_column();
            ui.text(name);
            ui.table_next_column();
            ui.text("Texture");
            ui.table_next_column();
            ui.text("-");
        } else  if let Some(texture_cpu_handle) = texture_cpu_handle && let MaterialPropertyType::Texture(texture_cpu_handle) = texture_cpu_handle {

            ui.table_next_column();

            if ui.selectable_config(name).span_all_columns(true).build() {
                client_context.insert(GpuResourceExplorerState::select_texture(texture_cpu_handle.clone()));
            }

            ui.table_next_column();
            ui.text("Texture");
            ui.table_next_column();
            ui.text(format!("CPU#{} GPU#{}", texture_cpu_handle.0, texture_gpu_handle));

        }

    }

    fn build_color_property(ui: &Ui, name: &str, color: [f32; 4]) {
        ui.table_next_row_with_height(TableRowFlags::empty(), 20.0);
        ui.table_next_column();
        ui.text(name);
        ui.table_next_column();
        ui.text("Color");
        ui.table_next_column();
        ui.color_button_config("preview", color)
            .flags(ColorEditFlags::NO_TOOLTIP | ColorEditFlags::NO_PICKER | ColorEditFlags::NO_INPUTS)
            .build();
        ui.same_line();
        ui.text(format!("[{}, {}, {}]", color[0], color[1], color[2]));
    }

    fn build_factor_property(ui: &Ui, name: &str, factor: f32) {
        ui.table_next_row_with_height(TableRowFlags::empty(), 20.0);
        ui.table_next_column();
        ui.text(name);
        ui.table_next_column();
        ui.text("Factor");
        ui.table_next_column();
        ui.text(format!("{}", factor));
    }


}

impl ResourceInspectorBuilder {

    fn get_selected_model(client_context: &Resources) -> Option<ModelHandle> {
        let selection = client_context.get::<GpuResourceExplorerState>();
        if let Some(selection) = selection {
            return selection.selected_model;
        }
        None
    }

    fn is_selected_model(client_context: &Resources, handle: &ModelHandle) -> bool {
        if let Some(selection) = ResourceInspectorBuilder::get_selected_model(client_context) && selection.0 == handle.0 {
            true
        } else {
            false
        }
    }

    fn get_selected_mesh(client_context: &Resources) -> Option<MeshHandle> {
        let selection = client_context.get::<GpuResourceExplorerState>();
        if let Some(selection) = selection {
            return selection.selected_mesh;
        }
        None
    }

    fn is_selected_mesh(client_context: &Resources, handle: &MeshHandle) -> bool {
        if let Some(selection) = ResourceInspectorBuilder::get_selected_mesh(client_context) && selection.0 == handle.0 {
            true
        } else {
            false
        }
    }

    fn get_selected_material(client_context: &Resources) -> Option<MaterialHandle> {
        let selection = client_context.get::<GpuResourceExplorerState>();
        if let Some(selection) = selection {
            return selection.selected_material;
        }
        None
    }

    fn is_selected_material(client_context: &Resources, handle: &MaterialHandle) -> bool {
        if let Some(selection) = ResourceInspectorBuilder::get_selected_material(client_context) && selection.0 == handle.0 {
            true
        } else {
            false
        }
    }

    fn get_selected_texture(client_context: &Resources) -> Option<TextureHandle> {
        let selection = client_context.get::<GpuResourceExplorerState>();
        if let Some(selection) = selection {
            return selection.selected_texture;
        }
        None
    }

    fn is_selected_texture(client_context: &Resources, handle: &TextureHandle) -> bool {
        if let Some(selection) = ResourceInspectorBuilder::get_selected_texture(client_context) && selection.0 == handle.0 {
            true
        } else {
            false
        }
    }
}

#[derive(Default)]
struct GpuResourceExplorerState {
    selected_model: Option<ModelHandle>,
    selected_mesh: Option<MeshHandle>,
    selected_material: Option<MaterialHandle>,
    selected_texture: Option<TextureHandle>,
}

impl GpuResourceExplorerState {

    fn select_texture(selection: TextureHandle) -> Self {
        Self {
            selected_model: None,
            selected_mesh: None,
            selected_material: None,
            selected_texture: Some(selection),
        }
    }

    fn select_mesh(selection: MeshHandle) -> Self {
        Self {
            selected_model: None,
            selected_mesh: Some(selection),
            selected_material: None,
            selected_texture: None,
        }
    }

    fn select_material(selection: MaterialHandle) -> Self {
        Self {
            selected_model: None,
            selected_mesh: None,
            selected_material: Some(selection),
            selected_texture: None,
        }
    }

    fn select_model(selection: ModelHandle) -> Self {
        Self {
            selected_model: Some(selection),
            selected_mesh: None,
            selected_material: None,
            selected_texture: None,
        }
    }

}
