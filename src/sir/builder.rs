use crate::ast::{
    Program,
    Function as AstFunction,
    Block as AstBlock,
    Statement,
    Expression,
    Literal,
    BinaryOperator,
    UnaryOperator,
};

use crate::sir::{
    Module,
    Function,
    Block,
    BlockId,
    Instruction,
    Value,
};

pub struct SirBuilder {
    temp_counter: usize,
    block_counter: usize,
    loop_stack: Vec<LoopContext>,
}

#[derive(Debug, Clone)]
struct LoopContext {
    continue_target: String,
    break_target: String,
}

impl SirBuilder {
    pub fn new() -> Self {
        Self {
            temp_counter: 0,
	    block_counter: 0,
	    loop_stack: Vec::new(),
        }
    }

    fn temp(&mut self) -> String {
        let name = format!("%{}", self.temp_counter);
        self.temp_counter += 1;
        name
    }

    fn block_name(
      &mut self,
      prefix: &str,
    ) -> String {

      let name =
        format!("{}{}", prefix, self.block_counter);

      self.block_counter += 1;

      name
    }
    fn new_block(
      &mut self,
      prefix: &str,
    ) -> Block {

      Block::new(
        self.block_name(prefix)
      )
    }
    
    fn add_block(
       &mut self,
       function: &mut Function,
       block: Block,
    ) -> BlockId {

       let name = block.name.clone();

       function.add_block(block);

       name
    }

    fn continuation_block(
       &mut self,
       function: &mut Function,
       prefix: &str,
    ) -> BlockId {

       let block = self.new_block(prefix);

       self.add_block(function, block)
    }

    pub fn build_program(
      &mut self,
      program: &Program,
    ) -> Module {

      let mut module =
        Module::new(program.name.clone());

      for function in &program.functions {
        module.add_function(
            self.build_function(function)
        );
      }

      module
    }

    fn build_function(
      &mut self,
      function: &AstFunction,
    ) -> Function {
      let mut sir_function =
        Function::new(
    	    	function.name.clone(),
        	function.parameters.clone(),
        );

      let mut current_block =
        Block::new("entry");

      for statement in &function.body.statements {
        let next_name = self.build_statement(
            statement,
            &mut current_block,
            &mut sir_function,
        );

        if next_name != current_block.name {
            // The current block has terminated (if/while/loop).
            // Move it into the function and continue in the returned block.
            sir_function.add_block(current_block);
            current_block = Block::new(next_name);
        }
      }

    // Add the final current block.
      sir_function.add_block(current_block);

      sir_function
    }


