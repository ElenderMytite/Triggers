mod builder;
mod executable;
mod lexer;
use std::env::args;
use std::fs::read_to_string;

use crate::{builder::Builder, executable::Executable, lexer::Lexer};
fn main() -> std::io::Result<()> {
    let args: Vec<String> = args().skip(1).collect();
    for filepath in args {
        let text = read_to_string(filepath)?.chars().collect();
        let mut builder = Builder::new(Lexer::new(text));
        let _ = builder.build().map_err(|e| eprintln!("{e}"));
        let space = builder.finish();
        let mut exe = Executable::new(space);
        exe.ping("start".to_string());
        exe.execute();
    }
    Ok(())
}
