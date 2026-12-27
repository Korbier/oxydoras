//! L'exécution d'un morceau, instruction par instruction.
//!
//! Pas d'arbre entre les mots et le résultat : le langage n'a ni boucle ni fonction à écrire, donc chaque mot n'est lu qu'une fois.

use std::collections::HashMap;
use crate::error::{Place, SyntaxError};
use crate::fraction::Fraction;
use crate::language::functions;
use crate::language::lexer::{Token, Word, split};
use crate::language::value::{Argument, Value, Values};
use crate::mini;
use crate::song::{Song, Track};

/// Le plus grand nombre d'appels imbriqués ou enchaînés dans une seule valeur, constantes comprises. Demander ses notes à un motif descend
/// d'autant d'appels de fonction : au-delà, la pile pourrait déborder.
const MAX_DEPTH: usize = 100;

pub(crate) fn run(text: &str) -> Result<Song, SyntaxError> {
    let mut interpreter = Interpreter {
        tokens: split(text)?,
        position: 0,
        nesting: 0,
        constants: HashMap::new(),
        song: Song::new(Vec::new()),
        has_unnamed_pattern: false,
    };
    while interpreter.peek().word != Word::End {
        interpreter.statement()?;
    }
    Ok(interpreter.song)
}

/// Le plus grand nombre de notes d'une piste dans un cycle, à peu près. La mini-notation a la même limite, mais les `fast` se multiplient.
const MAX_DENSITY: f64 = 20_000.0;

/// Une valeur, et ce qu'elle coûte.
#[derive(Clone)]
struct Built {
    value: Value,
    /// Le nombre d'appels, les uns sur les autres, qui l'ont construite.
    depth: usize,
    /// Le nombre de notes d'un cycle, à peu près et jamais sous-estimé.
    density: f64,
}

impl Built {
    /// Le résultat d'un appel, refusé s'il coûte trop.
    fn checked(value: Value, depth: usize, density: f64, place: Place) -> Result<Self, SyntaxError> {
        if depth >= MAX_DEPTH {
            return Err(SyntaxError::new(place, format!("plus de {MAX_DEPTH} fonctions les unes sur les autres")));
        }
        if density > MAX_DENSITY {
            return Err(SyntaxError::new(place, format!("beaucoup trop de notes dans un seul cycle, le maximum est d'environ {MAX_DENSITY}")));
        }
        Ok(Self { value, depth: depth + 1, density })
    }
}

struct Interpreter {
    tokens: Vec<Token>,
    position: usize,
    nesting: usize,
    constants: HashMap<String, Built>,
    song: Song,
    has_unnamed_pattern: bool,
}

impl Interpreter {
    fn statement(&mut self) -> Result<(), SyntaxError> {
        if self.take_symbol(';') {
            return Ok(());
        }
        let begin = self.peek().clone();
        let name = if let Word::Name(name) = &begin.word { name.as_str() } else { "" };

        if matches!(name, "const" | "let" | "var") {
            self.next();
            self.constant()?;
        } else if matches!(name, "setcpm" | "setcps") && self.word_at(1) == &Word::Symbol('(') {
            self.next();
            self.tempo(name, begin.place)?;
        } else if !name.is_empty() && self.word_at(1) == &Word::Symbol(':') {
            self.next();
            self.next();
            let place = self.peek().place;
            let value = self.expression()?.value;
            self.add_track(name, value, place)?;
        } else {
            let value = self.expression()?.value;
            // Un motif seul se joue aussi. Avec plusieurs, Strudel n'en garde qu'un : mieux vaut le dire.
            if self.has_unnamed_pattern || !self.song.tracks.is_empty() {
                return Err(SyntaxError::new(begin.place, "avec plusieurs pistes, chacune a besoin d'un nom : `bass: ...`, ou `$: ...`"));
            }
            self.has_unnamed_pattern = true;
            self.add_track("$", value, begin.place)?;
        }

        let next = self.peek();
        if next.starts_line || matches!(next.word, Word::Symbol(';') | Word::End) {
            Ok(())
        } else {
            Err(self.unexpected("la fin de l'instruction"))
        }
    }

    /// `tension = slider(0.2, 0, 1)`
    fn constant(&mut self) -> Result<(), SyntaxError> {
        let Token { word: Word::Name(name), place, .. } = self.next() else {
            self.position -= 1;
            return Err(self.unexpected("un nom"));
        };
        if self.constants.contains_key(&name) {
            return Err(SyntaxError::new(place, format!("`{name}` existe déjà")));
        }
        self.expect('=')?;

        let mut built = self.expression()?;
        // C'est ici que le curseur prend le nom que le jeu utilisera.
        if let Value::Slider(param) = built.value {
            let param = param.renamed(&name);
            self.song.params.push(param.clone());
            built.value = Value::Slider(param);
        }
        self.constants.insert(name, built);
        Ok(())
    }

