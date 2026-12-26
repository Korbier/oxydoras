use std::fmt::{Display, Formatter};
use std::path::PathBuf;
use oxydoras_vulkan::errors::vk_error::VkError;
use crate::game_state::GameStateError;

/// Ce qui peut mal tourner dans le moteur. Une variante par problème, avec de quoi le comprendre : pas de variante fourre-tout qui
/// ne garderait qu'un texte.
///
/// Le message ne répète pas la cause d'origine (fichier introuvable, ligne du TOML...) : elle est dans `source`.
#[derive(Debug)]
pub enum CoreError {
    Vulkan(VkError),

    ConfigFileError {
        path: PathBuf,
        cause: std::io::Error,
    },
    ConfigInvalidToml {
        path: PathBuf,
        cause: toml::de::Error,
    },
    ConfigInvalidValue {
        field: &'static str,
        reason: String,
    },
    ConfigSerializeError {
        cause: toml::ser::Error,
    },

    /// L'erreur vient du jeu. `source` la donne telle quelle.
    GameState {
        cause: GameStateError,
    },
}

impl Display for CoreError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            CoreError::Vulkan(error) => write!(f, "{error}"),
            CoreError::ConfigFileError { path, .. } => write!(f, "[Config] lecture ou écriture impossible : {}", path.display()),
            CoreError::ConfigInvalidToml { path, .. } => write!(f, "[Config] fichier invalide : {}", path.display()),
            CoreError::ConfigInvalidValue { field, reason } => write!(f, "[Config] {field} : {reason}"),
            CoreError::ConfigSerializeError { .. } => write!(f, "[Config] conversion en TOML impossible"),
            CoreError::GameState { .. } => write!(f, "[GameState] un état du jeu a échoué"),
        }
    }
}

impl From<VkError> for CoreError {
    fn from(value: VkError) -> Self {
        CoreError::Vulkan(value)
    }
}

impl From<GameStateError> for CoreError {
    /// Un état transmet souvent une erreur du moteur : elle est rendue telle quelle, sans l'emballer une seconde fois.
    fn from(value: GameStateError) -> Self {
        match value.downcast::<CoreError>() {
            Ok(error) => *error,
            Err(cause) => CoreError::GameState { cause },
        }
    }
}

impl std::error::Error for CoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            // Le message est déjà celui de `error` : on passe directement à sa propre cause.
            CoreError::Vulkan(error) => error.source(),
            CoreError::ConfigFileError { cause, .. } => Some(cause),
            CoreError::ConfigInvalidToml { cause, .. } => Some(cause),
            CoreError::ConfigSerializeError { cause } => Some(cause),
            CoreError::GameState { cause } => Some(cause.as_ref()),
            CoreError::ConfigInvalidValue { .. } => None,
        }
    }
}
