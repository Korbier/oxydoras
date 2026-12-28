//! Exemple : lire un modèle glTF, l'envoyer au GPU, et en poser plusieurs exemplaires dans la scène.
//!
//! Les fichiers sont écrits par le test, dans les deux formes de glTF : un `.gltf`, du texte qui cite d'autres fichiers, et un `.glb`, qui contient
//! tout. Certains sont abîmés exprès : le moteur doit les refuser en disant pourquoi, sans jamais paniquer.

mod common;
#[path = "common/picture.rs"]
mod picture;
#[path = "common/texture_columns.rs"]
mod texture_columns;

use std::fs;
use std::io::Cursor;
use std::path::PathBuf;

use bevy_ecs::prelude::*;
use image::{ImageFormat, Rgb, RgbImage, Rgba, RgbaImage};
use oxydoras_core::error::{CoreError, ErrorReport};
use oxydoras_core::glam::{Quat, Vec3, Vec4};
use oxydoras_core::rendering::asset::{Assets, Handle, Material};
use oxydoras_core::scene::{Appearance, ModelFile, ModelProblem, Scene, SceneView, SpawnedScene, Transform};
use texture_columns::rows_after;

/// Un dossier propre à chaque test : ils tournent en même temps.
fn folder(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("models").join(name);
    fs::create_dir_all(&folder).unwrap();
    folder
}

/// Écrit `model.gltf` dans le dossier du test, avec ses données dans `data.bin`, puis le lit.
fn load(name: &str, json: &str, data: &[u8]) -> Result<ModelFile, CoreError> {
    let folder = folder(name);
    fs::write(folder.join("data.bin"), data).unwrap();
    fs::write(folder.join("model.gltf"), json).unwrap();
    ModelFile::load(folder.join("model.gltf"))
}

#[track_caller]
fn problem(name: &str, json: &str, data: &[u8]) -> ModelProblem {
    match load(name, json, data) {
        Err(CoreError::ModelInvalidContent { cause, .. }) => cause,
        other => panic!("un modèle refusé était attendu : {other:?}"),
    }
}

/// Un carré d'un mètre : quatre positions, quatre coordonnées de texture, puis six indices.
fn square_data(indices: [u16; 6]) -> Vec<u8> {
    let positions = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0f32]].concat();
    let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0f32]].concat();
    let numbers = positions.into_iter().chain(uvs).flat_map(f32::to_le_bytes);
    numbers.chain(indices.into_iter().flat_map(u16::to_le_bytes)).collect()
}

const SQUARE: [u16; 6] = [0, 1, 2, 2, 3, 0];

/// Ce que tous les fichiers du test ont en commun : le carré, sans normales. `rest` donne les meshes et les nœuds.
fn square_json(rest: &str) -> String {
    format!(
        r#"{{
        "asset": {{ "version": "2.0" }},
        "buffers": [{{ "uri": "data.bin", "byteLength": 92 }}],
        "bufferViews": [
            {{ "buffer": 0, "byteOffset": 0, "byteLength": 48 }},
            {{ "buffer": 0, "byteOffset": 48, "byteLength": 32 }},
            {{ "buffer": 0, "byteOffset": 80, "byteLength": 12 }}
        ],
        "accessors": [
            {{ "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [0, 0, 0], "max": [1, 1, 0] }},
            {{ "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC2" }},
            {{ "bufferView": 2, "componentType": 5123, "count": 6, "type": "SCALAR" }}
        ],
        {rest}
    }}"#
    )
}

const ONE_SQUARE: &str = r#""meshes": [{ "name": "wall", "primitives": [{ "attributes": { "POSITION": 0, "TEXCOORD_0": 1 }, "indices": 2 }] }],
    "nodes": [{ "mesh": 0 }]"#;