    /// `setcpm` compte en cycles par minute, et `setcps` par seconde.
    fn tempo(&mut self, name: &str, place: Place) -> Result<(), SyntaxError> {
        let (arguments, _) = self.arguments()?;
        let [argument] = <[Argument; 1]>::try_from(arguments).map_err(|_| SyntaxError::new(place, format!("`{name}` attend un seul nombre")))?;
        let speed = argument.into_number()? / if name == "setcpm" { 60 } else { 1 }.into();
        if !(Fraction::new(1, 1000)..=Fraction::from(20)).contains(&speed) {
            return Err(SyntaxError::new(place, "ce tempo est hors limites : il faut entre 0.001 et 20 cycles par seconde"));
        }
        self.song.cycles_per_second = speed;
        Ok(())
    }

    fn add_track(&mut self, label: &str, value: Value, place: Place) -> Result<(), SyntaxError> {
        let Value::Notes(notes) = value else {
            return Err(SyntaxError::new(place, format!("une piste a besoin de notes, et non {} : utilise `note(...)` ou `s(...)`", value.kind())));
        };
        let muted = label.starts_with('_');
        let name = label.trim_start_matches('_');
        if name == "$" {
            // Un nom qui ne peut pas être écrit dans le fichier, donc qui ne cache aucune autre piste.
            let name = format!("$:{}", self.song.tracks.len() + 1);
            self.song.tracks.push(Track { muted, ..Track::new(name, notes) });
        } else {
            // Comme dans Strudel, la dernière piste d'un même nom remplace les autres.
            self.song.tracks.retain(|track| track.name != name);
            self.song.tracks.push(Track { muted, ..Track::new(name, notes) });
        }
        Ok(())
    }

    /// Une somme ou une différence.
    fn expression(&mut self) -> Result<Built, SyntaxError> {
        let mut left = self.product()?;
        while let Some((symbol, place)) = self.take_operator(['+', '-']) {
            let right = self.product()?;
            left = calculate(left, symbol, right, place)?;
        }
        Ok(left)
    }

    /// Les multiplications et les divisions passent avant.
    fn product(&mut self) -> Result<Built, SyntaxError> {
        let mut left = self.chain()?;
        while let Some((symbol, place)) = self.take_operator(['*', '/']) {
            let right = self.chain()?;
            left = calculate(left, symbol, right, place)?;
        }
        Ok(left)
    }

    /// Une valeur, puis les `.fonction(...)` qui la transforment, même sur les lignes suivantes.
    fn chain(&mut self) -> Result<Built, SyntaxError> {
        let mut built = self.primary()?;
        while self.take_symbol('.') {
            let Token { word: Word::Name(name), place, .. } = self.next() else {
                self.position -= 1;
                return Err(self.unexpected("le nom d'une fonction"));
            };
            let (arguments, depth) = self.arguments()?;
            let density = functions::density(&name, built.density, &arguments);
            let value = functions::call_method(built.value, &name, place, arguments).ok_or_else(|| unknown(&name, place))??;
            built = Built::checked(value, built.depth.max(depth), density, place)?;
        }
        Ok(built)
    }

    fn primary(&mut self) -> Result<Built, SyntaxError> {
        // Tout ce qui s'imbrique repasse par ici : parenthèses, arguments et `-`. Une erreur arrête la lecture, donc le compte n'a pas à être rendu.
        self.nesting += 1;
        if self.nesting > MAX_DEPTH {
            return Err(SyntaxError::new(self.peek().place, format!("plus de {MAX_DEPTH} valeurs imbriquées")));
        }
        let built = self.unchecked_primary()?;
        self.nesting -= 1;
        Ok(built)
    }

