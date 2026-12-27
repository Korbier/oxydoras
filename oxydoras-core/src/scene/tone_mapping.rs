/// Comment ramener la lumière de la scène à ce qu'un écran sait afficher, entre 0 et 1.
///
/// Le jeu la règle dans [`SceneView::tone_mapping`](crate::scene::SceneView::tone_mapping), et peut la changer à chaque frame. Elle n'a d'effet
/// que si le `Renderer` a une passe [`FullScreenPass::tone_mapping`](crate::rendering::passes::FullScreenPass::tone_mapping).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ToneMapping {
    pub curve: ToneCurve,

    /// Éclaircit ou assombrit toute l'image, avant la courbe. Se compte comme sur un appareil photo : +1 double la lumière, -1 la divise par deux,
    /// et 0 ne change rien.
    pub exposure: f32,
}

/// La courbe qui comprime les fortes lumières. Sans elle, tout ce qui dépasse 1 serait coupé : plus de détail, et des teintes fausses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u32)]
pub enum ToneCurve {
    /// `c / (1 + c)`. La plus simple : du détail partout, mais une image plus sombre et un peu délavée.
    Reinhard = 0,

    /// Contrastée, proche du cinéma. Les teintes vives se décalent : un orange très éclairé tire vers le jaune.
    Aces = 1,

    /// Garde les couleurs des matériaux, et ne comprime que les fortes lumières. Assombrit un peu les tons très sombres.
    #[default]
    Neutral = 2,
}

impl ToneMapping {
    /// Par combien multiplier la lumière avant la courbe.
    pub fn light_factor(&self) -> f32 {
        self.exposure.exp2()
    }
}
