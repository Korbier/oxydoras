use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct LevelFile {
    pub properties: Properties,
    pub resources: Resources,
    pub content: Content,
    pub map: Map,
    pub scene: Scene
}

#[derive(Deserialize, Debug)]
pub struct Properties {
    pub title: String,
    pub description: String,
}

#[derive(Deserialize, Debug)]
pub struct Map {
    pub size: [u32;2],
    pub tiles: Vec<String>,
    pub textures: MapTextures
}

#[derive(Deserialize, Debug)]
pub struct MapTextures {
    pub wall: String,
    pub floor: String
}

#[derive(Deserialize, Debug)]
pub struct Resources {
    pub models: Vec<Model>,
    pub materials: Vec<Material>,
}

#[derive(Deserialize, Debug)]
pub struct Model {
    pub name: String,
    pub path: String,
    pub file: String,
}

#[derive(Deserialize, Debug)]
pub struct Material {
    pub name: String,
    pub path: String,
    pub file: String,
}

#[derive(Deserialize, Debug)]
pub struct Content {
    pub modules: Vec<Module>,
    pub limbs: Vec<Limb>,
    pub legs: Vec<Legs>,
    pub torsos: Vec<Torso>,
}

#[derive(Deserialize, Debug)]
pub struct Module {
    pub id: String,
    pub effect: ModuleEffect
}

#[derive(Deserialize, Debug)]
pub struct ModuleEffect {
    pub stat: String,
    pub multiplier: Option<f32>,
}

#[derive(Deserialize, Debug)]
pub struct Limb {
    pub id: String,
    pub kind: String,
    pub damage: f32,
    pub fire_rate: f32,
    pub weight: f32,
    pub energy_cost: f32,
    pub slots: u32,
    pub projectile: Projectile,
    pub modules: u32,
}

#[derive(Deserialize, Debug)]
pub struct Legs {
    pub id: String,
    pub kind: String,
    pub speed: f32,
    pub max_weight: f32,
}

#[derive(Deserialize, Debug)]
pub struct Torso {
    pub id: String,
    pub kind: String,
    pub slots: u32,
    pub energy: f32,
    pub weight: f32,
}

#[derive(Deserialize, Debug)]
pub struct Projectile {
    pub kind: String,
    pub speed: f32,
    pub range: f32,
}

#[derive(Deserialize, Debug)]
pub struct Scene {
    pub mechs: Vec<Mech>,
}

#[derive(Deserialize, Debug)]
pub struct Mech {
    pub model: String,
    pub spawn: [u32; 2],
    pub legs: String,
    pub torso: String,
    pub limbs: Vec<LimbInstance>,
}

#[derive(Deserialize, Debug)]
pub struct LimbInstance {
    pub id: String,
    pub modules: Vec<String>
}