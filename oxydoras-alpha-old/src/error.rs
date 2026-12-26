use std::fmt::{Display, Formatter};
use oxydoras_core::common::error::CoreError;
use crate::gamestate::level::level_validation_error::LevelValidationError;

#[derive(Debug)]
pub enum AlphaError {
    GenericError(String),
    CoreError(CoreError),
    LevelLoadingError(String),
    LevelValidationError(LevelValidationError),
}

impl Display for AlphaError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            AlphaError::GenericError(msg) => write!(f, "[Generic] {}", msg),
            AlphaError::CoreError(err) => write!(f, "[Core] {}", err),
            AlphaError::LevelLoadingError(e) => write!(f, "[Level Loading] {}", e),
            AlphaError::LevelValidationError(e) => write!(f, "[Level Validation] {}", e),
        }
    }
}

impl From<CoreError> for AlphaError {
    fn from(error: CoreError) -> Self {
        AlphaError::CoreError(error)
    }
}
