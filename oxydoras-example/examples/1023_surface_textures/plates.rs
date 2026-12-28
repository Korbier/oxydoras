//! Des plaques d'acier peintes, usées sur les bords, avec une petite lampe au milieu : une même forme, décrite par quatre textures.

use oxydoras_core::glam::Vec3;
use oxydoras_core::rendering::asset::{Texture, TextureKind};

/// La taille des textures, et celle d'une plaque, en pixels.
const SIZE: [u32; 2] = [1024, 512];
const PLATE: u32 = 256;

/// Autour de chaque plaque : la demi-largeur de la rainure, puis la distance où son ombre finit, en pixels.
const GROOVE: f32 = 5.0;
const SHADOW: f32 = 26.0;

/// La moitié de la largeur et de la hauteur de la lampe, en pixels.
const LAMP: [f32; 2] = [44.0, 7.0];

const PAINT: Vec3 = Vec3::new(45.0, 130.0, 150.0);
const STEEL: Vec3 = Vec3::new(200.0, 195.0, 190.0);

/// La peinture, et l'acier là où elle est partie.
pub fn color() -> Texture {
    Texture::from_fn(SIZE[0], SIZE[1], |x, y| {
        let point = Point::at(x, y);
        let [red, green, blue] = (PAINT.lerp(STEEL, point.bare) * (0.85 + 0.15 * point.grain)).to_array().map(|value| value as u8);
        [red, green, blue, 255]
    })
}

/// Trois nombres par pixel : l'occlusion, la rugosité et le métal. `TextureKind::Data`, car le GPU doit les lire tels quels.
pub fn surface(has_occlusion: bool) -> Texture {
    let texture = Texture::from_fn(SIZE[0], SIZE[1], |x, y| {
        let point = Point::at(x, y);
        // Noir au fond de la rainure, puis de plus en plus de ciel visible.
        let occlusion = if has_occlusion { 0.1 + 0.9 * smooth(((point.to_edge - GROOVE) / SHADOW).clamp(0.0, 1.0)) } else { 1.0 };
        // La peinture est mate. L'acier brille, mais ses rayures étalent un peu les reflets.
        let roughness = 0.75 + (0.3 + 0.2 * point.grain - 0.75) * point.bare;
        [byte(occlusion), byte(roughness), byte(point.bare), 255]
    });
    Texture { kind: TextureKind::Data, ..texture }
}

/// Blanc sur la lampe, noir ailleurs. Le jeu choisit la couleur et la force avec `Material::emissive`.
pub fn glow() -> Texture {
    Texture::from_fn(SIZE[0], SIZE[1], |x, y| if Point::at(x, y).is_lamp { [255; 4] } else { [0, 0, 0, 255] })
}

/// La hauteur de chaque pixel, que le moteur transforme en normales.
pub fn relief() -> Texture {
    Texture::normal_map(SIZE[0], SIZE[1], |x, y| {
        let point = Point::at(x, y);
        // Des rainures creuses, et une couche de peinture un peu plus haute que l'acier.
        5.0 * smooth(((point.to_edge - GROOVE + 3.0) / 6.0).clamp(0.0, 1.0)) + 0.8 * (1.0 - point.bare)
    })
}

/// Ce que toutes les textures ont besoin de savoir d'un pixel.
struct Point {
    /// La distance au bord de la plaque, en pixels.
    to_edge: f32,
    /// 0 sous la peinture, 1 sur l'acier nu.
    bare: f32,
    is_lamp: bool,
    grain: f32,
}

impl Point {
    fn at(x: u32, y: u32) -> Self {
        let [across, along] = [x, y].map(|position| (position % PLATE) as f32 + 0.5);
        let half = PLATE as f32 / 2.0;
        let to_edge = across.min(along).min(PLATE as f32 - across).min(PLATE as f32 - along);
        let is_lamp = (across - half).abs() < LAMP[0] && (along - half).abs() < LAMP[1];
        // La peinture part surtout sur les bords, et par taches ailleurs.
        let wear = 0.65 * spots(x, y, 32) + 0.35 * spots(x, y, 8) + 0.35 * (1.0 - to_edge / 40.0).max(0.0);
        let bare = if is_lamp { 0.0 } else { ((wear - 0.66) / 0.04).clamp(0.0, 1.0) };
        Self { to_edge, bare, is_lamp, grain: noise(x, y) }
    }
}

/// De 0 à 1, sans angle au départ ni à l'arrivée.
fn smooth(portion: f32) -> f32 {
    portion * portion * (3.0 - 2.0 * portion)
}

fn byte(portion: f32) -> u8 {
    (portion * 255.0).round() as u8
}

/// Des taches floues, de 0 à 1 : un nombre au hasard tous les `step` pixels, et un mélange entre eux. Le bord droit rejoint le bord gauche.
fn spots(x: u32, y: u32, step: u32) -> f32 {
    let corner = |column: u32, row: u32| noise((x / step + column) % (SIZE[0] / step) + step * 1000, (y / step + row) % (SIZE[1] / step));
    let [across, along] = [x, y].map(|position| smooth((position % step) as f32 / step as f32));
    let mix = |from: f32, to: f32, portion: f32| from + (to - from) * portion;
    mix(mix(corner(0, 0), corner(1, 0), across), mix(corner(0, 1), corner(1, 1), across), along)
}

/// Un nombre de 0 à 1, imprévisible mais toujours le même au même endroit.
fn noise(x: u32, y: u32) -> f32 {
    let mut hash = x.wrapping_mul(374_761_393).wrapping_add(y.wrapping_mul(668_265_263));
    hash = (hash ^ (hash >> 13)).wrapping_mul(1_274_126_177);
    ((hash ^ (hash >> 16)) & 0xffff) as f32 / 65_535.0
}
