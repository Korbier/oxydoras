//! Exemple : donner des textures au rendu, et les poser sur des objets.
//!
//! Le jeu fournit des pixels et reçoit un handle, à mettre dans un matériau. Dans le `Renderer`, `GpuTextures` range toutes les textures dans un
//! seul tableau, où le shader cherche celle de chaque matériau. Le test relit une image pour vérifier les couleurs.

mod common;
#[path = "common/picture.rs"]
mod picture;
#[path = "common/texture_columns.rs"]
mod texture_columns;

use oxydoras_core::rendering::asset::{Assets, Material, Texture, TextureKind};
use oxydoras_core::error::CoreError;
use oxydoras_core::rendering::GpuTextures;
use oxydoras_core::glam::Vec3;
use texture_columns::rows_after;

const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const WHITE: [u8; 4] = [255; 4];
const MAGENTA: [u8; 4] = [255, 0, 255, 255];
const BLACK: [u8; 4] = [0, 0, 0, 255];

#[test]
fn refuses_a_texture_the_gpu_cannot_read() {
    let (assets, _updates) = Assets::new();
    let texture = |width, height, count| Texture { width, height, pixels: vec![RED; count], kind: TextureKind::Color };
    assert!(assets.textures.add(texture(3, 2, 6)).is_ok());
    for wrong in [texture(0, 2, 0), texture(3, 2, 5), texture(3, 2, 7), texture(Texture::MAX_SIZE + 1, 1, Texture::MAX_SIZE as usize + 1)] {
        assert!(matches!(assets.textures.add(wrong), Err(CoreError::TextureInvalid { .. })));
    }
}

#[test]
fn each_mip_level_is_half_the_size() {
    let mut level = Texture::from_fn(20, 5, |_, _| [200, 100, 3, 255]);
    let mut sizes = vec![(level.width, level.height)];
    while let Some(next) = level.next_mip_level() {
        next.validate().unwrap();
        assert!(next.pixels.iter().all(|pixel| *pixel == [200, 100, 3, 255]), "une couleur unie reste la même");
        sizes.push((next.width, next.height));
        level = next;
    }
    assert_eq!(sizes, [(20, 5), (10, 2), (5, 1), (2, 1), (1, 1)]);

    // La moitié de la lumière du blanc s'écrit 188 en sRGB, et non 128.
    let half = Texture::from_fn(2, 2, |x, y| if x == y { WHITE } else { BLACK }).next_mip_level().unwrap();
    assert_eq!(half.pixels, [[188, 188, 188, 255]]);
    // Avec une taille impaire, la dernière colonne compte aussi.
    let third = Texture::from_fn(3, 1, |x, _| if x == 2 { WHITE } else { BLACK }).next_mip_level().unwrap();
    assert_eq!(third.pixels, [[156, 156, 156, 255]]);
}

fn plain(color: [u8; 4]) -> Texture {
    Texture::from_fn(4, 4, |_, _| color)
}

#[test]
fn a_texture_covers_the_object() -> Result<(), CoreError> {
    let rows = rows_after("texture.frag.spv", |assets, draw| {
        let four_colors = assets.textures.add(Texture { width: 2, height: 2, pixels: vec![RED, GREEN, BLUE, WHITE], kind: TextureKind::Color })?;
        let white = assets.textures.add(plain(WHITE))?;
        // De loin, un damier fin se réduit à sa couleur moyenne.
        let checkerboard = assets.textures.add(Texture::from_fn(256, 256, |x, y| if (x + y) % 2 == 0 { WHITE } else { BLACK }))?;
        let materials = [Material::textured(four_colors), Material::color(Vec3::X), Material { base_color: Vec3::Y, ..Material::textured(white) }, Material::textured(checkerboard)];
        draw(materials.map(|material| assets.materials.add(material)))
    })?;
    if let Some(rows) = rows {
        // La moitié de la lumière : l'image du test n'est pas en sRGB.
        let grey = rows[6];
        assert!(grey[0].abs_diff(128) <= 1, "{grey:?}");
        assert_eq!(rows[..8], [RED, GREEN, RED, RED, GREEN, GREEN, grey, grey]);
        assert_eq!(rows[8..], [BLUE, WHITE, RED, RED, GREEN, GREEN, grey, grey]);
    }
    Ok(())
}

/// Le GPU dessine encore les frames précédentes pendant que le tableau change.
#[test]
fn replaces_textures_while_the_gpu_is_drawing() -> Result<(), CoreError> {
    let rows = rows_after("texture.frag.spv", |assets, draw| {
        let kept = assets.materials.add(Material::textured(assets.textures.add(plain(RED))?));
        let removed = assets.textures.add(plain(WHITE))?;
        let orphan = assets.materials.add(Material::textured(removed));
        let mut texture = assets.textures.add(plain(WHITE))?;
        let changing = assets.materials.add(Material::textured(texture));
        draw([kept, orphan, changing, kept])?;

        // La place d'une texture enlevée sert à une suivante : `orphan` ne doit jamais la montrer.
        assets.textures.remove(removed);
        for color in [RED, BLUE, RED, BLUE, RED, GREEN] {
            assets.textures.remove(texture);
            assets.textures.remove(texture); // sans effet
            texture = assets.textures.add(plain(color))?;
            assets.materials.set(changing, Material::textured(texture));
            draw([kept, orphan, changing, kept])?;
        }
        Ok(())
    })?;
    if let Some(rows) = rows {
        assert_eq!(rows[..8], [RED, RED, MAGENTA, MAGENTA, GREEN, GREEN, RED, RED]);
    }
    Ok(())
}

#[test]
fn replaces_what_does_not_fit() -> Result<(), CoreError> {
    let rows = rows_after("texture.frag.spv", |assets, draw| {
        // Trois places sont prises par le moteur : du blanc, du magenta, et une normal map sans relief.
        let textures = (0..GpuTextures::MAX_TEXTURES - 2).map(|_| assets.textures.add(Texture::from_fn(1, 1, |_, _| GREEN))).collect::<Result<Vec<_>, _>>()?;
        let [first, .., last, too_many] = textures[..] else { unreachable!() };
        let [first, last, too_many] = [first, last, too_many].map(|texture| assets.materials.add(Material::textured(texture)));
        draw([first, last, too_many, first])
    })?;
    if let Some(rows) = rows {
        assert_eq!(rows[..8], [GREEN, GREEN, GREEN, GREEN, MAGENTA, MAGENTA, GREEN, GREEN]);
    }
    Ok(())
}
