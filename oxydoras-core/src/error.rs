use std::error::Error;
use std::fmt::{Debug, Display, Formatter};
use std::path::PathBuf;
use oxydoras_ext_strudel::{LoadError, SyntaxError};
use oxydoras_ext_vulkan::errors::vk_error::VkError;
use tracing::error;
use crate::scene::{ModelProblem, SceneProblem};

/// L'erreur du code du jeu : états et rendu. Le jeu a ses propres erreurs, que le moteur ne connaît pas : `?` les accepte toutes.
pub type GameError = Box<dyn Error>;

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

    MeshInvalid {
        reason: String,
    },

    TextureInvalid {
        reason: String,
    },

    TextureFileError {
        path: PathBuf,
        cause: std::io::Error,
    },
    /// Ni un PNG, ni un JPEG, ou une image abîmée.
    TextureInvalidImage {
        path: PathBuf,
        cause: image::ImageError,
    },

    /// Une recette du jeu, ou la lecture d'un fichier, a paniqué dans le thread de chargement.
    AssetPanicked {
        message: String,
    },

    /// Le modèle, ou un fichier qu'il cite.
    ModelFileError {
        path: PathBuf,
        cause: std::io::Error,
    },
    /// Le fichier ne respecte pas le format glTF.
    ModelInvalidGltf {
        path: PathBuf,
        cause: Box<gltf::Error>,
    },
    ModelInvalidContent {
        path: PathBuf,
        cause: ModelProblem,
    },

    /// Une passe refusée par le render graph, ou un graphe qui n'affiche rien.
    RenderGraphInvalid {
        reason: String,
    },

    /// Un fichier de musique ou de bruitage illisible.
    MusicFileError {
        path: PathBuf,
        cause: std::io::Error,
    },
    /// Une faute dans un morceau ou un bruitage. La cause donne la ligne et la colonne.
    MusicInvalid {
        path: PathBuf,
        cause: SyntaxError,
    },

    SceneFileError {
        path: PathBuf,
        cause: std::io::Error,
    },
    SceneInvalidToml {
        path: PathBuf,
        /// Dans une `Box`, car elle est grande : chaque `Result` du moteur réserve la place de la plus grande erreur.
        cause: Box<toml::de::Error>,
    },
    SceneInvalidContent {
        path: PathBuf,
        cause: SceneProblem,
    },
    /// Le jeu demande une entité que le fichier de scène ne décrit pas.
    SceneUnknownEntity {
        name: String,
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
            CoreError::MeshInvalid { reason } => write!(f, "[Mesh] mesh refusé : {reason}"),
            CoreError::TextureInvalid { reason } => write!(f, "[Texture] texture refusée : {reason}"),
            CoreError::TextureFileError { path, .. } => write!(f, "[Texture] lecture impossible : {}", path.display()),
            CoreError::TextureInvalidImage { path, .. } => write!(f, "[Texture] image refusée : {}", path.display()),
            CoreError::AssetPanicked { message } => write!(f, "[Asset] panique pendant un chargement : {message}"),
            CoreError::ModelFileError { path, .. } => write!(f, "[Model] lecture impossible : {}", path.display()),
            CoreError::ModelInvalidGltf { path, .. } | CoreError::ModelInvalidContent { path, .. } => write!(f, "[Model] modèle refusé : {}", path.display()),
            CoreError::RenderGraphInvalid { reason } => write!(f, "[RenderGraph] {reason}"),
            CoreError::MusicFileError { path, .. } => write!(f, "[Audio] lecture impossible : {}", path.display()),
            CoreError::MusicInvalid { path, .. } => write!(f, "[Audio] fichier Strudel invalide : {}", path.display()),
            CoreError::SceneFileError { path, .. } => write!(f, "[Scene] lecture impossible : {}", path.display()),
            CoreError::SceneInvalidToml { path, .. } | CoreError::SceneInvalidContent { path, .. } => write!(f, "[Scene] fichier invalide : {}", path.display()),
            CoreError::SceneUnknownEntity { name } => write!(f, "[Scene] aucune entité ne s'appelle « {name} »"),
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

impl From<LoadError> for CoreError {
    fn from(value: LoadError) -> Self {
        match value {
            LoadError::File { path, cause } => CoreError::MusicFileError { path, cause },
            LoadError::Syntax { path, cause } => CoreError::MusicInvalid { path, cause },
        }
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

impl Error for CoreError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            // Le message est déjà celui de `error` : on passe directement à sa propre cause.
            CoreError::Vulkan(error) => error.source(),
            CoreError::ConfigFileError { cause, .. } => Some(cause),
            CoreError::ConfigInvalidToml { cause, .. } => Some(cause),
            CoreError::ConfigSerializeError { cause } => Some(cause),
            CoreError::TextureFileError { cause, .. } => Some(cause),
            CoreError::TextureInvalidImage { cause, .. } => Some(cause),
            CoreError::ModelFileError { cause, .. } => Some(cause),
            CoreError::ModelInvalidGltf { cause, .. } => Some(cause.as_ref()),
            CoreError::ModelInvalidContent { cause, .. } => Some(cause),
            CoreError::MusicFileError { cause, .. } => Some(cause),
            CoreError::MusicInvalid { cause, .. } => Some(cause),
            CoreError::SceneFileError { cause, .. } => Some(cause),
            CoreError::SceneInvalidToml { cause, .. } => Some(cause.as_ref()),
            CoreError::SceneInvalidContent { cause, .. } => Some(cause),
            CoreError::Game { cause } => Some(cause.as_ref()),
            CoreError::WindowEventLoopError { cause } => Some(cause),
            CoreError::WindowCreationError { cause } => Some(cause),
            CoreError::ConfigInvalidValue { .. }
            | CoreError::MeshInvalid { .. }
            | CoreError::TextureInvalid { .. }
            | CoreError::AssetPanicked { .. }
            | CoreError::RenderGraphInvalid { .. }
            | CoreError::SceneUnknownEntity { .. }
            | CoreError::WindowSystemNotSupported => None,
        }
    }
}

