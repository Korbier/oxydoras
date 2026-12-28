use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use tracing::error;
use crate::error::{CoreError, ErrorReport};
use crate::rendering::asset::loader::Recipes;
use crate::rendering::asset::priority::Rank;
use crate::rendering::asset::{AssetState, Handle, Loader, LoadingAsset, Priority, Progress, Tracker};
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
///
/// Pour ne pas bloquer le jeu avec un gros calcul, [déclarer](Self::declare) le mesh au lieu de l'ajouter.
#[derive(Debug, Clone)]
pub struct Meshes {
    shared: Arc<Shared>,
    recipes: Recipes<Mesh>,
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
    /// Pour demander ce qui manque au dessin.
    pub(crate) meshes: Meshes,
}

#[derive(Debug)]
pub(crate) enum MeshUpdate {
    Add(Handle<Mesh>, Mesh),
    Remove(Handle<Mesh>),
}

impl Meshes {
    pub fn new() -> (Self, MeshUpdates) {
        let progress = Arc::new(Progress::default());
        Self::tracked_by(Tracker::new(Arc::clone(&progress)), Loader::new(progress))
    }

    pub(super) fn tracked_by(tracker: Tracker, loader: Loader) -> (Self, MeshUpdates) {
        let (sender, receiver) = mpsc::channel();
        let tracker = Arc::new(tracker);
        let meshes = Self { shared: Arc::default(), recipes: Recipes::new(loader), tracker: Arc::clone(&tracker), updates: sender };
        (meshes.clone(), MeshUpdates { receiver, tracker, meshes })
    }

    /// Les mêmes meshes, avec un autre `Loader`.
    pub(super) fn with_loader(&self, loader: Loader) -> Self {
        Self { recipes: self.recipes.with_loader(loader), ..self.clone() }
    }

    /// Un mesh à calculer, comme un bout de terrain. `recipe` est appelée dans le thread de chargement, après la [demande](Self::request), et de
    /// nouveau si le jeu redemande le mesh après un échec. Le handle sert tout de suite : ses objets apparaissent à l'arrivée du mesh.
    ///
    /// ```
    /// use oxydoras_core::rendering::asset::Assets;
    /// use oxydoras_core::rendering::mesh::Mesh;
    ///
    /// let (assets, _updates) = Assets::new(); // `_updates` va au `Renderer`
    /// let planet = assets.meshes.declare(|| Ok(Mesh::sphere(256)));
    /// assets.meshes.request(planet);
    /// ```
    ///
    /// Pour un fichier : [`Model::declare_file`](crate::scene::Model::declare_file).
    pub fn declare(&self, recipe: impl Fn() -> Result<Mesh, CoreError> + Send + Sync + 'static) -> Handle<Mesh> {
        let handle = self.next_handle();
        self.recipes.insert(handle.index(), move || {
            let mesh = recipe()?;
            mesh.validate()?;
            Ok(with_tangents(mesh))
        });
        self.tracker.declare(handle.index(), None);
        handle
    }

    /// Demande un mesh déclaré. Il arrive tout seul, quelques frames plus tard : voir [`state`](Self::state). Sans effet s'il est déjà en route ou prêt.
    /// Le moteur le fait seul pour ce qui est dessiné : à appeler pour préparer la suite.
    ///
    /// Si la recette échoue, les journaux disent pourquoi, et ses objets ne sont pas dessinés. Le demander de nouveau la relance.
    pub fn request(&self, handle: Handle<Mesh>) {
        self.start(handle, true);
    }

    /// Comme [`request`](Self::request), avec une priorité qui ne dépend plus de la distance. Appelée de nouveau, elle la change, tant que le mesh
    /// attend. Marche aussi pour un mesh déjà en mémoire, qui attend le GPU.
    pub fn request_with(&self, handle: Handle<Mesh>, priority: Priority) {
        self.tracker.force(handle.index(), priority);
        self.start(handle, true);
    }

    /// Demandé avec d'autres. Ne remplace pas une priorité plus pressée.
    pub(crate) fn raise(&self, handle: Handle<Mesh>, priority: Priority) {
        self.tracker.raise(handle.index(), priority);
        self.start(handle, false);
    }

