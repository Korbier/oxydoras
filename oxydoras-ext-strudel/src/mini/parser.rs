//! La lecture de la mini-notation, caractère par caractère.
//!
//! Une fonction par construction du langage, qui s'appellent entre elles : c'est un analyseur à descente récursive.

use crate::error::{Place, SyntaxError};
use crate::fraction::Fraction;
use crate::mini::node::{Node, Step};
use crate::mini::Atom;

/// Le plus grand réglage : vitesse, répétitions, parts d'un rythme.
const MAX_SETTING: i64 = 1024;
/// Le plus grand nombre de groupes imbriqués.
const MAX_NESTING: usize = 32;
/// Le plus grand nombre de réglages sur une même note, comme `*2` ou `?`.
const MAX_SUFFIXES: usize = 8;
/// Les plus grandes valeurs de [`Cost`](crate::mini::node::Cost). Loin de tout morceau réel, mais une faute de frappe ne bloque pas le jeu.
const MAX_SIZE: usize = 20_000;
const MAX_DEPTH: usize = 100;
const MAX_DENSITY: f64 = 20_000.0;

pub(super) fn parse(text: &str) -> Result<Node, SyntaxError> {
    let mut parser = Parser { characters: text.chars().collect(), position: 0, nesting: 0 };
    let node = parser.group(None)?;

    let cost = node.cost();
    if cost.depth > MAX_DEPTH {
        return Err(parser.error_at(0, "trop de groupes et de réglages imbriqués"));
    }
    if cost.size > MAX_SIZE || cost.density > MAX_DENSITY {
        return Err(parser.error_at(0, format!("trop de notes dans un seul cycle, le maximum est d'environ {MAX_DENSITY}")));
    }
    Ok(node)
}

struct Parser {
    characters: Vec<char>,
    /// Le prochain caractère à lire.
    position: usize,
    nesting: usize,
}

impl Parser {
    /// L'intérieur d'un groupe, jusqu'à `closing` compris, ou jusqu'à la fin du texte.
    fn group(&mut self, closing: Option<char>) -> Result<Node, SyntaxError> {
        let opening = self.position.saturating_sub(1);
        self.nesting += 1;
        if self.nesting > MAX_NESTING {
            return Err(self.error_at(opening, format!("plus de {MAX_NESTING} groupes imbriqués")));
        }

        let mut separator = None;
        let mut nodes = Vec::new();
        loop {
            let steps = self.steps()?;
            // Dans `<a b, c d>`, chaque voix alterne de son côté.
            nodes.push(if closing == Some('>') { Node::Alternate(steps) } else { Node::Sequence(steps) });

            match self.next() {
                next if next == closing => break,
                Some(next @ (',' | '|')) => {
                    if separator.is_some_and(|separator| separator != next) {
                        return Err(self.error_at(self.position - 1, "`,` et `|` ne se mélangent pas : ajoute des crochets autour d'un des deux"));
                    }
                    separator = Some(next);
                }
                // `closing` existe, sinon le premier cas aurait reconnu la fin du texte.
                None => return Err(self.error_at(opening, format!("ce groupe n'est pas fermé, il manque `{}`", closing.unwrap_or_default()))),
                Some(next) => return Err(self.error_at(self.position - 1, format!("`{next}` ne ferme aucun groupe ouvert"))),
            }
        }

        self.nesting -= 1;
        Ok(match separator {
            Some('|') => Node::Choice(nodes),
            Some(_) => Node::Stack(nodes),
            None => nodes.remove(0),
        })
    }

