use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use crate::rendering::asset::{AssetState, Handle, Tracker};
use crate::error::CoreError;
use crate::rendering::mesh::{Mesh, Shape};

/// Les meshes du jeu, côté jeu. Se clone pour servir à plusieurs endroits, y compris dans un autre thread : tous les clones partagent les
/// mêmes meshes.
///
/// ```
/// use oxydoras_core::rendering::asset::Meshes;
/// use oxydoras_core::error::CoreError;
/// use oxydoras_core::rendering::mesh::{Mesh, Shape};
///
/// # fn main() -> Result<(), CoreError> {
/// // `updates` est pour le `Renderer`, qui le donne à `GpuMeshes`.
/// let (meshes, updates) = Meshes::new();
///
/// let cube = meshes.shape(Shape::Cube);
/// let mountain = Mesh::sphere(64); // ou des sommets calculés par le jeu
/// let mountain = meshes.add(mountain)?;
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct Meshes {
    shared: Arc<Shared>,
    tracker: Arc<Tracker>,
    updates: Sender<MeshUpdate>,
}

#[derive(Debug, Default)]
struct Shared {
    next_id: AtomicU32,
    /// Les formes déjà demandées, dans l'ordre de `Shape::ALL`.
    shapes: Mutex<[Option<Handle<Mesh>>; Shape::ALL.len()]>,
}

/// Les meshes en route vers le GPU. Il n'y en a qu'un par [`Meshes`] : il va au `Renderer`, qui le donne à
/// [`GpuMeshes`](crate::rendering::GpuMeshes).
#[derive(Debug)]
pub struct MeshUpdates {
    receiver: Receiver<MeshUpdate>,
    pub(crate) tracker: Arc<Tracker>,
}

#[derive(Debug)]
pub(crate) enum MeshUpdate {
    Add(Handle<Mesh>, Mesh),
    Remove(Handle<Mesh>),
}

impl Meshes {
    pub fn new() -> (Self, MeshUpdates) {
        Self::tracked_by(Tracker::default())
    }

    pub(super) fn tracked_by(tracker: Tracker) -> (Self, MeshUpdates) {
        let (sender, receiver) = mpsc::channel();
        let tracker = Arc::new(tracker);
        (Self { shared: Arc::default(), tracker: Arc::clone(&tracker), updates: sender }, MeshUpdates { receiver, tracker })
    }

    /// Envoie un mesh au GPU. Il est prêt dès la prochaine frame, ou après quelques-unes s'il est gros : voir [`state`](Self::state).
    ///
    /// Ses tangentes sont calculées ici, s'il en manque. Cela se passe sur le CPU, dans le thread qui appelle.
    ///
    /// Il est vérifié ici aussi, car un indice trop grand ferait lire au GPU les sommets d'un autre mesh. Le moteur n'en garde pas de copie : si le
    /// jeu en a encore besoin, il garde la sienne.
    pub fn add(&self, mesh: Mesh) -> Result<Handle<Mesh>, CoreError> {
        mesh.validate()?;
        Ok(self.send(mesh))
    }

    /// Une forme de base. Elle n'est créée qu'à la première demande.
    pub fn shape(&self, shape: Shape) -> Handle<Mesh> {
        let mut shapes = self.shared.shapes.lock().expect("aucune panique possible pendant que le verrou est tenu");
        *shapes[shape as usize].get_or_insert_with(|| self.send(shape.mesh()))
    }

    /// Libère la place du mesh sur le GPU. Les entités qui le portent encore ne sont plus dessinées. Sans effet s'il est déjà enlevé.
    pub fn remove(&self, mesh: Handle<Mesh>) {
        // Une forme enlevée sera recréée à la prochaine demande.
        let mut shapes = self.shared.shapes.lock().expect("aucune panique possible pendant que le verrou est tenu");
        shapes.iter_mut().filter(|shape| **shape == Some(mesh)).for_each(|shape| *shape = None);
        self.tracker.remove(mesh.index());
        self.push(MeshUpdate::Remove(mesh));
    }

    fn send(&self, mut mesh: Mesh) -> Handle<Mesh> {
        if !mesh.has_tangents() {
            mesh.compute_tangents();
        }
        let handle = Handle::new(self.shared.next_id.fetch_add(1, Ordering::Relaxed));
        // Avant l'envoi : le rendu peut le recevoir aussitôt.
        self.tracker.add(handle.index(), mesh.size());
        self.push(MeshUpdate::Add(handle, mesh));
        handle
    }

    /// Où en est ce mesh. À jour à chaque frame, et lisible de partout.
    pub fn state(&self, handle: Handle<Mesh>) -> AssetState {
        self.tracker.state(handle.index())
    }

    /// Tout ce qui est en route, avec son nom.
    pub(super) fn loading(&self) -> Vec<(String, AssetState)> {
        self.tracker.loading().into_iter().map(|(index, state)| (format!("{:?}", Handle::<Mesh>::new(index as u32)), state)).collect()
    }

    fn push(&self, update: MeshUpdate) {
        // N'échoue que si le `Renderer` n'est plus là : le jeu se ferme, et plus rien ne sera dessiné.
        let _ = self.updates.send(update);
    }
}

impl MeshUpdates {
    /// Dans l'ordre d'arrivée. `None` quand il ne reste rien : n'attend jamais.
    pub(crate) fn next(&self) -> Option<MeshUpdate> {
        self.receiver.try_recv().ok()
    }
}
