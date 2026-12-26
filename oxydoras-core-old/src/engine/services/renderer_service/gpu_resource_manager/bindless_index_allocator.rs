#[derive(Debug)]
pub struct BindlessIndexAllocator {
    pub material_available_index: u32,
    pub texture_available_index: u32,
    free_material_indices: Vec<u32>,
    free_texture_indices: Vec<u32>,
}

impl BindlessIndexAllocator {

    pub fn new() -> Self {
        BindlessIndexAllocator {
            material_available_index: 0,
            texture_available_index: 0,
            free_material_indices: Vec::new(),
            free_texture_indices: Vec::new(),
        }
    }

    pub fn allocate_material_index(&mut self) -> u32 {
        if let Some(index) = self.free_material_indices.pop() {
            return index;
        }
        let index = self.material_available_index;
        self.material_available_index += 1;
        index
    }

    pub fn allocate_texture_index(&mut self) -> u32 {
        if let Some(index) = self.free_texture_indices.pop() {
            return index;
        }
        let index = self.texture_available_index;
        self.texture_available_index += 1;
        index
    }

    /// Rend un index de matériau réutilisable. À appeler uniquement quand plus aucune frame en vol ne le lit.
    pub fn release_material_index(&mut self, index: u32) {
        self.free_material_indices.push(index);
    }

    /// Rend un index de texture réutilisable. À appeler uniquement quand plus aucune frame en vol ne le lit.
    pub fn release_texture_index(&mut self, index: u32) {
        self.free_texture_indices.push(index);
    }

}