    /// Ce qui se suit, jusqu'à un caractère qui termine la suite, sans le lire.
    fn steps(&mut self) -> Result<Vec<Step>, SyntaxError> {
        let mut steps: Vec<Step> = Vec::new();
        let mut size = 0;
        loop {
            self.skip_spaces();
            let begin = self.position;
            match self.peek() {
                None | Some(',' | '|' | ')' | ']' | '>' | '}') => return Ok(steps),
                Some('_') if self.is_alone() => {
                    self.next();
                    let Some(last) = steps.last_mut() else {
                        return Err(self.error_at(begin, "`_` prolonge la note d'avant, et il n'y en a pas"));
                    };
                    last.weight = last.weight + Fraction::ONE;
                }
                Some('!') => {
                    self.next();
                    let Some(last) = steps.last() else {
                        return Err(self.error_at(begin, "`!` répète la note d'avant, et il n'y en a pas"));
                    };
                    let step = last.clone();
                    self.add(&mut steps, &mut size, step, 1, begin)?;
                }
                Some(_) => {
                    let (step, count) = self.step()?;
                    self.add(&mut steps, &mut size, step, count, begin)?;
                }
            }
        }
    }

    /// Vérifie la place avant de recopier : `[[a!1024]!1024]!1024` tient en peu de texte, mais pas en mémoire.
    fn add(&self, steps: &mut Vec<Step>, size: &mut usize, step: Step, count: usize, begin: usize) -> Result<(), SyntaxError> {
        *size = size.saturating_add(step.node.cost().size.saturating_mul(count));
        if *size > MAX_SIZE {
            return Err(self.error_at(begin, "trop de notes dans ce groupe"));
        }
        steps.extend(std::iter::repeat_n(step, count));
        Ok(())
    }

    /// Une note ou un groupe avec tous ses réglages, et combien de fois le répéter.
    fn step(&mut self) -> Result<(Step, usize), SyntaxError> {
        let begin = self.position;
        let mut node = self.term()?;
        let mut weight = Fraction::ONE;
        let mut count = 1;
        // Chaque réglage ajoute un niveau : sans limite, un texte absurde ferait déborder la pile.
        for _ in 0..=MAX_SUFFIXES {
            match self.peek() {
                Some('*') => {
                    self.next();
                    node = Node::Fast(Box::new(node), Box::new(self.setting(Setting::Speed)?));
                }
                Some('/') => {
                    self.next();
                    node = Node::Slow(Box::new(node), Box::new(self.setting(Setting::Divisor)?));
                }
                Some('(') => {
                    self.next();
                    node = self.euclid(node)?;
                }
                Some('?') => {
                    self.next();
                    let begin = self.position;
                    let amount = if self.peek().is_some_and(|next| next.is_ascii_digit() || next == '.') {
                        self.number()?.to_f64()
                    } else {
                        0.5
                    };
                    if amount > 1.0 {
                        return Err(self.error_at(begin, "`?` attend un nombre entre 0 et 1"));
                    }
                    node = Node::Degrade(Box::new(node), amount);
                }
                Some('@') => {
                    self.next();
                    let begin = self.position;
                    weight = self.number()?;
                    self.check(Setting::Divisor, weight, begin)?;
                }
                // `a !` répète la note, mais `a! b` aussi : le nombre est facultatif.
                Some('!') => {
                    self.next();
                    let begin = self.position;
                    if self.peek().is_some_and(|next| next.is_ascii_digit()) {
                        let repeat = self.number()?;
                        self.check(Setting::Steps, repeat, begin)?;
                        count = repeat.floor() as usize;
                    } else {
                        count += 1;
                    }
                }
                Some(':') => return Err(self.error_at(self.position, "`:` suit directement un mot ou un nombre, avant tout autre réglage")),
                // Strudel les accepte ensemble, mais donne à la note un poids inattendu. Mieux vaut le dire que jouer autre chose que lui.
                _ if weight != Fraction::ONE && count > 1 => return Err(self.error_at(begin, "`@` et `!` ne se combinent pas : écris la note plusieurs fois")),
                _ => return Ok((Step { node, weight }, count)),
            }
        }
        Err(self.error_at(begin, format!("plus de {MAX_SUFFIXES} réglages sur une seule note")))
    }

