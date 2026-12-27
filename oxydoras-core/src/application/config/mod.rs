//! Les réglages du moteur, lus dans un fichier TOML.
//!
//! ```toml
//! [window]
//! title = "Mon jeu"
//! width = 1920
//! height = 1080
//!
//! [renderer]
//! frames_in_flight = 2
//! ```
//!
//! Un réglage absent prend sa valeur par défaut : le fichier ne contient que ce qu'on veut changer, et un ancien fichier reste
//! valable quand le moteur gagne un réglage. Un nom inconnu est refusé, car c'est presque toujours une faute de frappe.

mod renderer_config;
mod window_config;

pub use renderer_config::RendererConfig;
pub use window_config::WindowConfig;

use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::Path;
use serde::{Deserialize, Serialize};
use tracing::info;
use crate::error::CoreError;

/// Tous les réglages. Chaque partie du moteur ne reçoit que la sienne.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EngineConfig {
    pub window: WindowConfig,
    pub renderer: RendererConfig,
}

impl EngineConfig {
    /// Lit et vérifie le fichier.
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, CoreError> {
        let path = path.as_ref();
        let content = fs::read_to_string(path).map_err(|cause| CoreError::ConfigFileError { path: path.to_path_buf(), cause })?;
        let config: Self = toml::from_str(&content).map_err(|cause| CoreError::ConfigInvalidToml { path: path.to_path_buf(), cause })?;
        config.validate()?;
        Ok(config)
    }

    /// Comme `load`, mais écrit un fichier avec les valeurs par défaut s'il n'existe pas encore. Son dossier doit exister.
    pub fn load_or_create<P: AsRef<Path>>(path: P) -> Result<Self, CoreError> {
        let path = path.as_ref();
        match Self::load(path) {
            // Seul un fichier absent est créé : un fichier illisible ou invalide n'est jamais remplacé.
            Err(CoreError::ConfigFileError { cause, .. }) if cause.kind() == ErrorKind::NotFound => {
                let config = Self::default();
                config.save(path)?;
                info!("Configuration par défaut écrite dans {}", path.display());
                Ok(config)
            }
            result => result,
        }
    }

    /// Écrit tous les réglages, en remplaçant le fichier. Ses commentaires sont perdus.
    ///
    /// Le nouveau fichier est écrit à côté, avec `.tmp` à la fin, puis prend la place de l'ancien : une coupure ne laisse jamais un fichier à
    /// moitié écrit.
    pub fn save<P: AsRef<Path>>(&self, path: P) -> Result<(), CoreError> {
        let path = path.as_ref();
        self.validate()?;
        let content = toml::to_string_pretty(self).map_err(|cause| CoreError::ConfigSerializeError { cause })?;
        replace_file(path, content.as_bytes()).map_err(|cause| CoreError::ConfigFileError { path: path.to_path_buf(), cause })
    }

    /// Refuse les valeurs que TOML accepte mais dont le moteur ne peut rien faire. `load` et `save` l'appellent : elle sert à une
    /// configuration construite dans le code.
    pub fn validate(&self) -> Result<(), CoreError> {
        self.window.validate()?;
        self.renderer.validate()
    }
}

fn replace_file(path: &Path, content: &[u8]) -> io::Result<()> {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");

    let mut file = File::create(&temporary)?;
    let written = file.write_all(content).and_then(|()| file.sync_all());
    drop(file); // Windows ne renomme pas un fichier ouvert
    let result = written.and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        // Le vrai problème est déjà dans `result`.
        let _ = fs::remove_file(&temporary);
    }
    result
}
