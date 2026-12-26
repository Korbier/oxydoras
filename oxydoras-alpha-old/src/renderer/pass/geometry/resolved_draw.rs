use oxydoras_vulkan::binding::vk_vulkan_1_0::vk_non_dispatchable_handle::VkNonDispatchableHandle;

pub struct ResolvedDraw {
    pub vertex_buffer: VkNonDispatchableHandle,
    pub index_buffer: VkNonDispatchableHandle,
    pub index_count: u32,
    pub first_index: u32,
    pub vertex_offset: i32,
    pub draw_data_index: u32,
}

pub struct ResolvedDraws {
    pub opaques: Vec<ResolvedDraw>,
    pub transparents: Vec<ResolvedDraw>,
}

impl ResolvedDraws {

    pub fn new() -> Self {
        ResolvedDraws {
            opaques: Vec::new(),
            transparents: Vec::new(),
        }
    }

    pub fn clear(&mut self) {
        self.opaques.clear();
        self.transparents.clear();
    }

    pub fn append_opaques(&mut self, draws: &mut Vec<ResolvedDraw>) {
        self.opaques.append(draws);
    }

    pub fn append_transparents(&mut self, draws: &mut Vec<ResolvedDraw>) {
        self.transparents.append(draws);
    }

}