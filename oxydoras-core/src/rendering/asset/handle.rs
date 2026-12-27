use std::cmp::Ordering;
use std::fmt::{Debug, Formatter};
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

/// Désigne une ressource sans la contenir. C'est un numéro : il se copie sans rien coûter, et tient dans un composant.
///
/// `T` empêche de confondre deux sortes de ressources. Un numéro ne sert qu'une fois : celui d'une ressource enlevée ne désigne plus rien,
/// et jamais une autre.
///
/// N'a de sens que pour la collection qui l'a donné, comme [`Meshes`](crate::rendering::asset::Meshes), et pour ses copies.
pub struct Handle<T> {
    id: u32,
    /// `fn() -> T` et non `T` : le handle ne contient pas de `T`, et peut changer de thread même si `T` ne le peut pas.
    kind: PhantomData<fn() -> T>,
}

impl<T> Handle<T> {
    pub(crate) fn new(id: u32) -> Self {
        Self { id, kind: PhantomData }
    }

    /// Les numéros se suivent à partir de 0 : ils servent de place dans un tableau.
    pub(crate) fn index(self) -> usize {
        self.id as usize
    }
}

// Écrits à la main : `derive` demanderait que `T` ait lui aussi ces capacités.
impl<T> Clone for Handle<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Handle<T> {}

impl<T> PartialEq for Handle<T> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl<T> Eq for Handle<T> {}

impl<T> PartialOrd for Handle<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Pour regrouper les objets qui partagent une ressource.
impl<T> Ord for Handle<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.id.cmp(&other.id)
    }
}

impl<T> Hash for Handle<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl<T> Debug for Handle<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let name = std::any::type_name::<T>();
        write!(f, "{}#{}", name.rsplit("::").next().unwrap_or(name), self.id)
    }
}
