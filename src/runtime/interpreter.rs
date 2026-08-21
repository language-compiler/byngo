use std::collections::HashMap;

use crate::sir::{Block, Function, Instruction, Module, Value};

pub struct Interpreter {
    variables: HashMap<String, Value>,
    temporaries: HashMap<String, Value>,
}

enum BlockResult {
    Jump(String),
    Return(Option<Value>),
    End,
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

        self.run_function(module, main, Vec::new());
    }

    fn run_function(
        &mut self,
        module: &Module,
        function: &Function,
        arguments: Vec<Value>,
    ) -> Option<Value> {
        if arguments.len() != function.parameters.len() {
            panic!(
                "function '{}' expected {} arguments, got {}",
                function.name,
                function.parameters.len(),
                arguments.len()
            );
        }

        let saved_variables =
            std::mem::replace(
                &mut self.variables,
                HashMap::new(),
            );

        let saved_temporaries =
            std::mem::replace(
                &mut self.temporaries,
                HashMap::new(),
            );

        for (parameter, argument) in function
            .parameters
            .iter()
            .zip(arguments.into_iter())
        {
            self.variables
                .insert(parameter.clone(), argument);
        }

        let mut current =
            String::from("entry");

        let result = loop {
            let block = function
                .blocks
                .iter()
                .find(|b| b.name == current)
                .unwrap_or_else(|| {
                    panic!(
                        "block not found: current='{}', available={:?}",
                        current,
                        function
                            .blocks
                            .iter()
                            .map(|b| &b.name)
                            .collect::<Vec<_>>()
                    )
                });

            match self.run_block(module, block) {
                BlockResult::Jump(target) => {
                    current = target;
                }

                BlockResult::Return(value) => {
                    break value;
                }

                BlockResult::End => {
                    break None;
                }
            }
        };

        self.variables = saved_variables;
        self.temporaries = saved_temporaries;

        result
    }

    fn run_block(
        &mut self,
        module: &Module,
        block: &Block,
    ) -> BlockResult {
        for instruction in &block.instructions {
            match instruction {
                Instruction::LoadConst {
                    destination,
                    value,
                } => {
                    self.temporaries
                        .insert(destination.clone(), value.clone());
                }

                Instruction::LoadVariable {
                    destination,
                    name,
                } => {
                    let value = self
                        .variables
                        .get(name)
                        .unwrap_or_else(|| {
                            panic!(
                                "variable '{}' not found",
                                name
                            )
                        })
                        .clone();

                    self.temporaries
                        .insert(destination.clone(), value);
                }

                Instruction::StoreVariable {
                    name,
                    source,
                } => {
                    let value = self
                        .temporaries
                        .get(source)
                        .expect("temporary not found")
                        .clone();

                    self.variables
                        .insert(name.clone(), value);
                }

                Instruction::Add {
                    destination,
                    left,
                    right,
                } => {
                    let a = self.get_int(left);
                    let b = self.get_int(right);

                    self.temporaries.insert(
                        destination.clone(),
                        Value::Integer(a + b),
                    );
                }

                Instruction::Equal {
                    destination,
                    left,
                    right,
                } => {
                    let a = self.get_int(left);
                    let b = self.get_int(right);

                    self.temporaries.insert(
                        destination.clone(),
                        Value::Boolean(a == b),
                    );
                }

                Instruction::Less {
                    destination,
                    left,
                    right,
                } => {
                    let a = self.get_int(left);
                    let b = self.get_int(right);

                    self.temporaries.insert(
                        destination.clone(),
                        Value::Boolean(a < b),
                    );
                }

                Instruction::Jump { target } => {
                    return BlockResult::Jump(target.clone());
                }

                Instruction::Branch {
                    condition,
                    then_block,
                    else_block,
                } => {
                    let cond =
                        self.get_bool(condition);

                    if cond {
                        return BlockResult::Jump(
                            then_block.clone(),
                        );
                    } else {
                        return BlockResult::Jump(
                            else_block.clone(),
                        );
                    }
                }

                Instruction::Call {
                    destination,
                    callee,
                    arguments,
                } => {
                    let values =
                        arguments
                            .iter()
                            .map(|argument| {
                                self.temporaries
                                    .get(argument)
                                    .unwrap_or_else(|| {
                                        panic!(
                                            "call argument temporary '{}' not found",
                                            argument
                                        )
                                    })
                                    .clone()
                            })
                            .collect::<Vec<_>>();

                    if callee == "print" {
                        if values.len() != 1 {
                            panic!(
                                "print expects exactly 1 argument, got {}",
                                values.len()
                            );
                        }

                        println!(
                            "{}",
                            self.display_value(&values[0])
                        );

                        if let Some(destination) =
                            destination
                        {
                            self.temporaries.insert(
                                destination.clone(),
                                Value::Null,
                            );
                        }

                        continue;
                    }

                    let function =
                        module
                            .functions
                            .iter()
                            .find(|f| f.name == *callee)
                            .unwrap_or_else(|| {
                                panic!(
                                    "function '{}' not found",
                                    callee
                                )
                            });

                    let return_value =
                        self.run_function(
                            module,
                            function,
                            values,
                        );

                    if let Some(destination) =
                        destination
                    {
                        let value =
                            return_value
                                .unwrap_or(Value::Null);

                        self.temporaries.insert(
                            destination.clone(),
                            value,
                        );
                    }
                }

                Instruction::Return { value } => {
                    let return_value =
                        value.as_ref().map(|name| {
                            self.temporaries
                                .get(name)
                                .unwrap_or_else(|| {
                                    panic!(
                                        "return temporary '{}' not found",
                                        name
                                    )
                                })
                                .clone()
                        });

                    return BlockResult::Return(
                        return_value,
                    );
                }

                other => {
                    println!(
                        "Skipping instruction: {:?}",
                        other
                    );
                }
            }
        }

        BlockResult::End
    }

    fn get_int(&self, name: &str) -> i64 {
        match self
            .temporaries
            .get(name)
            .expect("integer temporary missing")
        {
            Value::Integer(v) => *v,

            other => {
                panic!(
                    "expected integer, found {:?}",
                    other
                )
            }
        }
    }

    fn get_bool(&self, name: &str) -> bool {
        match self
            .temporaries
            .get(name)
            .expect("boolean temporary missing")
        {
            Value::Boolean(v) => *v,

            other => {
                panic!(
                    "expected boolean, found {:?}",
                    other
                )
            }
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
