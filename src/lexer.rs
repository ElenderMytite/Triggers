use crate::builder::BuildError::{self, EmptyName};

pub struct Lexer {
    text: Vec<char>,
    index: usize,
}

impl Lexer {
    pub fn new(text: Vec<char>) -> Self {
        Self { text, index: 0 }
    }
    pub fn is_done(&self) -> bool {
        self.index >= self.text.len()
    }
    /// skips all whitespace until next non-blank character and returns false, unless the last character is new line,
    /// then terminates and returns true
    pub fn whitespace_till_eol(&mut self) -> bool {
        while self.text[self.index].is_whitespace() && !self.is_done() {
            if self.text[self.index] == '\n' {
                self.index += 1;
                return true;
            }
            self.index += 1;
        }
        false
    }
    pub fn skip_whitespace(&mut self) {
        while self.text[self.index].is_whitespace() && !self.is_done() {
            self.index += 1;
        }
    }
    pub fn next(&mut self) -> Result<char, BuildError> {
        self.index += 1;
        self.text
            .get(self.index - 1)
            .ok_or(BuildError::UnexpectedEOF)
            .copied()
    }
    pub fn lex_word(&mut self) -> Result<String, BuildError> {
        self.skip_whitespace();
        let mut word = String::new();
        while self.text[self.index].is_alphanumeric() {
            word.push(self.text[self.index]);
            self.index += 1;
        }
        if !word.is_empty() {
            Ok(word)
        } else {
            Err(EmptyName)
        }
    }
    pub fn lex_number(&mut self) -> Result<isize, BuildError> {
        self.skip_whitespace();
        let mut num: isize = 0;
        let negative = self.text[self.index] == '-';
        if negative {
            self.index += 1;
        }
        let mut current = self.text[self.index];
        if !current.is_numeric() {
            return Err(BuildError::EmptyNumber);
        }
        while current.is_numeric() {
            num *= 10;
            num += current as isize;
            self.index += 1;
            current = self.text[self.index];
        }
        Ok(if negative { -num } else { num })
    }
    pub fn lex_literal(&mut self) -> Result<String, BuildError> {
        self.skip_whitespace();
        let mut s = String::new();
        let open = self.next();
        if let Ok('\'' | '\"') = open {
        } else {
            return Err(BuildError::StringParseError);
        }
        let open = open?;
        while let Ok(c) = self.next() {
            if c == open {
                return Ok(s);
            } else if c == '\\' {
                match self.next() {
                    Ok('\\') => s.push('\\'),
                    Ok('\"') => s.push('\"'),
                    Ok('\'') => s.push('\''),
                    Ok('t') => s.push('\t'),
                    Ok('n') => s.push('\n'),
                    _ => return Err(BuildError::BackslashParseError),
                }
            } else {
                s.push(c);
            }
        }
        Err(BuildError::UnclosedQuote)
    }
}
