use std::collections::BTreeSet;
use bevy_ecs::prelude::{Children, Entity, World};
use crate::rendering::asset::{Assets, Handle, LoadingProgress, Material, Priority, Texture};
use crate::rendering::mesh::Mesh;
use crate::scene::model::AwaitedModel;
use crate::scene::{Appearance, Model};

/// Les ressources d'une partie de la scène, demandées ensemble par [`Scene::request`](crate::scene::Scene::request).
#[derive(Debug, Clone)]
pub struct LoadingGroup {
    assets: Assets,
    meshes: BTreeSet<Handle<Mesh>>,
    textures: BTreeSet<Handle<Texture>>,
    materials: BTreeSet<Handle<Material>>,
    models: Vec<Model>,
}

impl LoadingGroup {
    pub(super) fn request(world: &World, roots: impl IntoIterator<Item = Entity>, assets: &Assets, priority: Priority) -> Self {
        let mut group = Self {
            assets: assets.clone(),
            meshes: BTreeSet::new(),
            textures: BTreeSet::new(),
            materials: BTreeSet::new(),
            models: Vec::new(),
        };
        let mut stack: Vec<_> = roots.into_iter().collect();
        while let Some(entity) = stack.pop() {
            if let Some(appearance) = world.get::<Appearance>(entity) {
                group.meshes.insert(appearance.mesh);
                group.materials.insert(appearance.material);
            }
            if let Some(AwaitedModel(model)) = world.get(entity) {
                group.models.push(model.clone());
            }
            stack.extend(world.get::<Children>(entity).into_iter().flatten());
        }
        // Dix exemplaires du même modèle ne comptent qu'une fois, comme dix objets du même mesh.
        group.models.sort_by_key(Model::index);
        group.models.dedup_by_key(|model| model.index());

        group.meshes.iter().for_each(|mesh| assets.meshes.raise(*mesh, priority));
        for material in &group.materials {
            assets.materials.raise(*material, priority);
            group.textures.extend(assets.materials.textures_of(*material));
        }
        group.models.iter().for_each(|model| model.raise(priority));
        group
    }

    /// Où en est ce groupe, sans compter le reste du jeu. Pour la barre d'un écran de chargement, et pour savoir quand le quitter.
    ///
    /// Un modèle compte pour une ressource tant qu'il n'est pas lu, puis ses meshes, ses textures et ses matériaux s'ajoutent. Un échec ne fait pas
    /// attendre.
    pub fn progress(&self) -> LoadingProgress {
        let mut progress = LoadingProgress::default();
        let Self { assets, meshes, textures, materials, models } = self;
        // Les modèles d'abord : leur contenu est déjà en route quand ils sont prêts.
        models.iter().for_each(|model| model.count_in(&mut progress));
        meshes.iter().for_each(|mesh| assets.meshes.tracker().count_in(mesh.index(), &mut progress));
        textures.iter().for_each(|texture| assets.textures.tracker().count_in(texture.index(), &mut progress));
        materials.iter().for_each(|material| assets.materials.tracker().count_in(material.index(), &mut progress));
        progress
    }
}
