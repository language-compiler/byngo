use std::collections::HashMap;

use crate::sir::{Module, Function, Block, Instruction, Value};

pub struct Interpreter {
    variables: HashMap<String, Value>,
    temporaries: HashMap<String, Value>,
}

impl Interpreter {

    pub fn new() -> Self {

        Self {
            variables: HashMap::new(),
            temporaries: HashMap::new(),
        }
    }

    pub fn run_module(
        &mut self,
        module: &Module,
    ) {

        let main = module
            .functions
            .iter()
            .find(|f| f.name == "main")
            .expect("main function not found");

        self.run_function(main);
    }

    fn run_function(
        &mut self,
        function: &Function,
    ) {

        let entry = function
            .blocks
            .iter()
            .find(|b| b.name == "entry")
            .expect("entry block not found");

        self.run_block(entry);
    }

    fn run_block(
        &mut self,
        block: &Block,
    ) {

        for instruction in &block.instructions {

            match instruction {

                Instruction::LoadConst {
                    destination,
                    value,
                } => {

                    self.temporaries.insert(
                        destination.clone(),
                        value.clone(),
                    );
                }

                Instruction::StoreVariable {
                    name,
                    source,
                } => {

                    let value = self.temporaries
                        .get(source)
                        .expect("temporary not found")
                        .clone();

                    self.variables.insert(
                        name.clone(),
                        value,
                    );
                }

                _ => {
                    println!("Skipping instruction: {:?}", instruction);
                }
            }
        }
    }
}
