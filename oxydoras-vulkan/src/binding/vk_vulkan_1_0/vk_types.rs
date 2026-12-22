use crate::binding::vk_vulkan_1_0::vk_flags::{VkImageAspectFlags, VkMemoryHeapFlags, VkMemoryPropertyFlags, VkShaderStageFlags};
use std::fmt;
use std::fmt::{Debug, Display, Formatter};
use crate::binding::vk_vulkan_1_0::vk_constants::VkDescriptorType;

pub type VkSampleMask = u32;
pub type VkDeviceSize = u64;
pub type VkFlags = u32;

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct VkExtent3D(u32, u32, u32);
impl VkExtent3D {
    pub fn new(width: u32, height: u32, depth: u32) -> Self {
        VkExtent3D(width, height, depth)
    }
    pub fn width(&self) -> u32 {
        self.0
    }
    pub fn height(&self) -> u32 {
        self.1
    }
    pub fn depth(&self) -> u32 {
        self.2
    }
    pub fn from(extent2d: VkExtent2D) -> Self {
        VkExtent3D(extent2d.width(), extent2d.height(), 1)
    }
}

impl Display for VkExtent3D {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}x{}x{}", self.width(), self.height(), self.depth())
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct VkExtent2D(u32, u32);
impl VkExtent2D {
    pub fn new(width: u32, height: u32) -> Self {
        VkExtent2D(width, height)
    }
    pub fn width(&self) -> u32 {
        self.0
    }
    pub fn height(&self) -> u32 {
        self.1
    }
}

impl Display for VkExtent2D {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}x{}", self.width(), self.height())
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct VkOffset2D(i32, i32);
impl VkOffset2D {
    pub fn new(x: i32, y: i32) -> Self {
        VkOffset2D(x, y)
    }
    pub fn x(&self) -> i32 {
        self.0
    }
    pub fn y(&self) -> i32 {
        self.1
    }
}

impl Display for VkOffset2D {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}x{}", self.x(), self.y())
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct VkOffset3D(i32, i32, i32);
impl VkOffset3D {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        VkOffset3D(x, y, z)
    }
    pub fn x(&self) -> i32 {
        self.0
    }
    pub fn y(&self) -> i32 {
        self.1
    }
    pub fn z(&self) -> i32 {
        self.2
    }
}

impl Display for VkOffset3D {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}x{}x{}", self.x(), self.y(), self.z())
    }
}

#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default)]
pub struct VkBool32(u32);
impl VkBool32 {
    pub const VK_FALSE: VkBool32 = VkBool32(0);
    pub const VK_TRUE: VkBool32 = VkBool32(1);

    pub fn as_bool(&self) -> bool {
        self.0 != 0
    }

    pub fn from_bool(value: bool) -> Self {
        if value { VkBool32::VK_TRUE } else { VkBool32::VK_FALSE }
    }
}

impl Display for VkBool32 {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if self.0 != 0 { write!(f, "VK_TRUE") } else { write!(f, "VK_FALSE") }
    }
}

#[derive(Clone, Copy, PartialEq, PartialOrd, Default, Debug)]
#[repr(C)]
pub struct VkViewport(f32, f32, f32, f32, f32, f32);
impl VkViewport {
    pub fn new(x: f32, y: f32, width: f32, height: f32, min_depth: f32, max_depth: f32) -> Self {
        VkViewport(x, y, width, height, min_depth, max_depth)
    }

    pub fn from(extent2d: &VkExtent2D) -> Self {
        VkViewport(0.0, 0.0, extent2d.width() as _, extent2d.height() as _, 0.0, 1.0)
    }

    pub fn x(&self) -> f32 {
        self.0
    }
    pub fn y(&self) -> f32 {
        self.1
    }
    pub fn width(&self) -> f32 {
        self.2
    }
    pub fn height(&self) -> f32 {
        self.3
    }
    pub fn min_depth(&self) -> f32 {
        self.4
    }
    pub fn max_depth(&self) -> f32 {
        self.5
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct VkRect2D {
    pub offset: VkOffset2D,
    pub extent: VkExtent2D,
}

impl VkRect2D {
    pub fn new(extent: &VkExtent2D) -> Self {
        VkRect2D { offset: Default::default(), extent: extent.clone() }
    }

    pub fn with_offset(offset: VkOffset2D, extent: &VkExtent2D) -> Self {
        VkRect2D { offset, extent: extent.clone() }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct VkPushConstantRange {
    pub stage_flags: VkShaderStageFlags,
    pub offset: u32,
    pub size: u32,
}

/// C FFI union: `color` and `depth_stencil` occupy the **same** 16 bytes.
/// Must be `union` (not `struct`) to match the C ABI.
#[repr(C)]
#[derive(Copy, Clone)]
pub union VkClearValue {
    pub color: VkClearColorValue,
    pub depth_stencil: VkClearDepthStencilValue,
}

impl Default for VkClearValue {
    fn default() -> Self {
        // Neutral grey clear colour used by the built-in examples.
        Self { color: VkClearColorValue { float32: [0.3, 0.3, 0.3, 1.0] } }
    }
}

impl std::fmt::Debug for VkClearValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // SAFETY: interpreting as float32 is always valid for display purposes.
        unsafe { write!(f, "VkClearValue {{ color: {:?} }}", self.color) }
    }
}

/// C FFI union: `float32`, `int32` and `uint32` all start at offset 0.
/// Must be `union` (not `struct`) to match the C ABI.
#[repr(C)]
#[derive(Copy, Clone)]
pub union VkClearColorValue {
    pub float32: [f32; 4],
    pub int32: [i32; 4],
    pub uint32: [u32; 4],
}

impl Default for VkClearColorValue {
    fn default() -> Self {
        Self { float32: [0.0, 0.0, 0.0, 0.0] }
    }
}

impl std::fmt::Debug for VkClearColorValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        unsafe { write!(f, "VkClearColorValue {{ float32: {:?} }}", self.float32) }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct VkClearDepthStencilValue {
    pub depth: f32,
    pub stencil: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct VkMemoryRequirements {
    pub size: VkDeviceSize,
    pub alignment: VkDeviceSize,
    pub memory_type_bits: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct VkMemoryType {
    pub property_flags: VkMemoryPropertyFlags,
    pub heap_index: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct VkMemoryHeap {
    pub size: VkDeviceSize,
    pub flags: VkMemoryHeapFlags,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct VkBufferCopy {
    pub src_offset: VkDeviceSize,
    pub dst_offset: VkDeviceSize,
    pub size: VkDeviceSize,
}

impl VkBufferCopy {
    pub fn full(size: VkDeviceSize) -> VkBufferCopy {
        VkBufferCopy { src_offset: 0, dst_offset: 0, size }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct VkImageSubresourceLayers {
    pub aspect_mask: VkImageAspectFlags,
    pub mip_level: u32,
    pub base_array_layer: u32,
    pub layer_count: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct VkBufferImageCopy {
    pub buffer_offset: VkDeviceSize,
    pub buffer_row_length: u32,
    pub buffer_image_height: u32,
    pub image_subresource: VkImageSubresourceLayers,
    pub image_offset: VkOffset3D,
    pub image_extent: VkExtent3D,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct VkDescriptorPoolSize {
    pub descriptor_type: VkDescriptorType,
    pub descriptor_count: u32,
}

#[derive(Debug, Copy, Clone)]
#[repr(transparent)]
pub struct VkSharingMode(pub i32);

impl VkSharingMode {
    pub const VK_SHARING_MODE_EXCLUSIVE: Self = Self(0);
    pub const VK_SHARING_MODE_CONCURRENT: Self = Self(1);
}
