use std::{collections::HashMap, fmt::Display};

use crate::lexer::Lexer;
pub struct Builder {
    lex: Lexer,
    /// for creating contants in-place
    path: Vec<(String, usize)>,
    space: Space,
}
impl Builder {
    pub fn new(lex: Lexer) -> Self {
        Self {
            path: vec![],
            lex,
            space: Space::new(),
        }
    }
    fn build_line(&mut self) -> Result<(), BuildError> {
        let label = self.lex.lex_word()?;
        self.path.push((label.clone(), 0));
        self.lex.whitespace_till_eol();
        let eq_sign = self.lex.next()?;
        if eq_sign != '=' {}
        let instr_name = self.lex.lex_word()?;
        let istr_type = InstructionType::try_from(instr_name)?;
        match istr_type {
            InstructionType::Int => {
                let n = self.lex.lex_number()?;
                self.space.cells.numbers.insert(label, n);
                return Ok(());
            }
            InstructionType::Str => {
                let s = self.lex.lex_literal()?;
                self.space.cells.strings.insert(label, s);
                return Ok(());
            }
            _ => (),
        }
        let first = if !self.lex.whitespace_till_eol() {
            Some(self.lex.lex_word()?)
        } else {
            None
        };
        let second = if !self.lex.whitespace_till_eol() {
            Some(self.lex.lex_word()?)
        } else {
            None
        };
        let istr: Instruction = Instruction {
            t: istr_type,
            first,
            second,
        };
        self.path.pop();
        self.space.commands.insert(label, istr);
        Ok(())
    }
    pub fn build(&mut self) -> Result<(), BuildError> {
        while !self.lex.is_done() {
            self.build_line()?;
        }
        Ok(())
    }
    pub fn finish(self) -> Space {
        self.space
    }
}
pub struct Space {
    pub commands: HashMap<String, Instruction>,
    pub cells: Cells,
}
impl Space {
    pub fn new() -> Self {
        Self {
            commands: HashMap::new(),
            cells: Cells::new(),
        }
    }
}
pub struct Cells {
    pub strings: HashMap<String, String>,
    pub numbers: HashMap<String, isize>,
    pub pointers: HashMap<String, String>,
}
impl Cells {
    pub fn new() -> Self {
        Self {
            strings: HashMap::new(),
            numbers: HashMap::new(),
            pointers: HashMap::new(),
        }
    }
}
#[derive(Debug, Clone)]
pub struct Instruction {
    pub t: InstructionType,
    pub first: Option<String>,
    pub second: Option<String>,
}
#[derive(Debug, Clone, Copy)]
pub enum InstructionType {
    /// read from stdin to specified cell
    In,
    /// write specified cell to stdout
    Out,
    /// Copy value of the second cell to the first
    Move,
    /// push 2 new instructions to the instruction dequeue to the back
    Fork,
    /// push 2 new instructions to the instruction dequeue to the front
    Both,
    /// push first instruction to the front, and second to the back
    Bork,
    /// mark this name as a variable of string type with default value
    Str,
    /// mark this name as a variable of integer type with default value
    Int,
}
#[derive(Debug, Clone)]
pub enum BuildError {
    UnknownInstruction(String),
    EmptyName,
    EmptyNumber,
    StringParseError,
    BackslashParseError,
    UnclosedQuote,
    UnexpectedEOF,
}
impl Display for BuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                BuildError::UnknownInstruction(i) => {
                    format!("unknown instruction: {}", i)
                }
                BuildError::EmptyName => format!("empty name"),
                BuildError::EmptyNumber => format!("empty number"),
                BuildError::StringParseError => format!("expected \" or \""),
                BuildError::BackslashParseError => format!("unsupported escape character"),
                BuildError::UnclosedQuote => format!("string started but never ended"),
                BuildError::UnexpectedEOF => format!("unexpected end of file"),
            }
        )
    }
}
impl TryFrom<String> for InstructionType {
    type Error = BuildError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "in" | "read" => Ok(InstructionType::In),
            "out" | "write" => Ok(InstructionType::Out),
            "move" | "copy" => Ok(InstructionType::Move),
            "bork" => Ok(InstructionType::Bork),
            "both" => Ok(InstructionType::Both),
            "fork" => Ok(InstructionType::Fork),
            "str" | "string" => Ok(InstructionType::Str),
            "int" | "integer" => Ok(InstructionType::Int),
            s => Err(BuildError::UnknownInstruction(s.to_string())),
        }
    }
}
