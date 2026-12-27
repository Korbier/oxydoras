//! Le découpage du texte en mots.

use crate::error::{Place, SyntaxError};
use crate::fraction::Fraction;

/// Un mot du langage.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Word {
    /// `note`, `bass`, `$`...
    Name(String),
    Number(Fraction),
    /// `"..."` ou `` `...` `` : de la mini-notation, avec la place de son premier caractère.
    Mini(String, Place),
    /// `'...'` : un simple texte.
    Text(String),
    /// Un seul caractère : `(`, `.`, `:`...
    Symbol(char),
    End,
}

#[derive(Debug, Clone)]
pub(super) struct Token {
    pub word: Word,
    pub place: Place,
    /// Premier de sa ligne ? En JavaScript, une instruction finit souvent sans point-virgule, au bout de la ligne.
    pub starts_line: bool,
}

/// Le dernier est toujours [`Word::End`].
pub(super) fn split(text: &str) -> Result<Vec<Token>, SyntaxError> {
    let mut lexer = Lexer { characters: text.chars().collect(), position: 0, place: Place { line: 1, column: 1 } };
    let mut tokens = Vec::new();
    let mut last_line = 0;
    loop {
        lexer.skip_blank()?;
        let place = lexer.place;
        let word = lexer.word()?;
        let is_end = word == Word::End;
        tokens.push(Token { word, place, starts_line: place.line > last_line });
        // La ligne où le mot finit : un texte entre accents graves peut en occuper plusieurs.
        last_line = lexer.place.line;
        if is_end {
            return Ok(tokens);
        }
    }
}

struct Lexer {
    characters: Vec<char>,
    position: usize,
    place: Place,
}

impl Lexer {
    fn word(&mut self) -> Result<Word, SyntaxError> {
        let begin = self.place;
        let Some(first) = self.peek(0) else { return Ok(Word::End) };

        if first.is_ascii_digit() || (first == '.' && self.peek(1).is_some_and(|next| next.is_ascii_digit())) {
            return self.number(begin);
        }
        if is_name_character(first) {
            return Ok(Word::Name(self.take_while(is_name_character)));
        }

        self.next();
        match first {
            '"' | '`' => {
                let content = self.place;
                Ok(Word::Mini(self.quoted(first, begin)?, content))
            }
            '\'' => Ok(Word::Text(self.quoted(first, begin)?)),
            '(' | ')' | '.' | ',' | ':' | ';' | '=' | '+' | '-' | '*' | '/' => {
                if first == '=' && self.peek(0) == Some('>') {
                    return Err(SyntaxError::new(begin, "les fonctions `x => ...` ne sont pas prises en charge"));
                }
                Ok(Word::Symbol(first))
            }
            _ => Err(SyntaxError::new(begin, format!("`{first}` n'est pas pris en charge ici"))),
        }
    }

    fn number(&mut self, begin: Place) -> Result<Word, SyntaxError> {
        let text = self.take_while(|character| character.is_ascii_alphanumeric() || character == '.');
        let (integer, decimals) = text.split_once('.').unwrap_or((&text, ""));
        let digits = format!("{integer}{decimals}");
        if digits.len() > 15 || !digits.chars().all(|digit| digit.is_ascii_digit()) {
            return Err(SyntaxError::new(begin, format!("`{text}` n'est pas un nombre pris en charge")));
        }
        let numerator = digits.parse().map_err(|_| SyntaxError::new(begin, format!("`{text}` n'est pas un nombre")))?;
        Ok(Word::Number(Fraction::new(numerator, 10i64.pow(decimals.len() as u32))))
    }

    /// La suite d'un texte, jusqu'au guillemet fermant. Seuls les accents graves permettent d'aller à la ligne.
    fn quoted(&mut self, quote: char, begin: Place) -> Result<String, SyntaxError> {
        let text = self.take_while(|character| character != quote && (character != '\n' || quote == '`'));
        match self.next() {
            Some(end) if end == quote => Ok(text),
            _ => Err(SyntaxError::new(begin, format!("ce texte n'est pas fermé, il manque {quote} à la fin"))),
        }
    }

    /// Passe les espaces et les commentaires.
    fn skip_blank(&mut self) -> Result<(), SyntaxError> {
        loop {
            match (self.peek(0), self.peek(1)) {
                (Some(character), _) if character.is_whitespace() => {
                    self.next();
                }
                (Some('/'), Some('/')) => {
                    self.take_while(|character| character != '\n');
                }
                (Some('/'), Some('*')) => {
                    let begin = self.place;
                    self.next();
                    self.next();
                    while (self.peek(0), self.peek(1)) != (Some('*'), Some('/')) {
                        if self.next().is_none() {
                            return Err(SyntaxError::new(begin, "ce commentaire n'est pas fermé, il manque `*/`"));
                        }
                    }
                    self.next();
                    self.next();
                }
                _ => return Ok(()),
            }
        }
    }

    fn take_while(&mut self, accept: impl Fn(char) -> bool) -> String {
        let begin = self.position;
        while self.peek(0).is_some_and(&accept) {
            self.next();
        }
        self.characters[begin..self.position].iter().collect()
    }

    fn peek(&self, distance: usize) -> Option<char> {
        self.characters.get(self.position + distance).copied()
    }

    fn next(&mut self) -> Option<char> {
        let next = self.peek(0)?;
        self.position += 1;
        self.place = if next == '\n' {
            Place { line: self.place.line + 1, column: 1 }
        } else {
            Place { column: self.place.column + 1, ..self.place }
        };
        Some(next)
    }
}

fn is_name_character(character: char) -> bool {
    character.is_alphanumeric() || character == '_' || character == '$'
}
