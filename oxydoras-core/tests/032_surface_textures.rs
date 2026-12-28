//! Exemple : changer le métal, la rugosité, l'occlusion et l'émission à chaque pixel, avec deux textures.
//!
//! La première contient trois nombres par pixel : l'occlusion dans le rouge, la rugosité dans le vert, le métal dans le bleu. Le shader les lit avec
//! `read_surface`, de `material.glsl`. Le test relit une image pour vérifier chacun.

mod common;
#[path = "common/picture.rs"]
mod picture;
#[path = "common/texture_columns.rs"]
mod texture_columns;

use oxydoras_core::error::CoreError;
use oxydoras_core::glam::Vec3;
use oxydoras_core::rendering::asset::{Material, Materials, Texture, TextureKind};
use texture_columns::rows_after;

const MAGENTA: [u8; 4] = [255, 0, 255, 255];
const NO_LIGHT: [u8; 4] = [0, 0, 0, 255];

/// Des nombres, et non des couleurs : le GPU doit les lire tels quels.
fn surface(occlusion: u8, roughness: u8, metallic: u8) -> Texture {
    Texture { kind: TextureKind::Data, ..Texture::from_fn(4, 4, |_, _| [occlusion, roughness, metallic, 255]) }
}

/// Un pixel par matériau : ses quatre colonnes en ont deux chacune.
fn one_per_column(row: &[[u8; 4]]) -> [[u8; 4]; 4] {
    [0, 2, 4, 6].map(|index| row[index])
}

#[test]
fn a_texture_multiplies_each_number() -> Result<(), CoreError> {
    let rows = rows_after("surface.frag.spv", |assets, draw| {
        let worn = Some(assets.textures.add(surface(51, 102, 204))?);
        let red = Some(assets.textures.add(Texture::from_fn(4, 4, |_, _| [255, 0, 0, 255]))?);
        let materials = [
            Material { metallic: 0.2, roughness: 0.6, emissive: Vec3::Y, ..Default::default() }, // sans texture, rien ne change
            Material { metallic: 1.0, roughness: 1.0, surface_texture: worn, ..Default::default() },
            Material {
                metallic: 0.0,
                roughness: 0.5,
                surface_texture: worn,
                emissive: Vec3::new(0.4, 1.0, 1.0),
                emissive_texture: red,
                ..Default::default()
            },
            Material { emissive_texture: red, ..Default::default() }, // `emissive` est noir
        ];
        draw(materials.map(|material| assets.materials.add(material)))
    })?;
    if let Some(rows) = rows {
        assert_eq!(one_per_column(&rows[..8]), [[255, 153, 51, 255], [51, 102, 204, 255], [51, 51, 0, 255], [255, 128, 0, 255]]);
        assert_eq!(one_per_column(&rows[8..]), [[0, 255, 0, 255], NO_LIGHT, [102, 0, 0, 255], NO_LIGHT]);
    }
    Ok(())
}

/// Un matériau garde le handle d'une texture enlevée : il montre du magenta, et jamais la texture qui a pris sa place.
#[test]
fn a_removed_texture_is_replaced() -> Result<(), CoreError> {
    let rows = rows_after("surface.frag.spv", |assets, draw| {
        let worn = assets.textures.add(surface(51, 102, 204))?;
        let glow = assets.textures.add(Texture::from_fn(4, 4, |_, _| [0, 255, 0, 255]))?;
        let full = Material { metallic: 1.0, roughness: 1.0, emissive: Vec3::ONE, ..Default::default() };
        let [surface_only, light_only] = [Material { surface_texture: Some(worn), ..full }, Material { emissive_texture: Some(glow), ..full }].map(|material| assets.materials.add(material));
        draw([surface_only, light_only, surface_only, light_only])?;
        assets.textures.remove(worn);
        assets.textures.remove(glow);
        for _ in 0..4 {
            assets.textures.add(surface(1, 2, 3))?;
            draw([surface_only, light_only, surface_only, light_only])?;
        }
        Ok(())
    })?;
    if let Some(rows) = rows {
        assert_eq!((rows[0], rows[8 + 2]), (MAGENTA, MAGENTA));
    }
    Ok(())
}

#[test]
fn two_textures_make_two_materials() -> Result<(), CoreError> {
    let (assets, _updates) = oxydoras_core::rendering::asset::Assets::new();
    let (materials, _updates) = Materials::new();
    let texture = Some(assets.textures.add(surface(255, 255, 255))?);
    let plain = materials.shared(Material::default());
    assert_ne!(materials.shared(Material { surface_texture: texture, ..Default::default() }), plain);
    assert_ne!(materials.shared(Material { emissive_texture: texture, ..Default::default() }), plain);
    Ok(())
}
