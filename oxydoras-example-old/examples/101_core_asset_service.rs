use std::thread;
use std::time::Duration;
use oxydoras_core::common::error::CoreError;
use oxydoras_core::engine::services::asset_service::asset_service::{AssetDescription, AssetService};
use oxydoras_core::engine::services::asset_service::handles::ModelHandle;
use oxydoras_core::engine::services::stat_service::stat_service::StatsService;

fn main() {
    if let Err(err) = run() {
        eprintln!("{:#?}", err);
    }
}

/// Attend qu'un modèle sorte de l'état "en cours de chargement" (chargement
/// asynchrone effectué sur un thread dédié par AssetService) en pompant
/// `update()` jusqu'à ce que le modèle soit prêt.
fn wait_for_model(asset_service: &mut AssetService, handle: ModelHandle) {
    while asset_service.model(&handle).is_none() {
        asset_service.update();
        thread::sleep(Duration::from_millis(10));
    }
}

fn describe_model(asset_service: &AssetService, handle: ModelHandle) {
    match asset_service.model(&handle) {
        Some(model) => println!("Model {:?} loaded : {} mesh(es)", handle, model.meshes.len()),
        None => println!("Model {:?} is not ready", handle),
    }
}

fn run() -> Result<(), CoreError> {

    let stats_service = StatsService::new();
    let mut asset_service = AssetService::new(&AssetDescription::default(), stats_service);

    let model_a = asset_service.request_model("oxydoras-example/resources/models/spaceship", "scene_ktx2.gltf")?;
    wait_for_model(&mut asset_service, model_a);
    describe_model(&asset_service, model_a);

    let model_b = asset_service.request_model("oxydoras-example/resources/models/spaceship", "scene.gltf")?;
    wait_for_model(&mut asset_service, model_b);
    describe_model(&asset_service, model_b);

    print!("Asset service : mesh count : {}\n", asset_service.count_meshes());
    print!("Asset service : texture count : {}\n", asset_service.count_textures());
    print!("Asset service : material count : {}\n", asset_service.count_materials());
    print!("Asset service : model count : {}\n", asset_service.count_models());

    Ok(())

}