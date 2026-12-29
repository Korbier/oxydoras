//! Exemple : envoyer de grosses ressources au GPU en plusieurs frames, et suivre leur avancement.
//!
//! Chaque frame a un budget. Une ressource qui le dépasse arrive par morceaux, et ses objets n'apparaissent qu'une fois complets. Le jeu peut lire
//! l'état de chacune à tout moment, avec le handle reçu au début.

mod common;
#[path = "common/picture.rs"]
mod picture;
#[path = "common/texture_columns.rs"]
mod texture_columns;

use oxydoras_core::error::CoreError;
use oxydoras_core::glam::{Mat4, Vec2, Vec3};
use oxydoras_core::rendering::asset::{AssetState, Assets, Handle, Material, Texture, TextureKind};
use oxydoras_core::rendering::mesh::{Mesh, Vertex};
use oxydoras_core::scene::ObjectView;
use texture_columns::draw_textured_objects;

/// Le plus petit budget que le moteur accepte.
const BUDGET: u64 = 64 * 1024;
/// La taille de l'image, et celle des grandes textures : un pixel de l'une montre exactement un pixel de l'autre.
const SIDE: u32 = 256;

/// Le fond de l'image.
const NOTHING: [u8; 4] = [0; 4];
const RED: [u8; 4] = [255, 0, 0, 255];
const MAGENTA: [u8; 4] = [255, 0, 255, 255];

/// Un carré qui couvre toute l'image, coupé en `cells` × `cells` cases.
fn full_screen(cells: u32) -> Mesh {
    let vertices = (0..=cells).flat_map(|y| (0..=cells).map(move |x| Vec2::new(x as f32, y as f32) / cells as f32));
    let cell = |x: u32, y: u32| {
        let first = y * (cells + 1) + x;
        let [a, b, c, d] = [first, first + 1, first + cells + 2, first + cells + 1];
        [a, b, c, c, d, a, a, c, b, c, a, d] // visible des deux côtés
    };
    Mesh {
        vertices: vertices.map(|uv| Vertex { position: (uv * 2.0 - 1.0).extend(0.0), normal: Vec3::Z, uv, tangent: Vec3::X.extend(1.0) }).collect(),
        indices: (0..cells).flat_map(|y| (0..cells).flat_map(move |x| cell(x, y))).collect(),
        ..Default::default()
    }
}

/// Chaque pixel est différent de tous les autres. `blue` distingue les textures.
fn gradient(blue: u8) -> Texture {
    Texture { kind: TextureKind::Data, ..Texture::from_fn(SIDE, SIDE, |x, y| [x as u8, y as u8, blue, 255]) }
}

fn object(mesh: Handle<Mesh>, material: Handle<Material>) -> ObjectView {
    ObjectView::new(Mat4::IDENTITY, mesh, material)
}

fn sent(state: AssetState) -> u64 {
    match state {
        AssetState::Uploading { sent, .. } => sent,
        _ => 0,
    }
}

type Draw<'a> = &'a mut dyn FnMut(&[ObjectView]) -> Result<(), CoreError>;

fn picture_after(play: impl FnOnce(&Assets, Draw) -> Result<(), CoreError>) -> Result<Option<Vec<[u8; 4]>>, CoreError> {
    draw_textured_objects((SIDE, SIDE), BUDGET, play)
}

#[test]
fn a_large_texture_arrives_whole() -> Result<(), CoreError> {
    let picture = picture_after(|assets, draw| {
        let texture = assets.textures.add(gradient(7))?;
        let material = assets.materials.add(Material::textured(texture));
        let object = object(assets.meshes.add(full_screen(1))?, material);
        let AssetState::Queued { size } = assets.textures.state(texture) else { panic!("rien n'est encore envoyé") };
        assert_eq!(assets.progress().count, 3);

        let (mut frames, mut previous) = (0, 0);
        while !assets.progress().is_complete() {
            draw(&[object])?;
            frames += 1;
            let state = assets.textures.state(texture);
            if state.is_loading() {
                assert!(sent(state) > previous && sent(state) - previous <= BUDGET, "{state:?} après {previous}");
                assert_eq!(assets.materials.state(material), AssetState::Queued { size: 0 }, "il attend sa texture");
                previous = sent(state);
            }
        }
        assert!((size.div_ceil(BUDGET)..size.div_ceil(BUDGET) + 3).contains(&frames), "{frames} frames pour {size} octets");
        assert_eq!((assets.textures.state(texture), assets.materials.state(material)), (AssetState::Ready, AssetState::Ready));
        Ok(())
    })?;
    // La frame qui finit l'envoi montre déjà l'objet.
    if let Some(picture) = picture {
        assert!(picture == gradient(7).pixels, "chaque pixel doit être à sa place");
    }
    Ok(())
}

#[test]
fn a_large_mesh_arrives_whole() -> Result<(), CoreError> {
    let mut frames = 0;
    let picture = picture_after(|assets, draw| {
        let material = assets.materials.add(Material::textured(assets.textures.add(gradient(7))?));
        // Un petit d'abord, pour que le grand ne commence pas à la place 0.
        assets.meshes.add(full_screen(2))?;
        let object = object(assets.meshes.add(full_screen(100))?, material);
        while !assets.progress().is_complete() {
            draw(&[object])?;
            frames += 1;
        }
        Ok(())
    })?;
    if let Some(picture) = picture {
        assert!(frames > 10, "{frames} frames");
        assert!(picture == gradient(7).pixels, "chaque triangle doit être à sa place");
    }
    Ok(())
}

