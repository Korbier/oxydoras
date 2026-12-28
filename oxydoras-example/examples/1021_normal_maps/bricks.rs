//! Un mur de briques calculé : sa couleur, et son relief.

use oxydoras_core::glam::Vec3;
use oxydoras_core::rendering::asset::Texture;

/// La taille des textures, et celle d'une brique avec son joint, en pixels.
const SIZE: [u32; 2] = [1024, 512];
const BRICK: [u32; 2] = [128, 64];

/// La demi-largeur du joint, puis celle du bord arrondi de la brique, en pixels.
const JOINT: f32 = 3.0;
const BEVEL: f32 = 6.0;

/// La même image que le relief, en couleurs : des briques rouges, et des joints gris.
pub fn color() -> Texture {
    Texture::from_fn(SIZE[0], SIZE[1], |x, y| {
        let Place { row, column, edge } = place(x, y);
        let grain = 0.85 + 0.15 * noise(x, y);
        let color = if edge < JOINT {
            Vec3::new(150.0, 145.0, 135.0)
        } else {
            Vec3::new(170.0, 85.0, 60.0) * (0.75 + 0.35 * noise(column, row))
        };
        let [red, green, blue] = (color * grain).to_array().map(|value| value as u8);
        [red, green, blue, 255]
    })
}

/// Le moteur transforme cette hauteur en normales.
pub fn relief() -> Texture {
    Texture::normal_map(SIZE[0], SIZE[1], |x, y| {
        let Place { row, column, edge } = place(x, y);
        // Des joints creux de 5 pixels, des bords arrondis, et des briques plus ou moins enfoncées. Le grain est bien plus fin.
        let rise = ((edge - JOINT) / BEVEL).clamp(0.0, 1.0);
        let brick = 5.0 + 1.5 * noise(column + 100, row);
        rise * (2.0 - rise) * brick + 0.35 * noise(x, y)
    })
}

/// Où tombe un pixel : dans quelle brique, et à combien de pixels de son bord.
struct Place {
    row: u32,
    column: u32,
    edge: f32,
}

fn place(x: u32, y: u32) -> Place {
    let row = y / BRICK[1];
    // Une rangée sur deux est décalée d'une demi-brique.
    let shifted = (x + row % 2 * BRICK[0] / 2) % SIZE[0];
    let to_edge = |position: u32, size: u32| (position % size).min(size - 1 - position % size) as f32;
    Place { row, column: shifted / BRICK[0], edge: to_edge(shifted, BRICK[0]).min(to_edge(y, BRICK[1])) }
}

/// Un nombre de 0 à 1, imprévisible mais toujours le même au même endroit.
fn noise(x: u32, y: u32) -> f32 {
    let mut hash = x.wrapping_mul(374_761_393).wrapping_add(y.wrapping_mul(668_265_263));
    hash = (hash ^ (hash >> 13)).wrapping_mul(1_274_126_177);
    ((hash ^ (hash >> 16)) & 0xffff) as f32 / 65_535.0
}
