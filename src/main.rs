mod cli;
mod compiler;
mod core;
mod source;
mod normalizer;
mod lexer;
mod parser;
mod ast;
mod semantic;
mod sir;
mod diagnostics;
mod utils;

use std::env;

use compiler::Compiler;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: byngo <source-file>");
        std::process::exit(1);
    }

    let path = &args[1];

    let compiler = Compiler::new();

    if let Err(error) = compiler.compile(path) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
