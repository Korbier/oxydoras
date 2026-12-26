use crate::common::error::CoreError;
use std::mem::size_of;

pub const KTX_SS_NONE: u32 = 0;
pub const KTX_SS_BASIS_LZ: u32 = 1;
pub const KTX_SS_ZSTD: u32 = 2;
pub const KTX_SS_ZLIB: u32 = 3;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Ktx2Header {
    pub identifier: [u8; 12],
    pub vk_format: u32,
    pub type_size: u32,
    pub pixel_width: u32,
    pub pixel_height: u32,
    pub pixel_depth: u32,
    pub layer_count: u32,
    pub face_count: u32,
    pub level_count: u32,
    pub supercompression_scheme: u32,
    pub dfd_byte_offset: u32,
    pub dfd_byte_length: u32,
    pub kvd_byte_offset: u32,
    pub kvd_byte_length: u32,
    pub sgd_byte_offset: u64,
    pub sgd_byte_length: u64,
}

impl Ktx2Header {

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, CoreError> {

        if bytes.len() < size_of::<Ktx2Header>() {
            return Err(CoreError::AssetServiceError);
        }

        let header = unsafe {
            std::ptr::read_unaligned(
                bytes.as_ptr() as *const Ktx2Header
            )
        };

        Ok(header)

    }


}