    /// Une note, un silence ou un groupe, sans ses réglages.
    fn term(&mut self) -> Result<Node, SyntaxError> {
        let begin = self.position;
        match self.peek() {
            Some('[') => {
                self.next();
                self.group(Some(']'))
            }
            Some('<') => {
                self.next();
                self.group(Some('>'))
            }
            Some('~') => {
                self.next();
                Ok(Node::Rest)
            }
            Some('-') if self.is_alone() => {
                self.next();
                Ok(Node::Rest)
            }
            Some('{') => Err(self.error_at(begin, "`{a b}%4` n'est pas pris en charge : écris `<a b>*4`")),
            _ => {
                let mut atoms = vec![self.atom()?];
                while self.peek() == Some(':') {
                    self.next();
                    atoms.push(self.atom()?);
                }
                Ok(Node::Atom(if atoms.len() == 1 { atoms.remove(0) } else { Atom::List(atoms) }))
            }
        }
    }

    /// Un mot, comme `bd` ou `c#4`, ou un nombre.
    fn atom(&mut self) -> Result<Atom, SyntaxError> {
        let begin = self.position;
        let word = self.word();
        match word.as_str() {
            "" => Err(self.unexpected("une note, un nombre ou un groupe")),
            "." | ".." => Err(self.error_at(begin, format!("`{word}` n'est pas pris en charge"))),
            _ if looks_like_number(&word) => Ok(Atom::Number(self.to_number(&word, begin)?)),
            _ => Ok(Atom::Word(word)),
        }
    }

    fn number(&mut self) -> Result<Fraction, SyntaxError> {
        let begin = self.position;
        let word = self.word();
        if word.is_empty() {
            return Err(self.unexpected("un nombre"));
        }
        if !looks_like_number(&word) {
            return Err(self.error_at(begin, format!("il faut un nombre, et non `{word}`")));
        }
        self.to_number(&word, begin)
    }

    /// Lit un nombre à virgule sans passer par `f64` : `0.1` devient exactement 1/10.
    fn to_number(&self, word: &str, begin: usize) -> Result<Fraction, SyntaxError> {
        let (integer, decimals) = word.split_once('.').unwrap_or((word, ""));
        let digits = format!("{integer}{decimals}");
        if digits.len() > 15 {
            return Err(self.error_at(begin, format!("`{word}` a trop de chiffres")));
        }
        let numerator = digits.parse().map_err(|_| self.error_at(begin, format!("`{word}` n'est pas un nombre")))?;
        Ok(Fraction::new(numerator, 10i64.pow(decimals.len() as u32)))
    }

    /// Les réglages d'un rythme euclidien, après la parenthèse ouvrante.
    fn euclid(&mut self, node: Node) -> Result<Node, SyntaxError> {
        let pulses = self.setting(Setting::Pulses)?;
        self.expect(',')?;
        let steps = self.setting(Setting::Steps)?;
        self.skip_spaces();
        let rotation = if self.peek() == Some(',') {
            self.next();
            self.setting(Setting::Rotation)?
        } else {
            Node::number(0)
        };
        self.expect(')')?;
        Ok(Node::Euclid { node: Box::new(node), pulses: Box::new(pulses), steps: Box::new(steps), rotation: Box::new(rotation) })
    }

    /// Un réglage : un nombre, ou un groupe de nombres pour qu'il change au fil du morceau.
    fn setting(&mut self, setting: Setting) -> Result<Node, SyntaxError> {
        self.skip_spaces();
        let begin = self.position;
        let node = self.term()?;

        let mut result = Ok(());
        node.for_each_atom(&mut |atom| {
            if result.is_ok() {
                result = match atom {
                    Atom::Number(number) => self.check(setting, *number, begin),
                    _ => Err(self.error_at(begin, format!("il faut un nombre, et non `{atom}`"))),
                };
            }
        });
        result.map(|()| node)
    }