    fn unchecked_primary(&mut self) -> Result<Built, SyntaxError> {
        let token = self.next();
        let value = match token.word {
            Word::Number(number) => Value::Number(number),
            Word::Text(text) => Value::Text(text),
            Word::Mini(text, begin) => {
                let parsed = mini::parse_with_details(&text).map_err(|error| SyntaxError { place: begin.offset(error.place), ..error })?;
                return Ok(Built {
                    value: Value::Values(Values { pattern: parsed.pattern, atoms: parsed.atoms }),
                    depth: 0,
                    density: parsed.density,
                });
            }
            Word::Symbol('-') => {
                let Built { value: Value::Number(number), .. } = self.primary()? else {
                    return Err(SyntaxError::new(token.place, "`-` attend un nombre"));
                };
                Value::Number(Fraction::ZERO - number)
            }
            Word::Symbol('(') => {
                let built = self.expression()?;
                self.expect(')')?;
                return Ok(built);
            }
            Word::Name(name) => {
                if self.peek().word == Word::Symbol('(') && !self.constants.contains_key(&name) {
                    let (arguments, depth) = self.arguments()?;
                    let density = functions::density(&name, 0.0, &arguments);
                    let value = functions::call(&name, token.place, arguments).ok_or_else(|| unknown(&name, token.place))??;
                    return Built::checked(value, depth, density, token.place);
                }
                if let Some(built) = self.constants.get(&name) {
                    return Ok(built.clone());
                }
                functions::constant(&name).ok_or_else(|| unknown(&name, token.place))?
            }
            Word::Symbol(_) | Word::End => {
                self.position -= 1;
                return Err(self.unexpected("un motif, un nombre ou une fonction"));
            }
        };
        Ok(Built { value, depth: 0, density: 1.0 })
    }

    /// Ce qui est entre parenthèses, et la plus grande profondeur de ces valeurs.
    fn arguments(&mut self) -> Result<(Vec<Argument>, usize), SyntaxError> {
        self.expect('(')?;
        let mut arguments = Vec::new();
        let mut depth = 0;
        while !self.take_symbol(')') {
            let place = self.peek().place;
            let built = self.expression()?;
            depth = depth.max(built.depth);
            arguments.push(Argument { value: built.value, place, density: built.density });
            // La virgule est permise après la dernière valeur, comme en Rust.
            if !self.take_symbol(',') && self.peek().word != Word::Symbol(')') {
                return Err(self.unexpected("`,` ou `)`"));
            }
        }
        Ok((arguments, depth))
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.position]
    }

    /// Le mot qui est `distance` mots plus loin.
    fn word_at(&self, distance: usize) -> &Word {
        self.tokens.get(self.position + distance).map_or(&Word::End, |token| &token.word)
    }

    /// Avance d'un mot. Tout le monde s'arrête à `End`, ou recule d'un mot pour s'en plaindre.
    fn next(&mut self) -> Token {
        let token = self.peek().clone();
        self.position += 1;
        token
    }

    fn take_symbol(&mut self, symbol: char) -> bool {
        let found = self.peek().word == Word::Symbol(symbol);
        self.position += usize::from(found);
        found
    }

    fn take_operator(&mut self, symbols: [char; 2]) -> Option<(char, Place)> {
        let place = self.peek().place;
        symbols.into_iter().find(|symbol| self.take_symbol(*symbol)).map(|symbol| (symbol, place))
    }

    fn expect(&mut self, symbol: char) -> Result<(), SyntaxError> {
        if self.take_symbol(symbol) { Ok(()) } else { Err(self.unexpected(&format!("`{symbol}`"))) }
    }

    fn unexpected(&self, expected: &str) -> SyntaxError {
        let token = self.peek();
        let found = match &token.word {
            Word::Name(name) => format!("`{name}`"),
            Word::Number(number) => format!("`{}`", number.to_f64()),
            Word::Mini(..) | Word::Text(_) => "un texte".into(),
            Word::Symbol(symbol) => format!("`{symbol}`"),
            Word::End => "la fin du fichier".into(),
        };
        SyntaxError::new(token.place, format!("il faut {expected}, et non {found}"))
    }
}

fn calculate(left: Built, symbol: char, right: Built, place: Place) -> Result<Built, SyntaxError> {
    let (Value::Number(a), Value::Number(b)) = (&left.value, &right.value) else {
        return Err(SyntaxError::new(place, format!("`{symbol}` ne calcule qu'avec des nombres. Pour un motif, utilise `.add(...)`, `.sub(...)`, `.mul(...)` ou `.div(...)`")));
    };
    let result = match symbol {
        '+' => *a + *b,
        '-' => *a - *b,
        '*' => *a * *b,
        _ if *b == Fraction::ZERO => return Err(SyntaxError::new(place, "division par zéro")),
        _ => *a / *b,
    };
    Ok(Built { value: Value::Number(result), depth: 0, density: 1.0 })
}

fn unknown(name: &str, place: Place) -> SyntaxError {
    SyntaxError::new(place, format!("`{name}` n'existe pas, ou n'est pas encore pris en charge"))
}
