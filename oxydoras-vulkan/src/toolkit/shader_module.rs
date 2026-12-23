pub struct ShaderModule {
    raw_shader_module: RawShaderModule,    
}

impl ShaderModule {

    pub fn new(device: &Arc<RawDevice>, stage: VkShaderStageFlags, source_path: &'a str) -> Result<Self, VkError> {
        let source = fs::read(source_path).map_err(|err| VkError::ShaderModuleFileError{cause: err})?;
        let raw_shader_module = RawShaderModule::new(device, stage, source)?;
        Ok(Self { raw_shader_module })
    }

    pub fn handle(&self) -> VkNonDispatchableHandle {
        self.raw_shader_module.handle()
    }
    
}