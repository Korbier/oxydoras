use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use glam::Vec3;
use tracing::warn;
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

    /// Rouge, vert, bleu et opacité, ligne par ligne en partant du haut.
    pub pixels: Vec<[u8; 4]>,

    pub kind: TextureKind,
}

/// Ce que veulent dire les nombres d'une [`Texture`]. Se tromper donne une image un peu fausse, difficile à expliquer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum TextureKind {
    /// Des couleurs en sRGB, comme dans un PNG ou un sélecteur de couleurs. Le GPU les convertit en quantités de lumière en les lisant.
    #[default]
    Color,

    /// Des nombres à lire tels quels, comme ceux d'une [normal map](Texture::normal_map).
    Data,
}

impl Texture {
    /// Ce que tout GPU accepte.
    pub const MAX_SIZE: u32 = 4096;

    /// Lit une image PNG ou JPEG. Trop grande, elle est réduite jusqu'à [`MAX_SIZE`](Self::MAX_SIZE), avec un avertissement. `kind` ne se devine pas :
    /// [`TextureKind::Data`] pour une normal map, [`TextureKind::Color`] pour le reste.
    ///
    /// Bloque le thread qui appelle. Pendant le jeu, préférer [`Textures::declare_file`](crate::rendering::asset::Textures::declare_file).
    pub fn load(path: impl AsRef<Path>, kind: TextureKind) -> Result<Self, CoreError> {
        let path = path.as_ref();
        let content = fs::read(path).map_err(|cause| CoreError::TextureFileError { path: path.to_path_buf(), cause })?;
        Self::decode(&content, kind, &path.display().to_string()).map_err(|cause| CoreError::TextureInvalidImage { path: path.to_path_buf(), cause })
    }

    /// `source` dit d'où vient l'image, pour les avertissements.
    pub(crate) fn decode(content: &[u8], kind: TextureKind, source: &str) -> Result<Self, image::ImageError> {
        let image = image::load_from_memory(content)?.into_rgba8();
        let (width, height) = image.dimensions();
        let mut texture = Self { width, height, pixels: image.into_raw().as_chunks::<4>().0.to_vec(), kind };
        while texture.width.max(texture.height) > Self::MAX_SIZE
            && let Some(smaller) = texture.next_mip_level()
        {
            texture = smaller;
        }
        if (texture.width, texture.height) != (width, height) {
            warn!("[Texture] {source} : une image de {width} × {height} pixels est réduite à {} × {}", texture.width, texture.height);
        }
        Ok(texture)
    }

    /// Une texture de couleur, calculée. `color` reçoit la colonne et la ligne de chaque pixel, à partir d'en haut à gauche.
    pub fn from_fn(width: u32, height: u32, color: impl Fn(u32, u32) -> [u8; 4]) -> Self {
        let color = &color;
        Self {
            width,
            height,
            pixels: (0..height).flat_map(|y| (0..width).map(move |x| color(x, y))).collect(),
            kind: TextureKind::Color,
        }
    }

    /// Une normal map, calculée à partir d'un relief. `height` reçoit la colonne et la ligne d'un pixel, et donne sa hauteur, dans la même unité :
    /// 1 pour un creux ou une bosse aussi haut qu'un pixel est large. À mettre dans [`Material::normal_map`](crate::rendering::asset::Material::normal_map).
    ///
    /// Les bords opposés se rejoignent, car une texture se répète.
    ///
    /// ```
    /// use oxydoras_core::rendering::asset::Texture;
    ///
    /// // Une grille de rainures, profondes de 3 pixels.
    /// let grooves = Texture::normal_map(256, 256, |x, y| if x % 32 < 4 || y % 32 < 4 { -3.0 } else { 0.0 });
    /// ```
    pub fn normal_map(width: u32, height: u32, relief: impl Fn(u32, u32) -> f32) -> Self {
        let normals = Self::from_fn(width, height, |x, y| {
            // La pente se mesure entre les deux voisins, de chaque côté.
            let slope_right = (relief((x + 1) % width, y) - relief((x + width - 1) % width, y)) / 2.0;
            let slope_down = (relief(x, (y + 1) % height) - relief(x, (y + height - 1) % height)) / 2.0;
            // La normale s'écarte de la montée. Le vert compte vers le haut de l'image, et les lignes vers le bas.
            let normal = Vec3::new(-slope_right, slope_down, 1.0).normalize();
            // De -1 à 1, rangé de 1 à 255. Zéro tombe juste sur 128.
            let [red, green, blue] = (normal * 127.0 + 128.0).round().to_array().map(|value| value as u8);
            [red, green, blue, 255]
        });
        Self { kind: TextureKind::Data, ..normals }
    }

    /// Refuse une texture que le GPU ne pourrait pas lire. [`Textures::add`](crate::rendering::asset::Textures::add) l'appelle.
    pub fn validate(&self) -> Result<(), CoreError> {
        let Self { width, height, pixels, .. } = self;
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

        let smaller = Self::from_fn(width, height, |x, y| {
            let mut sums = [0.0; 3];
            let mut opacity = 0;
            let mut count = 0;
            for row in covered(y, self.height, height) {
                for column in covered(x, self.width, width) {
                    let [red, green, blue, alpha] = self.pixels[(row * self.width + column) as usize];
                    for (sum, color) in sums.iter_mut().zip([red, green, blue]) {
                        *sum += match self.kind {
                            TextureKind::Color => SRGB.light[color as usize],
                            TextureKind::Data => f32::from(color),
                        };
                    }
                    opacity += u32::from(alpha);
                    count += 1;
                }
            }
            let [red, green, blue] = sums.map(|sum| match self.kind {
                TextureKind::Color => SRGB.color(sum / count as f32),
                TextureKind::Data => (sum / count as f32).round() as u8,
            });
            [red, green, blue, ((opacity + count / 2) / count) as u8]
        });
        Some(Self { kind: self.kind, ..smaller })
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
