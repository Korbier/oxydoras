use glam::Mat4;

/// L'objectif de la caméra : ce qui entre dans l'image, avec la perspective.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Projection {
    /// L'angle de vue de haut en bas, en radians. La largeur suit la forme de la fenêtre.
    pub vertical_fov: f32,

    /// Plus près, rien n'est dessiné. Éviter les valeurs minuscules : la précision de la profondeur se concentre près de ce plan.
    pub near: f32,

    /// Plus loin, rien n'est dessiné.
    pub far: f32,
}

impl Default for Projection {
    fn default() -> Self {
        Self { vertical_fov: 60_f32.to_radians(), near: 0.1, far: 1000.0 }
    }
}

impl Projection {
    /// De la caméra vers l'écran de Vulkan : Y vers le bas, profondeur de 0 à 1. `aspect_ratio` est la largeur divisée par la hauteur.
    pub fn clip_from_view(&self, aspect_ratio: f32) -> Mat4 {
        glam::camera::rh::proj::vulkan::perspective(self.vertical_fov, aspect_ratio, self.near, self.far)
    }
}
