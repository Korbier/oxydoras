use crate::scene::Camera;

/// Désigne une caméra de [`Cameras`]. N'a de sens que pour la liste qui l'a donné, et pour ses copies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CameraId(u32);

/// Les caméras d'une scène, pour la montrer sous plusieurs angles.
///
/// Il y en a toujours au moins une, et l'une d'elles est la principale. Un jeu à une seule caméra ne se sert que de
/// [`main`](Self::main) et de [`main_mut`](Self::main_mut).
///
/// ```
/// use oxydoras_core::glam::Vec3;
/// use oxydoras_core::scene::{Camera, Cameras};
///
/// let mut cameras = Cameras::new(Camera::new(Vec3::new(0.0, 2.0, 5.0)));
/// let player = cameras.main_id();
/// let mut above = Camera::new(Vec3::new(0.0, 50.0, 0.0));
/// above.look_at(Vec3::ZERO);
/// let above = cameras.add(above);
///
/// cameras.set_main(above); // changer d'angle
/// assert!(cameras.get(player).is_some()); // l'autre caméra est toujours là
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Cameras {
    /// Dans l'ordre des ajouts. Il y en a peu : les parcourir suffit pour en trouver une.
    cameras: Vec<(CameraId, Camera)>,
    /// Toujours présente dans `cameras`.
    main: CameraId,
    /// Un numéro ne sert qu'une fois : celui d'une caméra enlevée n'en désigne jamais une autre.
    next_id: u32,
}

impl Default for Cameras {
    fn default() -> Self {
        Self::new(Camera::default())
    }
}

impl Cameras {
    pub fn new(main: Camera) -> Self {
        Self { cameras: vec![(CameraId(0), main)], main: CameraId(0), next_id: 1 }
    }

    /// Ajoute une caméra, sans changer la principale.
    pub fn add(&mut self, camera: Camera) -> CameraId {
        let id = CameraId(self.next_id);
        self.next_id += 1;
        self.cameras.push((id, camera));
        id
    }

    /// Enlève une caméra et la rend. `None`, sans rien enlever, si c'est la principale ou si elle n'existe plus.
    pub fn remove(&mut self, id: CameraId) -> Option<Camera> {
        if id == self.main {
            return None;
        }
        let index = self.cameras.iter().position(|(other, _)| *other == id)?;
        Some(self.cameras.remove(index).1)
    }

    pub fn main_id(&self) -> CameraId {
        self.main
    }

    pub fn main(&self) -> &Camera {
        self.get(self.main).expect("la caméra principale ne peut pas être enlevée")
    }

    pub fn main_mut(&mut self) -> &mut Camera {
        self.get_mut(self.main).expect("la caméra principale ne peut pas être enlevée")
    }

    /// Choisit la caméra principale. `false`, sans rien changer, si cette caméra n'existe plus.
    pub fn set_main(&mut self, id: CameraId) -> bool {
        let exists = self.get(id).is_some();
        if exists {
            self.main = id;
        }
        exists
    }

    /// `None` si la caméra a été enlevée.
    pub fn get(&self, id: CameraId) -> Option<&Camera> {
        self.cameras.iter().find(|(other, _)| *other == id).map(|(_, camera)| camera)
    }

    /// `None` si la caméra a été enlevée.
    pub fn get_mut(&mut self, id: CameraId) -> Option<&mut Camera> {
        self.cameras.iter_mut().find(|(other, _)| *other == id).map(|(_, camera)| camera)
    }

    /// Toutes les caméras, dans l'ordre des ajouts.
    pub fn iter(&self) -> impl Iterator<Item = (CameraId, &Camera)> {
        self.cameras.iter().map(|(id, camera)| (*id, camera))
    }
}
