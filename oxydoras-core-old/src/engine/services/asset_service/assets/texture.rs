use crate::common::Dimension;

pub enum TextureSource {
    Uncompressed {
        pixels: Vec<Vec<u8>>,
    },
    CompressedKtx2 {
        bytes: Vec<u8>,
    },
}

#[derive(Debug)]
pub enum TextureFormat {
    // format asset
    Rgba8,
    Etc1s,
    Uastc,
}

pub struct Texture {
    pub size: Dimension,
    pub mip_levels: u32,
    pub source: TextureSource,
    pub format: TextureFormat,
    pub filename: Option<String>,
}