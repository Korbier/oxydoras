//! Les fautes d'un morceau, et leur place dans le texte.

use std::error::Error;
use std::fmt::{Display, Formatter};
use std::io;
use std::path::PathBuf;

/// Un endroit du texte, à partir de 1 comme dans un éditeur. La colonne compte des caractères, pas des octets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub line: usize,
    pub column: usize,
}

impl Place {
    /// La place, dans le fichier, de ce qui se trouve à `inner` dans un texte entre guillemets. `self` est la place du premier caractère de ce texte.
    pub(crate) fn offset(self, inner: Self) -> Self {
        // Seule la première ligne commence au milieu d'une ligne du fichier.
        let column = if inner.line == 1 { self.column + inner.column - 1 } else { inner.column };
        Self { line: self.line + inner.line - 1, column }
    }
}

/// Une faute dans un motif ou dans un morceau, et sa place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxError {
    pub reason: String,
    pub place: Place,
}

impl SyntaxError {
    pub(crate) fn new(place: Place, reason: impl Into<String>) -> Self {
        Self { reason: reason.into(), place }
    }
}

impl Display for SyntaxError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "ligne {}, colonne {} : {}", self.place.line, self.place.column, self.reason)
    }
}

impl Error for SyntaxError {}

/// Un fichier qui ne donne pas de morceau.
#[derive(Debug)]
pub enum LoadError {
    File { path: PathBuf, cause: io::Error },
    Syntax { path: PathBuf, cause: SyntaxError },
}

impl Display for LoadError {
    /// Le message ne répète pas la cause : elle est dans `source`, comme pour les erreurs du moteur.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::File { path, .. } => write!(f, "impossible de lire le morceau {}", path.display()),
            Self::Syntax { path, .. } => write!(f, "faute dans le morceau {}", path.display()),
        }
    }
}

impl Error for LoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::File { cause, .. } => Some(cause),
            Self::Syntax { cause, .. } => Some(cause),
        }
    }
}
