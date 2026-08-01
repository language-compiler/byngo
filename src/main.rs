mod runtime;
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

use cli::CliDispatcher;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage:");
        eprintln!("    byngo <source-file>");
        std::process::exit(1);
    }

    let dispatcher = CliDispatcher::new();

    if let Err(error) = dispatcher.build(&args[1]) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
