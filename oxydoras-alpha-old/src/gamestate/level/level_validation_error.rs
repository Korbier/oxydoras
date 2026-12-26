use std::fmt::{Display, Formatter};
use crate::error::AlphaError;

#[derive(Debug)]
pub enum LevelValidationError {
    MapError(String),
}


impl Display for LevelValidationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            LevelValidationError::MapError(msg) => write!(f, "[MAP] {}", msg),
        }
    }
}

impl From<LevelValidationError> for AlphaError {
    fn from(error: LevelValidationError) -> Self {
        AlphaError::LevelValidationError(error)
    }
}