    fn build_statement(
     &mut self,
     statement: &Statement,
     block: &mut Block,
     function: &mut Function,
    ) -> BlockId {

      match statement {

      Statement::Let { name, value } => {

        let source =
            self.build_expression(value, block);

        block.push(
            Instruction::StoreVariable {
                name: name.clone(),
                source,
            }
        );
	return block.name.clone();
      }
      
      Statement::Assign { name, value } => {

       let source =
           self.build_expression(value, block);

        block.push(
          Instruction::StoreVariable {
            name: name.clone(),
            source,
          }
        );
	return block.name.clone();
      }

      Statement::Expression(expr) => {

        self.build_expression(expr, block);
	return block.name.clone();
      }

      Statement::Return(expr) => {

        let value =
            self.build_expression(expr, block);

        block.push(
            Instruction::Return {
                value: Some(value),
            }
        );
	return block.name.clone();
      }
      Statement::If {
    	condition,
    	then_block,
    	else_block,
      } => {
    	let condition_value =
           self.build_expression(condition, block);

    	let then_name =
           self.block_name("then");

    	let merge_name =
           self.block_name("merge");

    	let else_name =
          match else_block {
            Some(_) => self.block_name("else"),
            None => merge_name.clone(),
          };

    	block.push(
          Instruction::Branch {
            condition: condition_value,
            then_block: then_name.clone(),
            else_block: else_name.clone(),
          }
    	);

    	// -------------------------
    	// THEN
    	// -------------------------

    	let mut then_sir =
            Block::new(then_name.clone());

    	for statement in &then_block.statements {
           let next_name = self.build_statement(
              statement,
              &mut then_sir,
              function,
           );

           if next_name != then_sir.name {
              function.add_block(then_sir);
              then_sir = Block::new(next_name);
           }
        }

    	if !matches!(
           then_sir.instructions.last(),
           Some(Instruction::Jump { .. })
              | Some(Instruction::Branch { .. })
              | Some(Instruction::Return { .. })
        ) {
           then_sir.push(
               Instruction::Jump {
                  target: merge_name.clone(),
               }
           );
    	}

    	function.add_block(then_sir);

    	// -------------------------
    	// ELSE
    	// -------------------------

    	if let Some(else_body) = else_block {
           let mut else_sir =
              Block::new(else_name.clone());

           for statement in &else_body.statements {
             let next_name = self.build_statement(
                statement,
                &mut else_sir,
                function,
              );

              if next_name != else_sir.name {
                function.add_block(else_sir);
                else_sir = Block::new(next_name);
              }
           }

           if !matches!(
             else_sir.instructions.last(),
             Some(Instruction::Jump { .. })
                | Some(Instruction::Branch { .. })
                | Some(Instruction::Return { .. })
           ) {
             else_sir.push(
                Instruction::Jump {
                    target: merge_name.clone(),
                }
             );
           }

           function.add_block(else_sir);
    	}

    	// IMPORTANT:
    	//
    	// Do NOT add merge_sir here.
    	//
    	// The caller owns the continuation block and will create it.
    	return merge_name;
      }


      Statement::While {

        condition,

        body,

      } => {

        let cond_name =
          self.block_name("while_cond");

        let body_name =
          self.block_name("while_body");

        let exit_name =
          self.block_name("while_exit");
        
        block.push(
          Instruction::Jump {
            target: cond_name.clone(),
            }
        );         
	self.loop_stack.push(
    		LoopContext {
        		continue_target: cond_name.clone(),
        		break_target: exit_name.clone(),
    		}
	);


        let mut cond_block =
          Block::new(cond_name.clone());

        let condition_value =
          self.build_expression(
            condition,
            &mut cond_block,
          );

        cond_block.push(
          Instruction::Branch {
            condition: condition_value,
            then_block: body_name.clone(),
            else_block: exit_name.clone(),
          }
        );

        function.add_block(cond_block);

        let mut body_block =
          Block::new(body_name.clone());

        for statement in &body.statements {

    	   let next_name = self.build_statement(
        	statement,
        	&mut body_block,
        	function,
    	   );

    	   if next_name != body_block.name {
        	function.add_block(body_block);
        	body_block = Block::new(next_name);
    	   }
	}

	if !matches!(
	    body_block.instructions.last(),
   	    Some(Instruction::Jump { .. })
                | Some(Instruction::Branch { .. })
        	| Some(Instruction::Return { .. })
	) {
    	  body_block.push(
        	Instruction::Jump {
            	  target: cond_name.clone(),
          	}
    	  );
	}

	function.add_block(body_block);

	self.loop_stack.pop();

	return exit_name;

        }

        Statement::Loop { body } => {

          let loop_name =
               self.block_name("loop_body");

          let exit_name =
              self.block_name("loop_exit");

          block.push(
             Instruction::Jump {
                 target: loop_name.clone(),
             }
          );
	  self.loop_stack.push(
                LoopContext {
            	  continue_target: loop_name.clone(),
            	  break_target: exit_name.clone(),
        	}
    	  );

          let mut loop_block =
               Block::new(loop_name.clone());

          for statement in &body.statements {
    	    let next_name = self.build_statement(
        	statement,
        	&mut loop_block,
        	function,
    	    );

    	    if next_name != loop_block.name {
        	function.add_block(loop_block);
        	loop_block = Block::new(next_name);
    	    }
	  }

	  if !matches!(
    	     loop_block.instructions.last(),
    	     Some(Instruction::Jump { .. })
        	| Some(Instruction::Branch { .. })
        	| Some(Instruction::Return { .. })
	  ) {
    	    loop_block.push(
        	Instruction::Jump {
            	  target: loop_name.clone(),
        	}
    	    );
	  }

	  function.add_block(loop_block);

          let exit_block =
            Block::new(exit_name.clone());

          function.add_block(exit_block);
          self.loop_stack.pop();
	  return exit_name;
        }

	Statement::Break => {

        let target =
           self.loop_stack
            .last()
            .expect("break used outside loop")
            .break_target
            .clone();

    	   block.push(
        	Instruction::Jump {
            		target,
        	}
    	   );
	   return block.name.clone();
	}
        
	Statement::Continue => {

        let target =
          self.loop_stack
            .last()
            .expect("continue used outside loop")
            .continue_target
            .clone();

    	   block.push(
        	Instruction::Jump {
           	 target,
        	}
    	   );
	   return block.name.clone();
	}

     }
     block.name.clone()
    }