/// Rien à l'écran, plutôt qu'un objet blanc.
#[test]
fn an_incomplete_object_is_not_drawn() -> Result<(), CoreError> {
    let picture = picture_after(|assets, draw| {
        let square = assets.meshes.add(full_screen(1))?;
        let material = assets.materials.add(Material::textured(assets.textures.add(gradient(7))?));
        for _ in 0..3 {
            draw(&[object(square, material)])?;
        }
        assert_eq!(assets.meshes.state(square), AssetState::Ready);
        assert!(assets.materials.state(material).is_loading());
        Ok(())
    })?;
    assert!(picture.is_none_or(|picture| picture.iter().all(|pixel| *pixel == NOTHING)));
    Ok(())
}

/// Un objet déjà visible ne disparaît pas quand il change de texture.
#[test]
fn a_material_keeps_its_old_texture_while_waiting() -> Result<(), CoreError> {
    let play = |extra_frames: usize| {
        picture_after(move |assets, draw| {
            let square = assets.meshes.add(full_screen(1))?;
            let old = assets.textures.add(Texture::from_fn(4, 4, |_, _| RED))?;
            let material = assets.materials.add(Material::textured(old));
            draw(&[object(square, material)])?;

            // D'abord un changement vite remplacé par un autre : seul le dernier compte.
            assets.materials.set(material, Material::textured(assets.textures.add(gradient(1))?));
            let new = assets.textures.add(gradient(9))?;
            assets.materials.set(material, Material::textured(new));
            for _ in 0..2 {
                draw(&[object(square, material)])?;
            }
            assert_eq!(assets.materials.state(material), AssetState::Ready);
            for _ in 0..extra_frames {
                draw(&[object(square, material)])?;
            }
            assert_eq!(assets.textures.state(new).is_loading(), extra_frames == 0);
            Ok(())
        })
    };
    if let (Some(during), Some(after)) = (play(0)?, play(20)?) {
        assert!(during.iter().all(|pixel| *pixel == RED));
        assert!(after == gradient(9).pixels);
    }
    Ok(())
}

/// Ce qui est enlevé en route laisse sa place, alors que le GPU y écrit encore.
#[test]
fn a_loading_can_be_cancelled() -> Result<(), CoreError> {
    let picture = picture_after(|assets, draw| {
        let square = assets.meshes.add(full_screen(1))?;
        for turn in 0..4 {
            let texture = assets.textures.add(gradient(turn))?;
            let material = assets.materials.add(Material::textured(texture));
            let mesh = assets.meshes.add(full_screen(60))?;
            // Un mesh passe avant les textures : ce tour enlève l'un ou l'autre à moitié envoyé.
            for _ in 0..1 + turn * 4 {
                draw(&[object(mesh, material)])?;
            }
            assets.meshes.remove(mesh);
            assets.textures.remove(texture);
            assert_eq!((assets.meshes.state(mesh), assets.textures.state(texture)), (AssetState::Removed, AssetState::Removed));
            draw(&[object(square, material)])?;
            assert!(assets.progress().is_complete(), "{:?}", assets.loading_report());
        }

        let material = assets.materials.add(Material::textured(assets.textures.add(gradient(7))?));
        let mesh = assets.meshes.add(full_screen(60))?;
        while !assets.progress().is_complete() {
            draw(&[object(mesh, material)])?;
        }
        Ok(())
    })?;
    assert!(picture.is_none_or(|picture| picture == gradient(7).pixels));

    // Une texture enlevée avant d'arriver est un oubli comme un autre : son matériau devient magenta.
    let picture = picture_after(|assets, draw| {
        let square = assets.meshes.add(full_screen(1))?;
        let texture = assets.textures.add(gradient(7))?;
        let material = assets.materials.add(Material::textured(texture));
        draw(&[object(square, material)])?;
        assets.textures.remove(texture);
        draw(&[object(square, material)])
    })?;
    assert!(picture.is_none_or(|picture| picture.iter().all(|pixel| *pixel == MAGENTA)));
    Ok(())
}

#[test]
fn reports_what_is_on_its_way() -> Result<(), CoreError> {
    let (assets, _updates) = Assets::new();
    let texture = assets.textures.add(Texture::from_fn(1, 1, |_, _| RED))?;
    assets.materials.add(Material::textured(texture));
    let report = assets.loading_report();
    assert_eq!(report.progress.remaining, 2);
    let assets: Vec<_> = report.assets.iter().map(|asset| (asset.name.as_str(), asset.state)).collect();
    assert_eq!(assets, [("Texture#0", AssetState::Queued { size: 4 }), ("Material#0", AssetState::Queued { size: 0 })]);
    assert_eq!(AssetState::Uploading { sent: 3 * 512 * 1024, size: 8 * 1024 * 1024 }.to_string(), "envoi : 1.5 / 8.0 Mio");
    Ok(())
}
