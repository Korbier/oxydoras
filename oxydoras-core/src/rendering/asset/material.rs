use glam::Vec3;
use crate::rendering::asset::{Handle, Texture};

/// L'aspect d'une surface. Le jeu le donne à [`Materials`](crate::rendering::asset::Materials), et met le handle reçu dans ses entités.
///
/// Finir par `..Default::default()` : le code n'aura pas à changer quand un nouveau champ arrivera.
///
/// ```
/// use oxydoras_core::rendering::asset::Material;
/// use oxydoras_core::glam::Vec3;
///
/// let gold = Material { base_color: Vec3::new(1.0, 0.7, 0.3), metallic: 1.0, roughness: 0.3, ..Default::default() };
/// let red = Material::color(Vec3::X);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    /// Rouge, vert, bleu, de 0 à 1. Blanc par défaut.
    pub base_color: Vec3,

    /// Une image, multipliée par `base_color`. Sans elle, la couleur est la même partout.
    pub base_color_texture: Option<Handle<Texture>>,

    /// Une [normal map](Texture::normal_map) : elle penche la normale de chaque pixel, et la lumière dessine alors un relief que le mesh n'a pas.
    /// Rouge pour la droite de l'image, vert pour le haut, bleu vers l'extérieur, comme dans glTF et Blender. Une normal map faite pour DirectX a son
    /// vert à l'envers : les creux y deviennent des bosses.
    ///
    /// Se voit avec un shader qui appelle `read_surface`, de `material.glsl`.
    pub normal_map: Option<Handle<Texture>>,

    /// Trois informations dans une image, pour les changer à chaque pixel. À créer avec `TextureKind::Data` :
    /// - rouge : l'occlusion. 255 à découvert, 0 au fond d'un creux, où la lumière ambiante n'arrive pas ;
    /// - vert : multiplié par `roughness` ;
    /// - bleu : multiplié par `metallic`. Mettre `metallic` à 1 pour que l'image décide seule.
    ///
    /// Se voit avec un shader qui appelle `read_surface`, de `material.glsl`.
    pub surface_texture: Option<Handle<Texture>>,

    /// 0 pour du plastique, du bois ou de la pierre, 1 pour un métal, qui n'a que des reflets, de sa propre
    /// couleur. Se voit avec un shader éclairé par [`push_lighting`](crate::rendering::push_lighting).
    pub metallic: f32,

    /// 0 pour un miroir, 1 pour une surface mate. Se voit avec les mêmes shaders que `metallic`.
    pub roughness: f32,

    /// La lumière que la surface émet elle-même, visible aussi dans le noir. Elle n'éclaire pas les autres objets. Noir par défaut.
    pub emissive: Vec3,

    /// Une image, multipliée par `emissive`, pour que seule une partie de la surface brille. Sans effet si `emissive` est noir. Se voit avec les mêmes
    /// shaders que `surface_texture`.
    pub emissive_texture: Option<Handle<Texture>>,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            base_color: Vec3::ONE,
            base_color_texture: None,
            normal_map: None,
            surface_texture: None,
            metallic: 0.0,
            roughness: 0.5,
            emissive: Vec3::ZERO,
            emissive_texture: None,
        }
    }
}

impl Material {
    /// Une simple couleur.
    pub fn color(base_color: Vec3) -> Self {
        Self { base_color, ..Default::default() }
    }

    /// Une texture, avec ses propres couleurs.
    pub fn textured(texture: Handle<Texture>) -> Self {
        Self { base_color_texture: Some(texture), ..Default::default() }
    }
}
