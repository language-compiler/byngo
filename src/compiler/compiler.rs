use crate::core::result::CompilerResult;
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

        println!("UTF-8 validation passed.");
        println!("Successfully read {} bytes.", source.len());

        println!("Compilation finished.");

        Ok(())
    }
}
