//! Les images du niveau, calculées. Chacune prend du temps, comme un gros fichier à lire. Aucune fonction ici ne connaît le moteur de chargement.

use std::f32::consts::TAU;

use oxydoras_core::glam::Vec3;
use oxydoras_core::rendering::asset::Texture;

fn pixel(color: Vec3) -> [u8; 4] {
    let [red, green, blue] = (color * 255.0).to_array().map(|value| value as u8);
    [red, green, blue, 255]
}

/// Un nombre de 0 à 1 qui a l'air pris au hasard, mais toujours le même pour la même place.
fn noise(x: u32, y: u32, seed: u32) -> f32 {
    let mixed = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ seed.wrapping_mul(2_246_822_519)).wrapping_mul(3_266_489_917);
    ((mixed ^ (mixed >> 15)) & 0xffff) as f32 / 65535.0
}

/// Des briques de cette couleur, chacune un peu différente.
pub fn bricks(size: u32, color: Vec3) -> Texture {
    let (width, height) = (size / 16, size / 16);
    Texture::from_fn(size, size, |x, y| {
        let row = y / height;
        let shifted = x + if row % 2 == 0 { 0 } else { width / 2 };
        let is_joint = shifted % width < size / 256 || y % height < size / 256;
        pixel(if is_joint {
            Vec3::splat(0.55)
        } else {
            color * (0.8 + 0.2 * noise((shifted / width) % 16, row, 1) + 0.06 * noise(x, y, 2))
        })
    })
}

/// Un carrelage de deux couleurs.
pub fn tiles(size: u32, light: Vec3, dark: Vec3) -> Texture {
    let side = size / 8;
    Texture::from_fn(size, size, |x, y| {
        let color = if (x / side + y / side).is_multiple_of(2) { light } else { dark };
        let is_joint = x % side < size / 256 || y % side < size / 256;
        pixel(if is_joint { Vec3::splat(0.3) } else { color * (0.93 + 0.07 * noise(x, y, 3)) })
    })
}

/// Des planches, pour les caisses.
pub fn planks(size: u32) -> Texture {
    let width = size / 6;
    Texture::from_fn(size, size, |x, y| {
        let plank = x / width;
        let vein = ((x % width) as f32 * 0.25 + (y as f32 / size as f32 * TAU * 2.0 + plank as f32).sin() * 3.0).sin();
        let shade = if x % width < size / 128 { 0.35 } else { 0.85 + 0.1 * vein + 0.15 * noise(plank, 0, 4) };
        pixel(Vec3::new(0.62, 0.42, 0.24) * shade)
    })
}

/// Des vagues de couleur, réglées par le numéro du tableau.
pub fn painting(size: u32, number: u32) -> Texture {
    let seed = number as f32;
    let (across, up, twist) = (2.0 + (seed * 1.7) % 4.0, 1.0 + (seed * 2.3) % 5.0, 1.0 + seed % 3.0);
    Texture::from_fn(size, size, |x, y| {
        let (u, v) = (x as f32 / size as f32 * TAU, y as f32 / size as f32 * TAU);
        let wave = (u * across + (v * twist).sin() * 2.0).sin() + (v * up + (u * twist).cos() * 2.0).sin();
        pixel(Vec3::from_array([0.0, 1.3, 2.6].map(|shift| 0.5 + 0.5 * (wave * 1.5 + seed + shift).sin())))
    })
}

/// Un menhir : des couches de pierre, teintées par son numéro.
pub fn stone(size: u32, number: u32) -> Texture {
    let tint = Vec3::new(0.55, 0.5, 0.45) + Vec3::new(noise(number, 0, 5), noise(number, 1, 5), noise(number, 2, 5)) * 0.35;
    Texture::from_fn(size, size, |x, y| {
        let (u, v) = (x as f32 / size as f32 * TAU, y as f32 / size as f32 * TAU);
        let layer = ((v * 5.0 + (u * 2.0 + number as f32).sin()) * 1.5).sin();
        pixel((tint * (0.8 + 0.12 * layer + 0.12 * noise(x, y, number))).min(Vec3::ONE))
    })
}

pub fn grass(size: u32) -> Texture {
    Texture::from_fn(size, size, |x, y| pixel(Vec3::new(0.2, 0.36, 0.13) * (0.75 + 0.3 * noise(x / 4, y / 4, 6) + 0.2 * noise(x, y, 7))))
}
