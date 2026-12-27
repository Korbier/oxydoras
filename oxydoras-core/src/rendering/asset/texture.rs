use std::sync::LazyLock;
use crate::error::CoreError;

/// Une image à poser sur un mesh. Le jeu la donne à [`Textures`](crate::rendering::asset::Textures), et met le handle reçu dans un
/// [`Material`](crate::rendering::asset::Material).
///
/// ```
/// use oxydoras_core::rendering::asset::Texture;
///
/// let checkerboard = Texture::from_fn(256, 256, |x, y| if (x / 32 + y / 32) % 2 == 0 { [230, 230, 230, 255] } else { [40, 40, 40, 255] });
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Texture {
    /// En pixels, de 1 à [`MAX_SIZE`](Self::MAX_SIZE).
    pub width: u32,
    pub height: u32,

    /// Rouge, vert, bleu et opacité, ligne par ligne en partant du haut. Les couleurs sont en sRGB, comme dans un PNG ou un sélecteur de
    /// couleurs : le GPU les convertit en les lisant.
    pub pixels: Vec<[u8; 4]>,
}

impl Texture {
    /// Ce que tout GPU accepte.
    pub const MAX_SIZE: u32 = 4096;

    /// Une texture calculée. `color` reçoit la colonne et la ligne de chaque pixel, à partir d'en haut à gauche.
    pub fn from_fn(width: u32, height: u32, color: impl Fn(u32, u32) -> [u8; 4]) -> Self {
        let color = &color;
        Self { width, height, pixels: (0..height).flat_map(|y| (0..width).map(move |x| color(x, y))).collect() }
    }

    /// Refuse une texture que le GPU ne pourrait pas lire. [`Textures::add`](crate::rendering::asset::Textures::add) l'appelle.
    pub fn validate(&self) -> Result<(), CoreError> {
        let Self { width, height, pixels } = self;
        let sizes = 1..=Self::MAX_SIZE;
        if !sizes.contains(width) || !sizes.contains(height) {
            return Err(CoreError::TextureInvalid { reason: format!("{width} × {height} pixels : il en faut de 1 à {} de chaque côté", Self::MAX_SIZE) });
        }
        let expected = *width as usize * *height as usize;
        if pixels.len() != expected {
            return Err(CoreError::TextureInvalid { reason: format!("{} pixels au lieu de {expected}, pour {width} × {height}", pixels.len()) });
        }
        Ok(())
    }

    /// La même image, deux fois plus petite : un niveau de mipmap. `None` quand il ne reste qu'un pixel. La texture doit être valide.
    ///
    /// De loin, un pixel de l'écran couvre beaucoup de pixels de la texture. En lire un seul la ferait scintiller : le GPU lit à la place une
    /// version déjà réduite.
    pub fn next_mip_level(&self) -> Option<Self> {
        if (self.width, self.height) == (1, 1) {
            return None;
        }
        let (width, height) = ((self.width / 2).max(1), (self.height / 2).max(1));
        // Les pixels à réunir : deux de chaque côté, ou trois si la taille est impaire, pour n'en oublier aucun.
        let covered = |index: u32, size: u32, smaller: u32| index * size / smaller..((index + 1) * size).div_ceil(smaller);

        Some(Self::from_fn(width, height, |x, y| {
            let mut light = [0.0; 3];
            let mut opacity = 0;
            let mut count = 0;
            for row in covered(y, self.height, height) {
                for column in covered(x, self.width, width) {
                    let [red, green, blue, alpha] = self.pixels[(row * self.width + column) as usize];
                    for (sum, color) in light.iter_mut().zip([red, green, blue]) {
                        *sum += SRGB.light[color as usize];
                    }
                    opacity += u32::from(alpha);
                    count += 1;
                }
            }
            let [red, green, blue] = light.map(|sum| SRGB.color(sum / count as f32));
            [red, green, blue, ((opacity + count / 2) / count) as u8]
        }))
    }
}

/// Passer du sRGB à la quantité de lumière, et l'inverse. La moyenne de deux couleurs se fait sur la lumière : faite sur le sRGB, elle serait
/// trop sombre, et les textures s'assombriraient en s'éloignant.
struct Srgb {
    light: [f32; 256],
    /// La lumière à mi-chemin entre une couleur et la suivante.
    limits: [f32; 255],
}

static SRGB: LazyLock<Srgb> = LazyLock::new(|| {
    let light = |color: f32| {
        let color = color / 255.0;
        if color <= 0.04045 { color / 12.92 } else { ((color + 0.055) / 1.055).powf(2.4) }
    };
    Srgb {
        light: std::array::from_fn(|color| light(color as f32)),
        limits: std::array::from_fn(|color| light(color as f32 + 0.5)),
    }
});

impl Srgb {
    fn color(&self, light: f32) -> u8 {
        self.limits.partition_point(|limit| *limit < light) as u8
    }
}