    fn build_expression(
      &mut self,
      expression: &Expression,
      block: &mut Block,
    ) -> String {

     match expression {

        Expression::Literal(Literal::Integer(value)) => {

            let temp = self.temp();

            block.push(
                Instruction::LoadConst {
                    destination: temp.clone(),
                    value: Value::Integer(*value),
                }
            );

            temp
        }

        Expression::Literal(Literal::String(value)) => {

            let temp = self.temp();

            block.push(
                Instruction::LoadConst {
                    destination: temp.clone(),
                    value: Value::String(value.clone()),
                }
            );

            temp
        }

        Expression::Identifier(name) => {

            let temp = self.temp();

            block.push(
                Instruction::LoadVariable {
                    destination: temp.clone(),
                    name: name.clone(),
                }
            );

            temp
        }
	Expression::Binary {
      	  left,
      	  operator,
      	  right,
    	} => {

      	  let left_value =
        	self.build_expression(left, block);

      	  let right_value =
        	self.build_expression(right, block);

      	  let destination = self.temp();

      	  let instruction = match operator {

        	BinaryOperator::Add =>
            	  Instruction::Add {
                	destination: destination.clone(),
                	left: left_value,
                	right: right_value,
            	  },

        	BinaryOperator::Subtract =>
            	  Instruction::Subtract {
                	destination: destination.clone(),
                	left: left_value,
                	right: right_value,
            	  },

        	BinaryOperator::Multiply =>
            	  Instruction::Multiply {
                	destination: destination.clone(),
                	left: left_value,
                	right: right_value,
            	  },

        	BinaryOperator::Divide =>
            	  Instruction::Divide {
                	destination: destination.clone(),
                	left: left_value,
                	right: right_value,
            	  },
		
		BinaryOperator::NotEqual =>
    		  Instruction::NotEqual {
        		destination: destination.clone(),
        		left: left_value,
        		right: right_value,
    		},

		BinaryOperator::Less =>
    		  Instruction::Less {
        		destination: destination.clone(),
        		left: left_value,
        		right: right_value,
    		},

		BinaryOperator::LessEqual =>
    		  Instruction::LessEqual {
        		destination: destination.clone(),
        		left: left_value,
        		right: right_value,
    		},

		BinaryOperator::Greater =>
    		  Instruction::Greater {
        		destination: destination.clone(),
        		left: left_value,
        		right: right_value,
    		},

		BinaryOperator::GreaterEqual =>
    		  Instruction::GreaterEqual {
        		destination: destination.clone(),
        		left: left_value,
        		right: right_value,
    		},

		BinaryOperator::And =>
    		  Instruction::And {
        		destination: destination.clone(),
        		left: left_value,
        		right: right_value,
    		},

		BinaryOperator::Or =>
    		  Instruction::Or {
        		destination: destination.clone(),
        		left: left_value,
        		right: right_value,
    		},

        	BinaryOperator::Equal =>
             	  Instruction::Equal {
                	destination: destination.clone(),
                	left: left_value,
                	right: right_value,
             	  },
    	    };

    	    block.push(instruction);

     	    destination
	}	

	Expression::Unary {
    	   operator,
    	   operand,
	} => {

    	  let value =
        	self.build_expression(operand, block);

    	  let destination = self.temp();

    	  match operator {

           UnaryOperator::Not => {

            block.push(
                Instruction::Not {
                    destination: destination.clone(),
                    operand: value,
                }
            );

            destination
           }

           UnaryOperator::Negate => {
   	        let zero = self.temp();

    		block.push(
        	  Instruction::LoadConst {
            		destination: zero.clone(),
            		value: Value::Integer(0),
        	  }
    		);

    		block.push(
        	   Instruction::Subtract {
            		 destination: destination.clone(),
           		 left: zero,
            		 right: value,
        	   }
    		);

    		destination
           }

    	  }
	}

	Expression::Literal(Literal::Boolean(value)) => {

    	  let destination = self.temp();

    	  block.push(
            Instruction::LoadConst {
              destination: destination.clone(),
              value: Value::Boolean(*value),
            }
    	 );

          destination
	}
        Expression::Call {
    	  callee,
    	  arguments,
	} => {

    	  let mut args = Vec::new();
    	  for argument in arguments {
        	args.push(
            	  self.build_expression(argument, block)
        	);
    	  }

    	  let destination = self.temp();

    	  if let Expression::Identifier(name) = &**callee {

             block.push(
                Instruction::Call {
                  destination: Some(destination.clone()),
                  callee: name.clone(),
                  arguments: args,
                }
             );

             destination

    	  } else {

            panic!("Only identifier calls are currently supported.");
    	  }
          //        _ => {
          //  		todo!("SIR lowering for this binary operator is not implemented yet")
	  //}
        }
     }
    }
}