/// Le bras porte la main. Les deux montrent le même mesh, et le bras deux fois : avec un matériau, et sans.
const ARM: &str = r#""scenes": [{ "nodes": [1] }], "scene": 0,
    "materials": [{ "name": "red", "pbrMetallicRoughness": { "baseColorFactor": [1, 0, 0, 1] } }],
    "meshes": [
        { "primitives": [{ "attributes": { "POSITION": 0 }, "indices": 2, "material": 0 }, { "attributes": { "POSITION": 0 }, "indices": 2 }] },
        { "primitives": [{ "attributes": { "POSITION": 0 }, "indices": 2, "material": 0 }] }
    ],
    "nodes": [
        { "name": "hand", "translation": [0, 2, 0], "scale": [0.5, 0.5, 0.5], "mesh": 1 },
        { "name": "arm", "translation": [10, 0, 0], "rotation": [0, 0, 0.70710677, 0.70710677], "mesh": 0, "children": [0, 2] },
        { "name": "hand", "mesh": 1, "matrix": [2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 2, 0, 0, 0, 5, 1] },
        { "name": "not in the scene", "mesh": 1 }
    ]"#;

#[test]
fn each_node_becomes_an_entity() -> Result<(), CoreError> {
    let mut scene = Scene::new();
    let (assets, _updates) = Assets::new();
    let file = load("arm", &square_json(ARM), &square_data(SQUARE))?;
    assert_eq!(file.meshes().len(), 3, "les deux mains partagent leur mesh");
    let model = file.upload(&assets)?;
    let first_root = model.spawn(scene.world_mut());
    let first = scene.world().get::<SpawnedScene>(first_root).expect("le modèle est déjà lu").clone();

    let arm = first.entity("arm")?;
    let hand = first.entity("hand")?; // la première des deux
    assert_eq!(scene.world().get::<Name>(first_root).map(Name::as_str), Some("model")); // le nom du fichier
    assert_eq!(scene.world().get::<ChildOf>(arm), Some(&ChildOf(first_root)));
    assert_eq!(scene.world().get::<ChildOf>(hand), Some(&ChildOf(arm)));
    assert!(first.entity("not in the scene").is_err());

    // Le bras est tourné d'un quart de tour : le haut de la main part vers -X.
    let corner = scene.world_from_entity(hand).unwrap().transform_point3(Vec3::ONE);
    assert!(corner.abs_diff_eq(Vec3::new(7.5, 0.5, 0.5), 1e-5), "{corner}");
    // Une matrice est découpée en position, rotation et échelle.
    let hands: Vec<_> = scene.world_mut().query::<(&Name, &Transform, &Appearance)>().iter(scene.world()).filter(|(name, ..)| name.as_str() == "hand").map(|(_, transform, appearance)| (*transform, *appearance)).collect();
    assert_eq!(hands[1].0, Transform { translation: Vec3::Z * 5.0, rotation: Quat::IDENTITY, scale: Vec3::splat(2.0) });
    assert_eq!(hands[0].1, hands[1].1);

    // Le bras a deux matériaux, donc deux entités de plus, une par matériau.
    let parts: Vec<_> = scene.world().get::<Children>(arm).unwrap().iter().filter(|&child| scene.world().get::<Name>(child).is_none()).map(|child| scene.world().get::<Appearance>(child).unwrap().material).collect();
    assert!(scene.world().get::<Appearance>(arm).is_none());
    assert_eq!(parts.len(), 2);
    assert_ne!(parts[0], parts[1], "une primitive sans matériau n'emprunte pas celui d'une autre");
    assert_eq!(parts[0], hands[0].1.material);

    // Un second exemplaire a ses entités, mais partage les ressources.
    let second_root = model.spawn(scene.world_mut());
    let second = scene.world().get::<SpawnedScene>(second_root).expect("le modèle est déjà lu");
    let appearance = |entity| scene.world().get::<Appearance>(entity);
    assert_eq!(appearance(second.entity("hand")?), appearance(hand));
    scene.world_mut().despawn(first_root);
    let mut view = SceneView::default();
    scene.build_view(1.0, &mut view);
    assert_eq!(view.objects.len(), 4, "il reste tout le second");
    Ok(())
}

