use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use glam::Vec3;
use crate::rendering::asset::priority::Rank;
use crate::rendering::asset::{AssetState, Handle, LoadingAsset, Material, Priority, Progress, Texture, Textures, Tracker, Transparency};

/// Les matériaux du jeu, côté jeu. Comme [`Meshes`](crate::rendering::asset::Meshes), se clone pour servir à plusieurs endroits et dans d'autres threads.
///
/// Un matériau sert à autant d'entités qu'on veut : le changer les change toutes.
///
/// ```
/// use oxydoras_core::rendering::asset::{Material, Materials};
/// use oxydoras_core::glam::Vec3;
///
/// // `updates` est pour le `Renderer`, qui le donne à `GpuMaterials`.
/// let (materials, updates) = Materials::new();
///
/// let lamp = materials.add(Material { emissive: Vec3::ONE, ..Default::default() });
/// materials.set(lamp, Material::default()); // éteint toutes les lampes
/// ```
#[derive(Debug, Clone)]
pub struct Materials {
    shared: Arc<Shared>,
    /// Pour demander celles d'un matériau.
    textures: Textures,
    tracker: Arc<Tracker>,
    updates: Sender<MaterialUpdate>,
}

#[derive(Debug, Default)]
struct Shared {
    next_id: AtomicU32,
    descriptions: Mutex<Descriptions>,
    /// Ce que contient chaque matériau, pour savoir quelles textures il attend.
    contents: Mutex<HashMap<Handle<Material>, Material>>,
}

/// Les descriptions déjà demandées.
type Descriptions = HashMap<Key, Handle<Material>>;

/// Une description de matériau, comparable. Un nombre à virgule ne peut pas servir de clé, mais ses bits le peuvent.
type Key = ([[u32; 3]; 2], [u32; 2], [Option<Handle<Texture>>; 4], (u8, u32), bool);

fn key(material: &Material) -> Key {
    // Sans `..` : un nouveau champ de `Material` doit être ajouté ici, et le compilateur le rappelle.
    let Material {
        base_color,
        base_color_texture,
        normal_map,
        surface_texture,
        metallic,
        roughness,
        emissive,
        emissive_texture,
        transparency,
        double_sided,
    } = *material;
    let transparency = match transparency {
        Transparency::Opaque => (0, 0),
        Transparency::Cutout { threshold } => (1, threshold.to_bits()),
        Transparency::Blended { opacity } => (2, opacity.to_bits()),
    };
    ([base_color, emissive].map(|color| color.to_array().map(f32::to_bits)), [metallic, roughness].map(f32::to_bits), [base_color_texture, normal_map, surface_texture, emissive_texture], transparency, double_sided)
}

/// Les matériaux en route vers le GPU. Il n'y en a qu'un par [`Materials`] : il va au `Renderer`, qui le donne à
/// [`GpuMaterials`](crate::rendering::GpuMaterials).
#[derive(Debug)]
pub struct MaterialUpdates {
    receiver: Receiver<MaterialUpdate>,
    pub(crate) tracker: Arc<Tracker>,
    /// Pour demander ce qui manque au dessin.
    pub(crate) materials: Materials,
}

#[derive(Debug)]
pub(crate) enum MaterialUpdate {
    Add(Handle<Material>, Material),
    Set(Handle<Material>, Material),
    Remove(Handle<Material>),
}

impl Materials {
    pub fn new() -> (Self, MaterialUpdates) {
        Self::tracked_by(Tracker::new(Arc::new(Progress::default())), Textures::new().0)
    }

    pub(super) fn tracked_by(tracker: Tracker, textures: Textures) -> (Self, MaterialUpdates) {
        let (sender, receiver) = mpsc::channel();
        let tracker = Arc::new(tracker);
        let materials = Self { shared: Arc::default(), textures, tracker: Arc::clone(&tracker), updates: sender };
        (materials.clone(), MaterialUpdates { receiver, tracker, materials })
    }

    /// Les mêmes matériaux, qui demandent leurs textures à cette copie de la collection.
    pub(super) fn with_textures(&self, textures: Textures) -> Self {
        Self { textures, ..self.clone() }
    }

    /// Envoie un matériau au GPU. Il est prêt en même temps que la dernière de ses textures. D'ici là, ses objets ne sont pas dessinés.
    ///
    /// Si une de ses textures est seulement déclarée, il est [`Declared`](AssetState::Declared) lui aussi. Le moteur la demande dès qu'un objet dessiné
    /// porte ce matériau, et le jeu peut le faire avant avec [`request`](Self::request).
    pub fn add(&self, material: Material) -> Handle<Material> {
        let handle = Handle::new(self.shared.next_id.fetch_add(1, Ordering::Relaxed));
        // Avant l'envoi : le rendu peut le recevoir aussitôt. Sa taille ne compte pas : seules ses textures le font attendre.
        if material.textures().any(|texture| self.textures.state(texture) == AssetState::Declared) {
            self.tracker.declare(handle.index(), None);
        } else {
            self.tracker.add(handle.index(), 0);
        }
        self.contents().insert(handle, material);
        self.push(MaterialUpdate::Add(handle, material));
        handle
    }

