use serde::Deserialize;

/// Format du fichier `.toml` décrivant un matériau. Les chemins de textures sont relatifs au
/// dossier contenant le fichier.
#[derive(Debug, Deserialize)]
pub struct MaterialFile {
    pub info: Option<MaterialFileInfo>,
    #[serde(default)]
    pub textures: MaterialFileTextures,
}

#[derive(Debug, Deserialize)]
pub struct MaterialFileInfo {
    pub name: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct MaterialFileTextures {
    pub albedo: Option<String>,
    pub normal: Option<String>,
    pub ao: Option<String>,
    pub roughness: Option<String>,
    pub metallic: Option<String>,
    pub emissive: Option<String>,
}