#[test]
fn the_bounds_include_every_node() -> Result<(), CoreError> {
    let (min, max) = load("bounds", &square_json(ARM), &square_data(SQUARE))?.bounds().unwrap();
    // De la première main, à 2 m du bras, jusqu'à la seconde, à 5 m devant lui.
    assert!(min.abs_diff_eq(Vec3::new(7.5, 0.0, 0.0), 1e-5) && max.abs_diff_eq(Vec3::new(10.0, 2.0, 5.0), 1e-5), "{min} {max}");
    assert_eq!(load("nothing", r#"{ "asset": { "version": "2.0" }, "nodes": [{}] }"#, &[])?.bounds(), None);
    Ok(())
}

/// Sans normales dans le fichier, chaque triangle est une facette, avec ses propres sommets.
#[test]
fn missing_normals_give_flat_faces() -> Result<(), CoreError> {
    let mut folded = square_data(SQUARE);
    folded[44..48].copy_from_slice(&1.0f32.to_le_bytes()); // le dernier coin se soulève d'un mètre
    let file = load("folded", &square_json(ONE_SQUARE), &folded)?;
    let mesh = &file.meshes()[0];
    assert_eq!((mesh.vertices.len(), mesh.indices.len()), (6, 6));
    let normals: Vec<_> = mesh.vertices.iter().map(|vertex| vertex.normal).collect();
    assert_eq!(normals[..3], [Vec3::Z; 3]);
    assert!(normals[3..].iter().all(|normal| normal.abs_diff_eq(Vec3::new(1.0, -1.0, 1.0).normalize(), 1e-5)), "{normals:?}");
    assert!(mesh.vertices.iter().all(|vertex| vertex.tangent == Vec4::ZERO), "calculées plus tard, par `Meshes::add`");
    Ok(())
}

#[test]
fn a_dangerous_or_unknown_file_is_refused() {
    let square = square_json(ONE_SQUARE);
    let good = square_data(SQUARE);
    let reason = |name: &str, json: &str, data: &[u8]| match problem(name, json, data) {
        ModelProblem::InvalidMesh { mesh, reason } if mesh == "mesh n° 0 « wall »" => reason,
        other => panic!("{other}"),
    };

    // Le GPU lirait les sommets d'un autre mesh.
    assert!(reason("index", &square, &square_data([0, 1, 2, 2, 4, 0])).contains("l'indice 4 dépasse"));
    // Ces cas font paniquer le crate `gltf`, ou lui font oublier des données.
    for (name, from, to) in [
        ("count", r#""count": 6"#, r#""count": 7"#),
        ("empty", r#""count": 6"#, r#""count": 0"#),
        ("huge", r#""count": 6"#, r#""count": 18446744073709551615"#),
        ("view", r#""byteOffset": 80, "byteLength": 12"#, r#""byteOffset": 88, "byteLength": 12"#),
        ("type", r#""type": "VEC3""#, r#""type": "VEC2""#),
        ("float indices", r#""componentType": 5123"#, r#""componentType": 5126"#),
        ("counts", r#""count": 4, "type": "VEC2""#, r#""count": 3, "type": "VEC2""#),
        ("strip", r#""indices": 2 }"#, r#""indices": 2, "mode": 5 }"#),
        ("absent", r#""POSITION": 0"#, r#""POSITION": 9"#),
        ("no position", r#""POSITION": 0, "#, ""),
    ] {
        let broken = square.replacen(from, to, 1);
        assert_ne!(broken, square, "{name}");
        assert!(matches!(load(name, &broken, &good), Err(CoreError::ModelInvalidContent { .. } | CoreError::ModelInvalidGltf { .. })), "{name}");
    }
    assert_eq!(problem("short", &square, &good[..80]), ModelProblem::BufferTooShort { buffer: 0, expected: 92, actual: 80 });

    let extension = square.replacen(r#""asset""#, r#""extensionsRequired": ["KHR_draco_mesh_compression"], "asset""#, 1);
    assert_eq!(problem("extension", &extension, &good), ModelProblem::UnsupportedExtension { name: "KHR_draco_mesh_compression".to_string() });

    // Chercher les enfants d'une boucle ne finirait jamais.
    let nodes = |scene: &str, nodes: &str| format!(r#"{{ "asset": {{ "version": "2.0" }}, "scenes": [{{ "nodes": {scene} }}], "nodes": {nodes} }}"#);
    let is_not_a_tree = |name: &str, json: &str| matches!(problem(name, json, &[]), ModelProblem::NotATree { .. });
    assert!(is_not_a_tree("loop", &nodes("[0]", r#"[{ "children": [1] }, { "children": [0] }]"#)));
    assert!(is_not_a_tree("two parents", &nodes("[0, 1]", r#"[{ "children": [2] }, { "children": [2] }, {}]"#)));
}

#[test]
fn the_error_names_the_missing_file() {
    assert!(matches!(ModelFile::load("absent.glb"), Err(CoreError::ModelFileError { .. })));

    let folder = folder("missing data");
    let _ = fs::remove_file(folder.join("data.bin"));
    fs::write(folder.join("model.gltf"), square_json(ONE_SQUARE)).unwrap();
    let error = ModelFile::load(folder.join("model.gltf")).unwrap_err();
    let report = ErrorReport::from(error).to_string();
    assert!(report.starts_with("[Model] lecture impossible") && report.contains("data.bin") && report.contains("cause"), "{report}");

    assert!(matches!(load("text", "bonjour", &[]), Err(CoreError::ModelInvalidGltf { .. })));
}

/// Un `.glb` : un en-tête, le JSON, puis toutes les données. Chaque partie commence à un multiple de 4 octets.
fn glb(json: &str, data: &[u8]) -> Vec<u8> {
    let mut json = json.as_bytes().to_vec();
    json.resize(json.len().next_multiple_of(4), b' ');
    let mut data = data.to_vec();
    data.resize(data.len().next_multiple_of(4), 0);
    let size = |bytes: usize| (bytes as u32).to_le_bytes();
    [b"glTF".as_slice(), &size(2), &size(28 + json.len() + data.len()), &size(json.len()), b"JSON", &json, &size(data.len()), b"BIN\0", &data].concat()
}

/// Le même modèle dans un seul fichier, image comprise, puis dans plusieurs, dont une image illisible.
#[test]
fn images_come_with_the_model() -> Result<(), CoreError> {
    let picture = |color| {
        let mut file = Cursor::new(Vec::new());
        RgbImage::from_pixel(4, 4, Rgb(color)).write_to(&mut file, ImageFormat::Png).unwrap();
        file.into_inner()
    };
    let textured = |image: &str| {
        let rest = format!(r#""materials": [{{ "pbrMetallicRoughness": {{ "baseColorTexture": {{ "index": 0 }} }}, "normalTexture": {{ "index": 0 }} }}], "textures": [{{ "source": 0 }}], "images": [{image}], {ONE_SQUARE}"#);
        square_json(&rest.replace(r#""indices": 2"#, r#""indices": 2, "material": 0"#))
    };

    let green = picture([0, 255, 0]);
    let data = [square_data(SQUARE), green.clone()].concat();
    let json = textured(r#"{ "bufferView": 3 }"#)
        .replace(r#""uri": "data.bin", "byteLength": 92"#, &format!(r#""byteLength": {}"#, data.len()))
        .replace(r#""byteLength": 12 }"#, &format!(r#""byteLength": 12 }}, {{ "buffer": 0, "byteOffset": 92, "byteLength": {} }}"#, green.len()));
    let path = folder("one file").join("square.glb");
    fs::write(&path, glb(&json, &data)).unwrap();
    let inside = ModelFile::load(path)?;

    // Le nom d'un fichier y est écrit comme dans une adresse web : %20 est un espace.
    fs::write(folder("image").join("blue sky.png"), picture([0, 0, 255])).unwrap();
    let beside = load("image", &textured(r#"{ "uri": "blue%20sky.png" }"#), &square_data(SQUARE))?;
    let missing = load("missing image", &textured("{}"), &square_data(SQUARE))?;
    fs::write(folder("broken image").join("broken.png"), &green[..20]).unwrap();
    let broken = load("broken image", &textured(r#"{ "uri": "broken.png" }"#), &square_data(SQUARE))?;

    let rows = rows_after("texture.frag.spv", |assets, draw| draw(upload_materials([inside, beside, missing, broken], assets)?))?;
    if let Some(rows) = rows {
        let (green, blue, magenta) = ([0, 255, 0, 255], [0, 0, 255, 255], [255, 0, 255, 255]);
        assert_eq!(rows[..8], [green, green, blue, blue, magenta, magenta, magenta, magenta]);
    }
    Ok(())
}

/// Le métal, la rugosité et l'occlusion arrivent dans une ou deux images, et le shader n'en lit qu'une.
#[test]
fn the_surface_images_become_one() -> Result<(), CoreError> {
    let picture = |name: &str, side, color| RgbImage::from_pixel(side, side, Rgb(color)).save(folder("surface").join(name)).unwrap();
    picture("metal.png", 4, [0, 200, 100]);
    picture("occlusion.png", 8, [40, 9, 9]);
    picture("glow.png", 4, [255, 0, 0]);
    fs::write(folder("surface").join("broken.png"), b"bonjour").unwrap();
    let materials = |fields: &str| {
        let images = r#""textures": [{ "source": 0 }, { "source": 1 }, { "source": 2 }, { "source": 3 }],
            "images": [{ "uri": "metal.png" }, { "uri": "occlusion.png" }, { "uri": "glow.png" }, { "uri": "broken.png" }]"#;
        let square = ONE_SQUARE.replace(r#""indices": 2"#, r#""indices": 2, "material": 0"#);
        load("surface", &square_json(&format!(r#""materials": [{{ {fields} }}], {images}, {square}"#)), &square_data(SQUARE))
    };
    let metal = |texture: u32| format!(r#""pbrMetallicRoughness": {{ "metallicRoughnessTexture": {{ "index": {texture} }} }}"#);
    let show = |fields: [String; 4]| -> Result<Option<Vec<[u8; 4]>>, CoreError> {
        let files = fields.iter().map(|fields| materials(fields)).collect::<Result<Vec<_>, _>>()?;
        rows_after("surface.frag.spv", |assets, draw| draw(upload_materials(files, assets)?))
    };

    let rows = show([
        metal(0), // le rouge de cette image n'est pas une occlusion
        format!(r#"{}, "occlusionTexture": {{ "index": 1 }}"#, metal(0)),
        format!(r#"{}, "occlusionTexture": {{ "index": 0, "strength": 0.2 }}, "emissiveFactor": [0.6, 1, 1], "emissiveTexture": {{ "index": 2 }}"#, metal(0)),
        r#""occlusionTexture": { "index": 1 }, "emissiveTexture": { "index": 2 }"#.to_string(),
    ])?;
    if let Some(rows) = rows {
        let surfaces: Vec<_> = rows[..8].iter().step_by(2).copied().collect();
        assert_eq!(surfaces, [[255, 200, 100, 255], [40, 200, 100, 255], [204, 200, 100, 255], [40, 255, 255, 255]]);
        let lights: Vec<_> = rows[8..].iter().step_by(2).copied().collect();
        // `emissiveFactor` est noir par défaut : la dernière image ne brille pas.
        assert_eq!(lights, [[0, 0, 0, 255], [0, 0, 0, 255], [153, 0, 0, 255], [0, 0, 0, 255]]);
    }

    let rows = show([
        metal(3), // illisible : pas de métal
        format!(r#"{}, "occlusionTexture": {{ "index": 3 }}"#, metal(0)),
        format!(r#"{}, "occlusionTexture": {{ "index": 1, "texCoord": 1 }}"#, metal(0)),
        r#""emissiveFactor": [1, 1, 1], "emissiveTexture": { "index": 3 }"#.to_string(),
    ])?;
    if let Some(rows) = rows {
        let surfaces: Vec<_> = rows[..8].iter().step_by(2).copied().collect();
        assert_eq!(surfaces, [[255, 255, 0, 255], [255, 200, 100, 255], [255, 200, 100, 255], [255, 255, 255, 255]]);
        assert_eq!(rows[14], [255, 0, 255, 255], "magenta, comme une couleur illisible");
    }
    Ok(())
}

/// glTF multiplie l'opacité du matériau par celle de l'image, puis la compare au seuil, 0,5 par défaut.
#[test]
fn the_transparency_comes_with_the_material() -> Result<(), CoreError> {
    RgbaImage::from_pixel(4, 4, Rgba([255, 255, 255, 153])).save(folder("transparency").join("image.png")).unwrap(); // 0,6
    let square = ONE_SQUARE.replace(r#""indices": 2"#, r#""indices": 2, "material": 0"#);
    let show = |fields: [&str; 4]| -> Result<Option<Vec<[u8; 4]>>, CoreError> {
        let material = |[opacity, mode]: [&str; 2]| format!(r#"{{ "pbrMetallicRoughness": {{ "baseColorFactor": [1, 1, 1, {opacity}], "baseColorTexture": {{ "index": 0 }} }}, {mode} }}"#);
        let json = |fields: &str| {
            let (opacity, mode) = fields.split_once(' ').unwrap();
            square_json(&format!(r#""materials": [{}], "textures": [{{ "source": 0 }}], "images": [{{ "uri": "image.png" }}], {square}"#, material([opacity, mode])))
        };
        let files = fields.iter().map(|fields| load("transparency", &json(fields), &square_data(SQUARE))).collect::<Result<Vec<_>, _>>()?;
        rows_after("opacity.frag.spv", |assets, draw| draw(upload_materials(files, assets)?))
    };
    let first_row = |rows: Vec<[u8; 4]>| [0, 2, 4, 6].map(|index: usize| rows[index][0]);

    let rows = show([r#"0.5 "alphaMode": "OPAQUE""#, r#"0.25 "alphaMode": "BLEND""#, r#"1 "alphaMode": "MASK""#, r#"0.5 "alphaMode": "MASK""#])?;
    if let Some(rows) = rows {
        assert_eq!(first_row(rows), [255, 38, 255, 0]);
    }
    let mask = |opacity, cutoff| format!(r#"{opacity} "alphaMode": "MASK", "alphaCutoff": {cutoff}"#);
    let fields = [mask("1", "0.7"), mask("0.5", "0.2"), mask("0", "0.2"), mask("0", "0")];
    let rows = show([&fields[0], &fields[1], &fields[2], &fields[3]])?;
    if let Some(rows) = rows {
        assert_eq!(first_row(rows), [0, 255, 0, 255], "un seuil nul garde tout");
    }
    Ok(())
}

/// Le matériau de chaque modèle, quand il n'en a qu'un.
fn upload_materials<const N: usize>(files: impl IntoIterator<Item = ModelFile>, assets: &Assets) -> Result<[Handle<Material>; N], CoreError> {
    let materials = files.into_iter().map(|file| {
        let mut scene = Scene::new();
        file.upload(assets)?.spawn(scene.world_mut());
        Ok(scene.world_mut().query::<&Appearance>().single(scene.world()).unwrap().material)
    });
    Ok(materials.collect::<Result<Vec<_>, CoreError>>()?.try_into().unwrap())
}
