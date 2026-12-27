//! Les valeurs du langage.

use crate::error::{Place, SyntaxError};
use crate::fraction::Fraction;
use crate::mini::Atom;
use crate::note::{Control, Note};
use crate::param::Param;
use crate::pattern::Pattern;

/// Ce que vaut un bout de code.
#[derive(Debug, Clone)]
pub(super) enum Value {
    Number(Fraction),
    /// `'...'`
    Text(String),
    Values(Values),
    Notes(Pattern<Note>),
    /// `slider(...)`, qui devient un paramètre s'il est rangé dans une constante.
    Slider(Param),
}

/// Un motif de nombres ou de mots, qui n'est pas encore des notes.
#[derive(Debug, Clone)]
pub(super) struct Values {
    pub pattern: Pattern<Atom>,
    /// Toutes les valeurs possibles, quand le motif vient tout droit d'un texte. Permet de signaler une faute avant de jouer.
    pub atoms: Vec<Atom>,
}

impl Value {
    /// Un motif calculé : on ne connaît pas d'avance ses valeurs.
    pub fn computed(pattern: Pattern<Atom>) -> Self {
        Self::Values(Values { pattern, atoms: Vec::new() })
    }

    pub fn into_values(self) -> Option<Values> {
        let constant = |atom: Atom| Values { pattern: Pattern::pure(atom.clone()), atoms: vec![atom] };
        Some(match self {
            Self::Number(number) => constant(Atom::Number(number)),
            Self::Text(text) => constant(Atom::Word(text)),
            Self::Values(values) => values,
            Self::Slider(param) => Values { pattern: param.pattern(), atoms: Vec::new() },
            Self::Notes(_) => return None,
        })
    }

    /// Le nom de ce genre de valeur, pour les messages d'erreur.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Number(_) => "un nombre",
            Self::Text(_) => "un texte",
            Self::Values(_) => "un motif",
            Self::Notes(_) => "des notes",
            Self::Slider(_) => "un paramètre",
        }
    }
}

/// Une valeur donnée à une fonction, et sa place dans le fichier.
#[derive(Debug, Clone)]
pub(super) struct Argument {
    pub value: Value,
    pub place: Place,
    /// Son nombre de notes dans un cycle, à peu près.
    pub density: f64,
}

impl Argument {
    /// Les nombres écrits dans le fichier, ou `None` s'ils sont calculés.
    pub fn known_numbers(&self) -> Option<Vec<f64>> {
        match &self.value {
            Value::Number(number) => Some(vec![number.to_f64()]),
            Value::Values(values) if !values.atoms.is_empty() => Some(values.atoms.iter().filter_map(as_number).map(Fraction::to_f64).collect()),
            _ => None,
        }
    }

    pub fn into_values(self) -> Result<Values, SyntaxError> {
        let (place, kind) = (self.place, self.value.kind());
        self.value.into_values().ok_or_else(|| SyntaxError::new(place, format!("il faut un motif ou un nombre, et non {kind}")))
    }

    /// Les valeurs d'un réglage, après avoir vérifié qu'elles ont un sens.
    pub fn into_setting(self, control: Control) -> Result<Pattern<Atom>, SyntaxError> {
        let place = self.place;
        let values = self.into_values()?;
        match values.atoms.iter().find(|atom| control.read(atom).is_none()) {
            Some(atom) if control == Control::Sound => Err(SyntaxError::new(place, format!("`{atom}` n'est pas un son connu"))),
            Some(atom) if control == Control::Note => Err(SyntaxError::new(place, format!("`{atom}` n'est pas une note"))),
            Some(atom) => Err(SyntaxError::new(place, format!("il faut un nombre, et non `{atom}`"))),
            None => Ok(values.pattern),
        }
    }

    pub fn into_numbers(self) -> Result<Pattern<Fraction>, SyntaxError> {
        let place = self.place;
        let values = self.into_values()?;
        match values.atoms.iter().find(|atom| as_number(atom).is_none()) {
            Some(atom) => Err(SyntaxError::new(place, format!("il faut un nombre, et non `{atom}`"))),
            None => Ok(values.pattern.filter_map(|atom| as_number(&atom))),
        }
    }

    /// Un nombre fixe, pour ce qui ne peut pas changer au fil du morceau.
    pub fn into_number(self) -> Result<Fraction, SyntaxError> {
        match self.value {
            Value::Number(number) => Ok(number),
            other => Err(SyntaxError::new(self.place, format!("il faut un nombre écrit sans guillemets, et non {}", other.kind()))),
        }
    }

    /// Un rythme : `x ~ x` ou `1 0 1`. Tout compte comme un coup, sauf 0.
    pub fn into_beats(self) -> Result<Pattern<bool>, SyntaxError> {
        Ok(self.into_values()?.pattern.map(|atom| as_number(&atom) != Some(Fraction::ZERO)))
    }
}

pub(super) fn as_number(atom: &Atom) -> Option<Fraction> {
    match atom {
        Atom::Number(number) => Some(*number),
        Atom::Word(_) | Atom::List(_) => None,
    }
}
