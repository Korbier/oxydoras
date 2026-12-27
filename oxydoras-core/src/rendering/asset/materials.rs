use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use glam::Vec3;
use crate::rendering::asset::{Handle, Material};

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
    updates: Sender<MaterialUpdate>,
}

#[derive(Debug, Default)]
struct Shared {
    next_id: AtomicU32,
    colors: Mutex<Colors>,
}

/// Les couleurs déjà demandées. Un nombre à virgule ne peut pas servir de clé, mais ses bits le peuvent.
type Colors = HashMap<[u32; 3], Handle<Material>>;

/// Les matériaux en route vers le GPU. Il n'y en a qu'un par [`Materials`] : il va au `Renderer`, qui le donne à
/// [`GpuMaterials`](crate::rendering::GpuMaterials).
#[derive(Debug)]
pub struct MaterialUpdates(Receiver<MaterialUpdate>);

#[derive(Debug)]
pub(crate) enum MaterialUpdate {
    Add(Handle<Material>, Material),
    Set(Handle<Material>, Material),
    Remove(Handle<Material>),
}

impl Materials {
    pub fn new() -> (Self, MaterialUpdates) {
        let (sender, receiver) = mpsc::channel();
        (Self { shared: Arc::default(), updates: sender }, MaterialUpdates(receiver))
    }

    /// Envoie un matériau au GPU. Il est prêt dès la prochaine frame.
    pub fn add(&self, material: Material) -> Handle<Material> {
        let handle = Handle::new(self.shared.next_id.fetch_add(1, Ordering::Relaxed));
        self.push(MaterialUpdate::Add(handle, material));
        handle
    }

    /// Une simple couleur. La même couleur donne toujours le même matériau, tant qu'il n'est ni changé ni enlevé.
    pub fn color(&self, color: Vec3) -> Handle<Material> {
        *self.colors().entry(color.to_array().map(f32::to_bits)).or_insert_with(|| self.add(Material::color(color)))
    }

    /// Remplace un matériau, pour toutes les entités qui le portent. Sans effet s'il a été enlevé.
    pub fn set(&self, handle: Handle<Material>, material: Material) {
        self.forget_color(handle);
        self.push(MaterialUpdate::Set(handle, material));
    }

    /// Libère la place du matériau sur le GPU. Les entités qui le portent encore deviennent magenta, pour que l'oubli se voie. Sans effet
    /// s'il est déjà enlevé.
    pub fn remove(&self, handle: Handle<Material>) {
        self.forget_color(handle);
        self.push(MaterialUpdate::Remove(handle));
    }

    /// Ce matériau n'est plus celui de sa couleur : elle en aura un nouveau à la prochaine demande.
    fn forget_color(&self, handle: Handle<Material>) {
        self.colors().retain(|_, color| *color != handle);
    }

    fn colors(&self) -> MutexGuard<'_, Colors> {
        self.shared.colors.lock().expect("aucune panique possible pendant que le verrou est tenu")
    }

    fn push(&self, update: MaterialUpdate) {
        // N'échoue que si le `Renderer` n'est plus là : le jeu se ferme, et plus rien ne sera dessiné.
        let _ = self.updates.send(update);
    }
}

impl MaterialUpdates {
    /// Dans l'ordre d'arrivée. `None` quand il ne reste rien : n'attend jamais.
    pub(crate) fn next(&self) -> Option<MaterialUpdate> {
        self.0.try_recv().ok()
    }
}