/// Une erreur à montrer à quelqu'un : son message, puis chacune de ses causes.
///
/// Quand `main` renvoie une erreur, Rust affiche sa forme `Debug`, prévue pour le développeur. Celle-ci donne le même texte dans les deux
/// formes :
///
/// ```no_run
/// use oxydoras_core::application::config::EngineConfig;
/// use oxydoras_core::error::ErrorReport;
///
/// fn main() -> Result<(), ErrorReport> {
///     let config = EngineConfig::load("config.toml")?; // `?` convertit l'erreur
///     Ok(())
/// }
/// ```
///
/// ```text
/// Error: [Config] lecture ou écriture impossible : config.toml
///   cause : No such file or directory (os error 2)
/// ```
pub struct ErrorReport(CoreError);

impl<E: Into<CoreError>> From<E> for ErrorReport {
    fn from(error: E) -> Self {
        Self(error.into())
    }
}

impl Display for ErrorReport {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)?;
        let mut cause = self.0.source();
        while let Some(error) = cause {
            write!(f, "\n  cause : {error}")?;
            cause = error.source();
        }
        Ok(())
    }
}

impl Debug for ErrorReport {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(self, f)
    }
}

/// Garde la première erreur, la plus utile : les suivantes en découlent souvent. Une fonction n'en renvoie qu'une, donc la seconde va dans
/// les journaux.
pub(crate) fn keep_first(first: Result<(), CoreError>, second: Result<(), CoreError>) -> Result<(), CoreError> {
    match (first, second) {
        (Err(first), Err(second)) => {
            error!("une autre erreur a suivi : {}", ErrorReport(second));
            Err(first)
        }
        (first, second) => first.and(second),
    }
}
