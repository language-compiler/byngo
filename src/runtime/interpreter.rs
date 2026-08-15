use std::collections::HashMap;

use crate::sir::{Block, Function, Instruction, Module, Value};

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

    pub fn run_module(&mut self, module: &Module) {
        let main = module
            .functions
            .iter()
            .find(|f| f.name == "main")
            .expect("main function not found");

        self.run_function(main);
    }

    fn run_function(&mut self, function: &Function) {

      let mut current = String::from("entry");

      loop {

        let block = function
            .blocks
            .iter()
            .find(|b| b.name == current)
           // .expect("block not found");
	    
	    .unwrap_or_else(|| {
    	        panic!(
        	  "block not found: current='{}', available={:?}",
        	  current,
        	  function.blocks.iter().map(|b| &b.name).collect::<Vec<_>>()
    	        )
	    });

        let next = self.run_block(block);

        match next {

            Some(target) => {
                current = target;
            }

            None => {
                break;
            }
        }
      }
    }

    fn run_block(&mut self, block: &Block) -> Option<String> {
        for instruction in &block.instructions {
            match instruction {
                Instruction::LoadConst { destination, value } => {
                    self.temporaries
                        .insert(destination.clone(), value.clone());
                }

                Instruction::LoadVariable { destination, name } => {
                    let value = self
                        .variables
                        .get(name)
                        .expect("variable not found")
                        .clone();

                    self.temporaries.insert(destination.clone(), value);
                }

                Instruction::StoreVariable { name, source } => {
                    let value = self
                        .temporaries
                        .get(source)
                        .expect("temporary not found")
                        .clone();

                    self.variables.insert(name.clone(), value);
                }

                Instruction::Add {
                    destination,
                    left,
                    right,
                } => {
                    let a = self.get_int(left);
                    let b = self.get_int(right);

                    self.temporaries
                        .insert(destination.clone(), Value::Integer(a + b));
                }

                Instruction::Equal {
                    destination,
                    left,
                    right,
                } => {
                    let a = self.get_int(left);
                    let b = self.get_int(right);

                    self.temporaries
                        .insert(destination.clone(), Value::Boolean(a == b));
                }

                Instruction::Less {
                    destination,
                    left,
                    right,
                } => {
                    let a = self.get_int(left);
                    let b = self.get_int(right);

                    self.temporaries
                        .insert(destination.clone(), Value::Boolean(a < b));
                }

                Instruction::Jump { target } => {
                    return Some(target.clone());
                }

                Instruction::Branch {
                    condition,
                    then_block,
                    else_block,
                } => {
                    let cond = self.get_bool(condition);

                    if cond {
                        return Some(then_block.clone());
                    } else {
                        return Some(else_block.clone());
                    }
                }

                Instruction::Call {
                    callee, arguments, ..
                } => {
                    if callee == "print" {
                        let value = self
                            .temporaries
                            .get(&arguments[0])
                            .expect("print argument missing");

                        println!("{}", self.display_value(value));
                    }
                }

                Instruction::Return { .. } => {
                    return None;
                }

                other => {
                    println!("Skipping instruction: {:?}", other);
                }
            }
        }

        None
    }

    fn get_int(&self, name: &str) -> i64 {
        match self.temporaries.get(name).expect("integer temporary missing") {
            Value::Integer(v) => *v,
            other => panic!("expected integer, found {:?}", other),
        }
    }

    fn get_bool(&self, name: &str) -> bool {
        match self.temporaries.get(name).expect("boolean temporary missing") {
            Value::Boolean(v) => *v,
            other => panic!("expected boolean, found {:?}", other),
        }
    }

    fn display_value(&self, value: &Value) -> String {
        match value {
            Value::Integer(v) => v.to_string(),
            Value::Boolean(v) => v.to_string(),
            Value::String(v) => v.clone(),
            other => format!("{:?}", other),
        }
    }
}