    fn check(&self, setting: Setting, number: Fraction, begin: usize) -> Result<(), SyntaxError> {
        let max = Fraction::from(MAX_SETTING);
        let min = Fraction::ONE / max;
        let is_integer = number.denominator() == 1;

        let (is_valid, expected) = match setting {
            Setting::Speed => (number == Fraction::ZERO || (min..=max).contains(&number), format!("0, ou un nombre entre {min} et {max}")),
            Setting::Divisor => ((min..=max).contains(&number), format!("un nombre entre {min} et {max}")),
            Setting::Pulses => (is_integer && (Fraction::ZERO..=max).contains(&number), format!("un nombre entier entre 0 et {max}")),
            Setting::Steps => (is_integer && (Fraction::ONE..=max).contains(&number), format!("un nombre entier entre 1 et {max}")),
            Setting::Rotation => (is_integer && (Fraction::ZERO - max..=max).contains(&number), format!("un nombre entier entre -{max} et {max}")),
        };
        if is_valid {
            Ok(())
        } else {
            Err(self.error_at(begin, format!("il faut {expected}, et non {}", number.to_f64())))
        }
    }

    /// Lit les caractères d'un mot ou d'un nombre. Rend un texte vide s'il n'y en a pas.
    fn word(&mut self) -> String {
        let begin = self.position;
        while self.peek().is_some_and(is_word_character) {
            self.position += 1;
        }
        self.characters[begin..self.position].iter().collect()
    }

    /// `-` et `_` sont aussi des caractères de mot : seuls, ils ont un autre sens.
    fn is_alone(&self) -> bool {
        !self.characters.get(self.position + 1).copied().is_some_and(is_word_character)
    }

    fn peek(&self) -> Option<char> {
        self.characters.get(self.position).copied()
    }

    fn next(&mut self) -> Option<char> {
        let next = self.peek();
        self.position += usize::from(next.is_some());
        next
    }

    fn skip_spaces(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.position += 1;
        }
    }

    fn expect(&mut self, expected: char) -> Result<(), SyntaxError> {
        self.skip_spaces();
        if self.peek() != Some(expected) {
            return Err(self.unexpected(&format!("`{expected}`")));
        }
        self.next();
        Ok(())
    }

    fn unexpected(&self, expected: &str) -> SyntaxError {
        match self.peek() {
            Some(found) if !found.is_whitespace() => self.error_at(self.position, format!("il faut {expected}, et non `{found}`")),
            Some(_) => self.error_at(self.position, format!("il faut {expected}, sans espace avant")),
            None => self.error_at(self.position, format!("il manque {expected} à la fin")),
        }
    }

    fn error_at(&self, position: usize, reason: impl Into<String>) -> SyntaxError {
        let before = &self.characters[..position.min(self.characters.len())];
        let line_begin = before.iter().rposition(|&character| character == '\n').map_or(0, |newline| newline + 1);
        let line = 1 + before.iter().filter(|&&character| character == '\n').count();
        SyntaxError::new(Place { line, column: 1 + before.len() - line_begin }, reason)
    }
}

/// À quoi sert un nombre, donc lesquels ont un sens.
#[derive(Clone, Copy)]
enum Setting {
    /// Après `*`. Zéro coupe le son.
    Speed,
    /// Après `/` et `@`.
    Divisor,
    Pulses,
    /// Les parts d'un rythme, et le nombre après `!`.
    Steps,
    Rotation,
}

fn is_word_character(character: char) -> bool {
    character.is_alphanumeric() || matches!(character, '#' | '.' | '_' | '-' | '\'')
}

/// Des chiffres, avec au plus un point, et un `-` devant au besoin. `808bd` est un mot.
fn looks_like_number(word: &str) -> bool {
    let digits = word.strip_prefix('-').unwrap_or(word);
    digits.chars().all(|character| character.is_ascii_digit() || character == '.') && digits.matches('.').count() <= 1 && digits.contains(|character: char| character.is_ascii_digit())
}
