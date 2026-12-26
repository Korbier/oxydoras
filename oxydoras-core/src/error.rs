use std::fmt::{Display, Formatter};
use std::path::PathBuf;
use oxydoras_vulkan::errors::vk_error::VkError;

/// L'erreur du code du jeu : états et rendu. Le jeu a ses propres erreurs, que le moteur ne connaît pas : `?` les accepte toutes.
pub type GameError = Box<dyn std::error::Error>;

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
    Game {
        cause: GameError,
    },

    WindowEventLoopError {
        cause: winit::error::EventLoopError,
    },
    WindowCreationError {
        cause: winit::error::OsError,
    },
    WindowSystemNotSupported,
}

impl Display for CoreError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            CoreError::Vulkan(error) => write!(f, "{error}"),
            CoreError::ConfigFileError { path, .. } => write!(f, "[Config] lecture ou écriture impossible : {}", path.display()),
            CoreError::ConfigInvalidToml { path, .. } => write!(f, "[Config] fichier invalide : {}", path.display()),
            CoreError::ConfigInvalidValue { field, reason } => write!(f, "[Config] {field} : {reason}"),
            CoreError::ConfigSerializeError { .. } => write!(f, "[Config] conversion en TOML impossible"),
            CoreError::Game { .. } => write!(f, "[Game] le code du jeu a échoué"),
            CoreError::WindowEventLoopError { .. } => write!(f, "[Window] la boucle d'événements a échoué"),
            CoreError::WindowCreationError { .. } => write!(f, "[Window] création de la fenêtre impossible"),
            CoreError::WindowSystemNotSupported => write!(f, "[Window] le moteur ne sait dessiner que dans une fenêtre Windows"),
        }
    }
}

impl From<VkError> for CoreError {
    fn from(value: VkError) -> Self {
        CoreError::Vulkan(value)
    }
}

impl From<GameError> for CoreError {
    /// Le jeu transmet souvent une erreur du moteur ou de Vulkan : elle est rendue telle quelle, sans l'emballer une seconde fois.
    fn from(value: GameError) -> Self {
        let value = match value.downcast::<CoreError>() {
            Ok(error) => return *error,
            Err(other) => other,
        };
        match value.downcast::<VkError>() {
            Ok(error) => CoreError::Vulkan(*error),
            Err(cause) => CoreError::Game { cause },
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
            CoreError::Game { cause } => Some(cause.as_ref()),
            CoreError::WindowEventLoopError { cause } => Some(cause),
            CoreError::WindowCreationError { cause } => Some(cause),
            CoreError::ConfigInvalidValue { .. } | CoreError::WindowSystemNotSupported => None,
        }
    }
}