    /// Demande toutes les textures d'un matériau : voir [`Textures::request`]. Le moteur le fait seul pour ce qui est dessiné.
    pub fn request(&self, handle: Handle<Material>) {
        self.each_texture(handle, |texture| self.textures.request(texture));
    }

    /// Comme [`request`](Self::request), avec une priorité imposée à chaque texture : voir [`Textures::request_with`].
    pub fn request_with(&self, handle: Handle<Material>, priority: Priority) {
        self.each_texture(handle, |texture| self.textures.request_with(texture, priority));
    }

    /// Demandé avec d'autres ressources. Ne remplace pas une priorité plus pressée.
    pub(crate) fn raise(&self, handle: Handle<Material>, priority: Priority) {
        self.each_texture(handle, |texture| self.textures.raise(texture, priority));
    }

    /// Un objet dessiné le porte.
    pub(crate) fn request_seen(&self, handle: Handle<Material>, distance: f32) {
        self.each_texture(handle, |texture| self.textures.request_seen(texture, distance));
    }

    fn each_texture(&self, handle: Handle<Material>, request: impl Fn(Handle<Texture>)) {
        self.textures_of(handle).into_iter().for_each(request);
        self.tracker.queue(handle.index());
    }

    /// Vide s'il a été enlevé.
    pub(crate) fn textures_of(&self, handle: Handle<Material>) -> Vec<Handle<Texture>> {
        self.contents().get(&handle).into_iter().flat_map(Material::textures).collect()
    }

    fn contents(&self) -> MutexGuard<'_, HashMap<Handle<Material>, Material>> {
        self.shared.contents.lock().expect("aucune panique possible pendant que le verrou est tenu")
    }

    pub(crate) fn tracker(&self) -> &Tracker {
        &self.tracker
    }

    /// Comme [`add`](Self::add), mais la même description donne toujours le même matériau, tant qu'il n'est ni changé ni enlevé. Un niveau relu
    /// dix fois ne remplit donc pas la mémoire du GPU.
    pub fn shared(&self, material: Material) -> Handle<Material> {
        *self.descriptions().entry(key(&material)).or_insert_with(|| self.add(material))
    }

    /// Une simple couleur, partagée elle aussi : la même couleur donne toujours le même matériau.
    pub fn color(&self, color: Vec3) -> Handle<Material> {
        self.shared(Material::color(color))
    }

    /// Remplace un matériau, pour toutes les entités qui le portent. Sans effet s'il a été enlevé.
    ///
    /// Si le nouveau a des textures encore en route, l'ancien reste affiché jusqu'à leur arrivée.
    pub fn set(&self, handle: Handle<Material>, material: Material) {
        self.forget_description(handle);
        if let Some(content) = self.contents().get_mut(&handle) {
            *content = material;
        }
        self.push(MaterialUpdate::Set(handle, material));
    }

    /// Libère la place du matériau sur le GPU. Les entités qui le portent encore deviennent magenta, pour que l'oubli se voie. Sans effet
    /// s'il est déjà enlevé.
    pub fn remove(&self, handle: Handle<Material>) {
        self.forget_description(handle);
        self.contents().remove(&handle);
        self.tracker.remove(handle.index(), || self.push(MaterialUpdate::Remove(handle)));
    }

    /// Ce matériau ne correspond plus à sa description : elle en aura un nouveau à la prochaine demande.
    fn forget_description(&self, handle: Handle<Material>) {
        self.descriptions().retain(|_, shared| *shared != handle);
    }

    fn descriptions(&self) -> MutexGuard<'_, Descriptions> {
        self.shared.descriptions.lock().expect("aucune panique possible pendant que le verrou est tenu")
    }

    /// Où en est ce matériau : `Declared` tant que personne n'a demandé ses textures, `Queued` tant qu'il attend ses textures, puis `Ready`. À jour à chaque frame, et lisible de partout.
    pub fn state(&self, handle: Handle<Material>) -> AssetState {
        self.tracker.state(handle.index())
    }

    /// Tout ce qui est en route, avec son nom.
    pub(super) fn loading(&self) -> Vec<(Rank, LoadingAsset)> {
        self.tracker.loading("Material")
    }

    fn push(&self, update: MaterialUpdate) {
        // N'échoue que si le `Renderer` n'est plus là : le jeu se ferme, et plus rien ne sera dessiné.
        let _ = self.updates.send(update);
    }
}

impl MaterialUpdates {
    /// Dans l'ordre d'arrivée. `None` quand il ne reste rien : n'attend jamais.
    pub(crate) fn next(&self) -> Option<MaterialUpdate> {
        self.receiver.try_recv().ok()
    }
}
