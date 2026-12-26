use std::collections::HashMap;
use std::convert::TryFrom;
use crate::common::color::Color;
use crate::engine::services::asset_service::handles::TextureHandle;

#[derive(Debug)]
pub enum MaterialPropertyType {
    Color(Color),
    Texture(TextureHandle),
    Factor(f32), // Données binaires de la texture
    Boolean(bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[repr(transparent)]
pub struct MaterialProperty(pub i32);
impl MaterialProperty {
    pub const COLOR_BASE: MaterialProperty = MaterialProperty(0);
    pub const FACTOR_METALLIC: MaterialProperty = MaterialProperty(1);
    pub const TEXTURE_ALBEDO: MaterialProperty = MaterialProperty(2);
    pub const TEXTURE_EMISSIVE: MaterialProperty = MaterialProperty(3);
    pub const TEXTURE_NORMAL_MAP: MaterialProperty = MaterialProperty(4);
    pub const FACTOR_ROUGHNESS: MaterialProperty = MaterialProperty(5);
    pub const TEXTURE_METALLIC_ROUGHNESS_AO: MaterialProperty = MaterialProperty(6);
    pub const FACTOR_OCCLUSION_STRENGTH: MaterialProperty = MaterialProperty(8);
    /// Emissive factor [r, g, b, 0.0] — multiplicateur appliqué à la texture émissive.
    pub const COLOR_EMISSIVE_FACTOR: MaterialProperty = MaterialProperty(9);
    /// Alpha cutoff pour le mode MASK (fragments dont alpha < cutoff sont discardés).
    pub const FACTOR_ALPHA_CUTOFF: MaterialProperty = MaterialProperty(10);
    /// Unlit
    pub const BOOLEAN_UNLIT: MaterialProperty = MaterialProperty(11);
    /// Has alpha mask
    pub const BOOLEAN_ALPHA_MASK: MaterialProperty = MaterialProperty(12);
    /// Uses alpha blending
    pub const BOOLEAN_ALPHA_BLEND: MaterialProperty = MaterialProperty(13);
}


#[derive(Default)]
pub struct Material {
    pub index: usize,
    pub name: Option<String>,
    pub properties: HashMap<MaterialProperty, MaterialPropertyType>,
}

impl Material {
    pub fn new(index: usize) -> Self {
        Material {
            index,
            ..Default::default()
        }
    }

    pub fn with_name(index: usize, name: String) -> Self {
        Material {
            index,
            name: Some(name),
            ..Default::default()
        }
    }

    pub fn from_color(index: usize, color: Color) -> Material {
        let mut material_component = Material::new(index);
        material_component.index = index;
        material_component.property(MaterialProperty::COLOR_BASE, MaterialPropertyType::Color(color));
        material_component
    }

    pub fn unlit(mut self) -> Material {
        self.property(MaterialProperty::BOOLEAN_UNLIT, MaterialPropertyType::Boolean(true));
        self
    }

    pub fn property(&mut self, selector: MaterialProperty, property: MaterialPropertyType) {
        self.properties.insert(selector, property);
    }

    pub fn get_property(&self, selector: &MaterialProperty) -> Option<&MaterialPropertyType> {
        self.properties.get(selector)
    }

    pub fn get<T>(&self, selector: &MaterialProperty) -> Option<T>
    where
        T: for<'a> TryFrom<&'a MaterialPropertyType>,
    {
        self.properties.get(selector)?.try_into().ok()
    }

    pub fn get_color_property(&self, selector: &MaterialProperty) -> Option<Color> {
        if let Some(MaterialPropertyType::Color(inner_color)) = self.properties.get(selector) {
            Some(*inner_color)
        } else {
            None
        }
    }

    pub fn get_factor_property(&self, selector: &MaterialProperty) -> Option<f32> {
        if let Some(MaterialPropertyType::Factor(inner_factor)) = self.properties.get(selector) {
            Some(*inner_factor)
        } else {
            None
        }
    }

    pub fn get_texture_property(&self, selector: &MaterialProperty) -> Option<TextureHandle> {
        if let Some(MaterialPropertyType::Texture(texture_handle)) = self.properties.get(selector) {
            Some(*texture_handle)
        } else {
            None
        }
    }

    pub fn get_boolean_property(&self, selector: &MaterialProperty) -> Option<bool> {
        if let Some(MaterialPropertyType::Boolean(inner_boolean)) = self.properties.get(selector) {
            Some(*inner_boolean)
        } else {
            None
        }
    }

}

impl<'a> TryFrom<&'a MaterialPropertyType> for &'a Color {

    type Error = ();

    fn try_from(value: &'a MaterialPropertyType) -> Result<Self, Self::Error> {
        match value {
            MaterialPropertyType::Color(c) => Ok(c),
            _ => Err(()),
        }
    }

}

impl<'a> TryFrom<&'a MaterialPropertyType> for &'a f32 {

    type Error = ();

    fn try_from(value: &'a MaterialPropertyType) -> Result<Self, Self::Error> {
        match value {
            MaterialPropertyType::Factor(v) => Ok(v),
            _ => Err(()),
        }
    }

}

impl<'a> TryFrom<&'a MaterialPropertyType> for &'a bool {

    type Error = ();

    fn try_from(value: &'a MaterialPropertyType) -> Result<Self, Self::Error> {
        match value {
            MaterialPropertyType::Boolean(v) => Ok(v),
            _ => Err(()),
        }
    }

}

impl<'a> TryFrom<&'a MaterialPropertyType> for &'a TextureHandle {

    type Error = ();

    fn try_from(value: &'a MaterialPropertyType) -> Result<Self, Self::Error> {
        match value {
            MaterialPropertyType::Texture(tex) => Ok(tex),
            _ => Err(()),
        }
    }

}