    /// Un objet dessiné s'en sert.
    pub(crate) fn request_seen(&self, handle: Handle<Mesh>, distance: f32) {
        self.tracker.see(handle.index(), distance);
        self.start(handle, false);
    }

    fn start(&self, handle: Handle<Mesh>, retry: bool) {
        if !self.tracker.can_start(handle.index(), retry) {
            return;
        }
        let (tracker, updates) = (Arc::clone(&self.tracker), self.updates.clone());
        self.recipes.request(handle.index(), &self.tracker, retry, move |mesh| match mesh {
            Ok(mesh) => tracker.finish_reading(handle.index(), mesh.size(), || send(&updates, MeshUpdate::Add(handle, mesh))),
            Err(reason) => {
                error!("{handle:?} ne sera pas dessiné : {}", ErrorReport::from(reason));
                tracker.fail(handle.index());
            }
        });
    }

    /// Envoie un mesh au GPU. Il est prêt dès la prochaine frame, ou après quelques-unes s'il est gros : voir [`state`](Self::state).
    ///
    /// Ses tangentes sont calculées ici, s'il en manque, dans le thread qui appelle. Pour un gros mesh, préférer [`declare`](Self::declare).
    ///
    /// Il est vérifié ici aussi, car un indice trop grand ferait lire au GPU les sommets d'un autre mesh. Le moteur n'en garde pas de copie : si le
    /// jeu en a encore besoin, il garde la sienne.
    pub fn add(&self, mesh: Mesh) -> Result<Handle<Mesh>, CoreError> {
        mesh.validate()?;
        Ok(self.insert(mesh))
    }

    /// Une forme de base. Elle n'est créée qu'à la première demande.
    pub fn shape(&self, shape: Shape) -> Handle<Mesh> {
        let mut shapes = self.shared.shapes.lock().expect("aucune panique possible pendant que le verrou est tenu");
        *shapes[shape as usize].get_or_insert_with(|| self.insert(shape.mesh()))
    }

    /// Libère la place du mesh sur le GPU. Les entités qui le portent encore ne sont plus dessinées. Sans effet s'il est déjà enlevé.
    pub fn remove(&self, mesh: Handle<Mesh>) {
        // Une forme enlevée sera recréée à la prochaine demande.
        let mut shapes = self.shared.shapes.lock().expect("aucune panique possible pendant que le verrou est tenu");
        shapes.iter_mut().filter(|shape| **shape == Some(mesh)).for_each(|shape| *shape = None);
        self.recipes.forget(mesh.index());
        self.tracker.remove(mesh.index(), || send(&self.updates, MeshUpdate::Remove(mesh)));
    }

    fn insert(&self, mesh: Mesh) -> Handle<Mesh> {
        let mesh = with_tangents(mesh);
        let handle = self.next_handle();
        // Avant l'envoi : le rendu peut le recevoir aussitôt.
        self.tracker.add(handle.index(), mesh.size());
        send(&self.updates, MeshUpdate::Add(handle, mesh));
        handle
    }

    fn next_handle(&self) -> Handle<Mesh> {
        Handle::new(self.shared.next_id.fetch_add(1, Ordering::Relaxed))
    }

    pub(crate) fn tracker(&self) -> &Tracker {
        &self.tracker
    }

    /// Où en est ce mesh. À jour à chaque frame, et lisible de partout.
    pub fn state(&self, handle: Handle<Mesh>) -> AssetState {
        self.tracker.state(handle.index())
    }

    /// Tout ce qui est en route, avec son nom.
    pub(super) fn loading(&self) -> Vec<(Rank, LoadingAsset)> {
        self.tracker.loading("Mesh")
    }
}

/// N'échoue que si le `Renderer` n'est plus là : le jeu se ferme, et plus rien ne sera dessiné.
fn send(updates: &Sender<MeshUpdate>, update: MeshUpdate) {
    let _ = updates.send(update);
}

fn with_tangents(mut mesh: Mesh) -> Mesh {
    if !mesh.has_tangents() {
        mesh.compute_tangents();
    }
    mesh
}

impl MeshUpdates {
    /// Dans l'ordre d'arrivée. `None` quand il ne reste rien : n'attend jamais.
    pub(crate) fn next(&self) -> Option<MeshUpdate> {
        self.receiver.try_recv().ok()
    }
}
