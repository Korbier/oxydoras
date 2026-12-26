use glam::Mat4;

/// L'objectif de la caméra : ce qui entre dans l'image, avec la perspective.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Projection {
    /// L'angle de vue de haut en bas, en radians. La largeur suit la forme de la fenêtre.
    pub vertical_fov: f32,

    /// Plus près, rien n'est dessiné.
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
    /// De la caméra vers l'écran de Vulkan : Y vers le bas, profondeur de 1 au plus près à 0 au plus loin. `aspect_ratio` est la largeur divisée
    /// par la hauteur.
    ///
    /// Cette profondeur inversée garde sa précision au loin : à 500 m, elle distingue deux surfaces séparées de moins d'un millimètre. Dans
    /// l'autre sens, il leur faudrait 30 cm. `Pipeline` et `VkRenderingAttachmentInfo::depth` suivent la même règle.
    pub fn clip_from_view(&self, aspect_ratio: f32) -> Mat4 {
        // `near` et `far` sont échangés exprès : c'est ce qui inverse la profondeur.
        glam::camera::rh::proj::vulkan::perspective(self.vertical_fov, aspect_ratio, self.far, self.near)
    }
}
