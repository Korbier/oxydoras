use glam::Vec3;

/// L'aspect d'une surface. Le jeu le donne à [`Materials`](crate::asset::Materials), et met le handle reçu dans ses entités.
///
/// Finir par `..Default::default()` : le code n'aura pas à changer quand un nouveau champ arrivera.
///
/// ```
/// use oxydoras_core::asset::Material;
/// use oxydoras_core::glam::Vec3;
///
/// let gold = Material { base_color: Vec3::new(1.0, 0.7, 0.3), metallic: 1.0, roughness: 0.3, ..Default::default() };
/// let red = Material::color(Vec3::X);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    /// Rouge, vert, bleu, de 0 à 1. Blanc par défaut.
    pub base_color: Vec3,

    /// 0 pour du plastique, du bois ou de la pierre, 1 pour un métal. Sans effet tant que le shader ne calcule pas de reflets.
    pub metallic: f32,

    /// 0 pour un miroir, 1 pour une surface mate. Sans effet tant que le shader ne calcule pas de reflets.
    pub roughness: f32,

    /// La lumière que la surface émet elle-même, visible aussi dans le noir. Elle n'éclaire pas les autres objets. Noir par défaut.
    pub emissive: Vec3,
}

impl Default for Material {
    fn default() -> Self {
        Self { base_color: Vec3::ONE, metallic: 0.0, roughness: 0.5, emissive: Vec3::ZERO }
    }
}

impl Material {
    /// Une simple couleur.
    pub fn color(base_color: Vec3) -> Self {
        Self { base_color, ..Default::default() }
    }
}
