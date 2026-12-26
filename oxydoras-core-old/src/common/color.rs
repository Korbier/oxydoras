use glam::Vec4;

#[derive(Debug, Copy, Clone)]
#[repr(C)]
pub struct Color {
    components: [f32; 3],
    alpha: f32,
}

impl Color {
    pub const TRANSPARENT: Color = Color { components: [0.0, 0.0, 0.0], alpha: 0.0 };
    pub const WHITE: Color = Color { components: [1.0, 1.0, 1.0], alpha: 1.0 };
    pub const BLACK: Color = Color { components: [0.0, 0.0, 0.0], alpha: 1.0 };
    pub const RED: Color = Color { components: [1.0, 0.0, 0.0], alpha: 1.0 };
    pub const GREEN: Color = Color { components: [0.0, 1.0, 0.0], alpha: 1.0 };
    pub const BLUE: Color = Color { components: [0.0, 0.0, 1.0], alpha: 1.0 };
    pub const YELLOW: Color = Color { components: [1.0, 1.0, 0.0], alpha: 1.0 };
    pub const CYAN: Color = Color { components: [0.0, 1.0, 1.0], alpha: 1.0 };
    pub const MAGENTA: Color = Color { components: [1.0, 0.0, 1.0], alpha: 1.0 };
}

impl Default for Color {
    fn default() -> Self {
        Color {
            components: [0.0, 0.0, 0.0],
            alpha: 1.0,
        }
    }
}

impl Color {

    pub fn new(red: f32, green: f32, blue: f32) -> Color {
        Color {
            components: [red, green, blue],
            ..Default::default()
        }
    }

    pub fn with_alpha(mut self, alpha: f32) -> Self {
        self.alpha = alpha;
        self
    }

    pub fn scaled(&self, scale: f32) -> Color {
        Color::new(self.components[0] * scale, self.components[1] * scale, self.components[2] * scale).with_alpha(self.alpha)
    }

    pub fn from_hexadecimal(hex: &str) -> Option<Color> {

        if hex.len() != 7 || !hex.starts_with('#') {
            return None;
        }

        let r = u8::from_str_radix(&hex[1..3], 16).ok()?;
        let g = u8::from_str_radix(&hex[3..5], 16).ok()?;
        let b = u8::from_str_radix(&hex[5..7], 16).ok()?;

        Some(Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0))

    }

    pub fn from_array(data: [f32; 4]) -> Color {
        Color::new(data[0], data[1], data[2]).with_alpha(data[3])
    }

    pub fn from_array_3(data: [f32; 3]) -> Color {
        Color::new(data[0], data[1], data[2])
    }

}

impl Color {

    pub fn components(&self) -> &[f32; 3] {
        &self.components
    }

    pub fn alpha(&self) -> f32 {
        self.alpha
    }

    pub fn to_vec4(&self) -> Vec4 {
        Vec4::new(self.components[0], self.components[1], self.components[2], self.alpha)
    }

    pub fn to_array(&self) -> [f32; 4] {
        [self.components[0], self.components[1], self.components[2], self.alpha]
    }

    pub fn to_array_3(&self) -> [f32; 3] {
        [self.components[0], self.components[1], self.components[2]]
    }

    pub fn to_hexadecimal(&self) -> String {
        let r = (self.components[0] * 255.0) as u8;
        let g = (self.components[1] * 255.0) as u8;
        let b = (self.components[2] * 255.0) as u8;
        format!("#{:02X}{:02X}{:02X}", r, g, b)
    }

}
