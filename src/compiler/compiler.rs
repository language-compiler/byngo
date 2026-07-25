use crate::semantic::SemanticAnalyzer;
use crate::core::result::CompilerResult;
use crate::lexer::lexer::Lexer;
use crate::parser::Parser;
use crate::source::SourceReader;

pub struct Compiler;

impl Compiler {
    pub fn new() -> Self {
        Self
    }

    pub fn compile(&self, path: &str) -> CompilerResult<()> {
        println!("==============================");
        println!("Byngo Compiler");
        println!("==============================");

        println!("Reading source...");

        let source = SourceReader::read(path)?;

        println!("Lexing...");

        let mut lexer = Lexer::new(&source);
        let tokens = lexer.tokenize()?;

	println!("Generated {} tokens.", tokens.len());

	println!("==============================");
	println!("Tokens");
	println!("==============================");

	for token in &tokens {
    		println!("{:?} -> '{}'", token.kind, token.lexeme);
	}

        println!("Parsing...");

        let mut parser = Parser::new(tokens);

        let ast = parser.parse()?;
	println!("Running semantic analysis...");

	let mut semantic = SemanticAnalyzer::new();

	semantic.analyze(&ast)?;
        println!("AST:");

        println!("{:#?}", ast);

        println!("Compilation successful.");

        Ok(())
    }
}
