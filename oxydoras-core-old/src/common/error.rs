use std::fmt::{Display, Formatter};
use gltf::image::Format;
use oxydoras_vulkan::errors::vk_error::VkError;

#[derive(Debug)]
pub enum CoreError {

    GenericError(String),
    GltfError(gltf::Error),
    ImageError(image::ImageError),

    VulkanError(VkError),

    WindowGlfwInit(String),
    WindowGlfwWindow(String),
    WindowGlfwCreateWindowSurface(::std::os::raw::c_int),

    TextureUnknownFormat(Format),

    AssetServiceError,

}

impl Display for CoreError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            CoreError::GenericError(e) => write!(f, "[Generic] {}", e),
            CoreError::GltfError(e) => write!(f, "[Gltf] {}", e),
            CoreError::ImageError(e) => write!(f, "[Image] {}", e),
            CoreError::VulkanError(err) => write!(f, "[Vulkan] {}", err),
            CoreError::WindowGlfwInit(message) => write!(f, "[Window] init error : {:?}", message),
            CoreError::WindowGlfwWindow(message) => write!(f, "[Window] window error : {:?}", message),
            CoreError::WindowGlfwCreateWindowSurface(info) => write!(f, "[Window] create window surface error : {:?}", info),
            CoreError::TextureUnknownFormat(format) => { write!(f, "[Texture] unknown format : {:?}", format) },
            CoreError::AssetServiceError => { write!(f, "[AssetService] err") },
        }
    }
}

impl From<VkError> for CoreError {
    fn from(error: VkError) -> Self {
        CoreError::VulkanError(error)
    }
}
