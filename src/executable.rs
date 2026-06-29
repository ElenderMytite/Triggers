use std::{
    collections::VecDeque,
    io::{Write, stdin, stdout},
};

use crate::builder::{Instruction, InstructionType, Space};

pub struct Executable {
    calls: VecDeque<String>,
    space: Space,
}
impl Executable {
    fn get_type(&self, address: &String) -> Option<ValueType> {
        if let Some(_) = self.space.commands.get(address) {
            Some(ValueType::Com)
        } else if let Some(_) = self.space.cells.numbers.get(address) {
            Some(ValueType::Int)
        } else if let Some(_) = self.space.cells.strings.get(address) {
            Some(ValueType::Str)
        } else if let Some(_) = self.space.cells.pointers.get(address) {
            Some(ValueType::Ptr)
        } else {
            None
        }
    }
    pub fn new(space: Space) -> Self {
        Self {
            calls: VecDeque::new(),
            space,
        }
    }
    fn fetch_instruction(&self, name: &String) -> Option<Instruction> {
        self.space.commands.get(name).cloned()
    }
    pub fn ping(&mut self, name: String) {
        self.calls.push_front(name);
    }
    pub fn execute(&mut self) {
        while let Some(instr_name) = self.calls.pop_front() {
            if let Some(instr) = self.fetch_instruction(&instr_name) {
                self.execute_instruction(instr);
            } else {
            }
        }
    }
    fn execute_instruction(&mut self, instr: Instruction) {
        match instr.t {
            InstructionType::In => {
                let destination = self
                    .space
                    .cells
                    .strings
                    .get_mut(&instr.first.unwrap())
                    .unwrap();
                stdin().read_line(destination).expect("Can't read line!");
            }
            InstructionType::Out => {
                let first = &instr.first.unwrap();
                print!(
                    "{}",
                    self.space
                        .cells
                        .strings
                        .get(first)
                        .expect("Non existing string")
                );
                stdout().flush().unwrap();
            }
            InstructionType::Int | InstructionType::Str => {
                panic!("Variable called as an instruction")
            }
            InstructionType::Move => {
                let first = &instr
                    .first
                    .expect("expected 2 arguments after move instruction, found 0");
                let firstt = self
                    .get_type(first)
                    .expect(format!("{} does not exist", first).as_str());
                let second = &instr
                    .second
                    .expect("expected 2 arguments after move instruction, found 1");
                let secondt = self
                    .get_type(second)
                    .expect(format!("{} does not exist", second).as_str());
                if firstt != secondt {
                    panic!("Mismatched types of values")
                }
            }
            InstructionType::Fork => {
                self.calls.push_back(
                    instr
                        .first
                        .expect("expected 2 arguments after fork instruction, found 0"),
                );
                self.calls.push_back(
                    instr
                        .second
                        .expect("expected 2 arguments after fork instruction, found 1"),
                );
            }
            InstructionType::Both => {
                self.calls.push_front(
                    instr
                        .first
                        .expect("expected 2 arguments after `both` instruction, found 0"),
                );
                self.calls.push_front(
                    instr
                        .second
                        .expect("expected 2 arguments after `both` instruction, found 1"),
                );
            }
            InstructionType::Bork => {
                self.calls.push_front(
                    instr
                        .first
                        .expect("expected 2 arguments after `bork` instruction, found 0"),
                );
                self.calls.push_back(
                    instr
                        .second
                        .expect("expected 2 arguments after `bork` instruction, found 1"),
                );
            }
        }
    }
}
#[derive(Debug, PartialEq, Eq)]
enum ValueType {
    Str,
    Com,
    Int,
    Ptr,
}
