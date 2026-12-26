use serde::Deserialize;

/// Description déclarative d'une scène chargeable depuis un fichier TOML :
/// caméra initiale + liste d'entités (modèle + transform).
#[derive(Deserialize)]
pub struct SceneFile {
    pub camera: CameraFile,
    #[serde(default)]
    pub projection: Option<ProjectionFile>,
    #[serde(default)]
    pub models: Vec<ModelFile>,
    #[serde(default)]
    pub materials: Vec<MaterialFile>,
    #[serde(default)]
    pub entities: Vec<EntityFile>,
    #[serde(default)]
    pub lights: Vec<Lights>,
}

#[derive(Deserialize)]
pub struct CameraFile {
    pub position: [f32; 3],
    pub target: [f32; 3],
}

#[derive(Deserialize)]
pub struct ProjectionFile {
    pub fov: f32,
    pub near_plane: f32,
    pub far_plane: f32,
}

#[derive(Deserialize)]
pub struct ModelFile {
    pub name: String,
    pub path: String,
    pub file: String
}

#[derive(Deserialize)]
pub struct MaterialFile {
    pub name: String,
    pub path: String,
    pub file: String,
}

#[derive(Deserialize)]
pub struct EntityFile {
    pub model: String,
    pub material: Option<String>,
    #[serde(default)]
    pub translation: [f32; 3],
    /// Rotation en degrés, ordre Euler XYZ.
    #[serde(default)]
    pub rotation: [f32; 3],
    #[serde(default = "default_scale")]
    pub scale: [f32; 3],
    /// Indice du clip d'animation à jouer (absent : modèle statique).
    #[serde(default)]
    pub animation: Option<usize>,
    #[serde(default = "default_true")]
    pub animation_loop: bool,
    #[serde(default = "default_speed")]
    pub animation_speed: f32,
}

fn default_true() -> bool {
    true
}

fn default_speed() -> f32 {
    1.0
}

#[derive(Deserialize)]
pub struct Lights {
    #[serde(default)]
    pub directional: Option<Vec<LightDirectionalFile>>,
    pub point: Option<Vec<LightPointFile>>,
    pub spot: Option<Vec<LightSpotFile>>,
}

#[derive(Deserialize)]
pub struct LightDirectionalFile {
    #[serde(default)]
    pub color: [f32; 3],
    #[serde(default)]
    pub intensity: f32,
    #[serde(default)]
    pub direction: [f32; 3],
}

#[derive(Deserialize)]
pub struct LightPointFile {
    #[serde(default)]
    pub color: [f32; 3],
    #[serde(default)]
    pub intensity: f32,
    #[serde(default)]
    pub attenuation: [f32; 3],
    #[serde(default)]
    pub position: [f32; 3],
}

#[derive(Deserialize)]
pub struct LightSpotFile {
    #[serde(default)]
    pub color: [f32; 3],
    #[serde(default)]
    pub intensity: f32,
    #[serde(default)]
    pub inner_cutoff: f32,
    #[serde(default)]
    pub outer_cutoff: f32,
    #[serde(default)]
    pub attenuation: [f32; 3],
    #[serde(default)]
    pub position: [f32; 3],
    #[serde(default)]
    pub direction: [f32; 3],
}

fn default_scale() -> [f32; 3] {
    [1.0, 1.0, 1.0]
}
