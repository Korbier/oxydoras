//! Exemple : une seule erreur pour tout le moteur, qui garde la cause d'origine.

use std::error::Error;
use std::fmt::{Display, Formatter};
use std::io;
use std::path::PathBuf;

use oxydoras_core::error::{CoreError, ErrorReport, GameError};
use oxydoras_ext_vulkan::errors::vk_error::VkError;

/// `?` transforme une erreur de Vulkan en erreur du moteur.
fn draw() -> Result<(), CoreError> {
    Err(VkError::DeviceNotFound)?;
    Ok(())
}

#[test]
fn converts_a_vulkan_error() {
    let error = draw().unwrap_err();
    assert!(matches!(error, CoreError::Vulkan(VkError::DeviceNotFound)));
    assert_eq!(error.to_string(), VkError::DeviceNotFound.to_string());
}

#[test]
fn keeps_the_original_cause() {
    let error = CoreError::ConfigFileError { path: PathBuf::from("game.toml"), cause: io::Error::from(io::ErrorKind::PermissionDenied) };
    let cause = error.source().and_then(|cause| cause.downcast_ref::<io::Error>()).expect("l'erreur du système");
    assert_eq!(cause.kind(), io::ErrorKind::PermissionDenied);
}

#[test]
fn does_not_repeat_the_vulkan_message() {
    // Le message de `CoreError::Vulkan` est celui de `VkError` : sa cause est donc directement l'erreur du système.
    let error = CoreError::from(VkError::ShaderModuleFileError { path: PathBuf::from("a.spv"), cause: io::Error::from(io::ErrorKind::NotFound) });
    assert!(error.source().is_some_and(|cause| cause.is::<io::Error>()));
}

/// Une erreur du jeu, qui en cache une autre.
#[derive(Debug)]
struct SaveError {
    cause: io::Error,
}

impl Display for SaveError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "sauvegarde impossible")
    }
}

impl Error for SaveError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.cause)
    }
}

/// Ce que Rust affiche quand `main` renvoie un `ErrorReport`.
#[test]
fn shows_the_message_and_every_cause() {
    fn main() -> Result<(), ErrorReport> {
        Err(GameError::from(SaveError { cause: io::Error::other("disque plein") }))?
    }

    let shown = format!("{:?}", main().unwrap_err());
    println!("{shown}"); // visible avec --nocapture
    assert_eq!(shown, "[Game] le code du jeu a échoué\n  cause : sauvegarde impossible\n  cause : disque plein");
}
