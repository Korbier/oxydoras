use crate::engine::services::config_service::engine_config::EngineConfig;

use std::fs;
use std::path::Path;
use tracing::trace;
use crate::common::error::CoreError;

pub struct ConfigService {
    pub config: EngineConfig,
}

impl ConfigService {

    pub fn load_or_create_default<P: AsRef<Path>>(path: P,) -> Result<Self, CoreError> {

        let path = path.as_ref();

        if !path.exists() {
            trace!("Config file does not exist, creating default config at: {:?}", path);
            let config = EngineConfig::default();
            let content = toml::to_string_pretty(&config).map_err(|err| CoreError::GenericError(err.to_string()))?;
            fs::write(path, content).map_err(|err| CoreError::GenericError(err.to_string()))?;
            return Ok(Self { config });
        }

        Self::load(path)

    }

    pub fn load<P: AsRef<Path>>(path: P,) -> Result<Self, CoreError> {
        trace!("Loading config from file: {:?}", path.as_ref());
        let content = fs::read_to_string(path).map_err(|err| CoreError::GenericError(err.to_string()))?;
        let config: EngineConfig = toml::from_str(&content).map_err(|err| CoreError::GenericError(err.to_string()))?;
        Ok(Self {
            config,
        })
    }

    pub fn config(&self) -> &EngineConfig {
        &self.config
    }

    pub fn config_mut(&mut self) -> &mut EngineConfig {
        &mut self.config
    }

}
impl ConfigService {


}