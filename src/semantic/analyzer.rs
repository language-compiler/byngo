use crate::ast::*;
use crate::core::result::CompilerResult;
use crate::core::error::CompilerError;
use super::prelude::install_prelude;
use super::{
    resolver::Resolver,
    scope::{Scope, ScopeRef},
};

#[derive(Debug)]
pub struct SemanticAnalyzer {
    global: ScopeRef,
    resolver: Resolver,
}

impl SemanticAnalyzer {
    pub fn new() -> Self {

      let global = Scope::new();
      let mut resolver =
         Resolver::new(global.clone());

      install_prelude(&mut resolver)
         .expect("Failed to install prelude");

      Self {
        global,
        resolver,
      }
    }

    pub fn analyze(
      &mut self,
      program: &Program,
    ) -> CompilerResult<()> {

        for function in &program.functions {
		self.resolver
    		  .define_function(function.name.clone())
    		  .map_err(CompilerError::semantic)?;
        }
        self.visit_program(program)?;
        println!(
            "Semantic analysis completed."
        );
	Ok(())
    }

    fn visit_program(
      &mut self,
      program: &Program,
    ) -> CompilerResult<()> {

      for function in &program.functions {
        self.visit_function(function)?;
      }

      Ok(())
    }

    fn visit_function(
  	&mut self,
  	function: &Function,
    ) -> CompilerResult<()> {

    	self.resolver.enter_scope();

    	for parameter in &function.parameters {
           self.resolver
              .define_variable(parameter.clone())
              .map_err(CompilerError::semantic)?;
    	}

    	self.visit_block(&function.body)?;

    	self.resolver.leave_scope();

    	Ok(())
    }

    fn visit_block(
      &mut self,
      block: &Block,
    ) -> CompilerResult<()> {

      for statement in &block.statements {
        self.visit_statement(statement)?;
      }

      Ok(())
    }

    fn visit_nested_block(
    	&mut self,
    	block: &Block,
    ) -> CompilerResult<()> {

    	self.resolver.enter_scope();

    	let result = self.visit_block(block);

    	self.resolver.leave_scope();

    	result
    }

    fn visit_expression(
      &mut self,
      expression: &Expression,
    ) -> CompilerResult<()> {

      match expression {

        Expression::Literal(_) => {
            // literals are always valid
        }

        Expression::Identifier(name) => {

            if self.resolver
                .resolve(name)
                .is_none()
            {
                return Err(
                    CompilerError::semantic(
                        format!(
                            "Undefined symbol '{}'",
                            name
                        )
                    )
                );
            }
        }

        Expression::Binary {
            left,
            right,
            ..
        } => {

            self.visit_expression(left)?;
            self.visit_expression(right)?;
        }

        Expression::Unary {
            operand,
            ..
        } => {

            self.visit_expression(operand)?;
        }

        Expression::Call {
            callee,
            arguments,
        } => {

            self.visit_expression(callee)?;

            for argument in arguments {
                self.visit_expression(argument)?;
            }
        }
      }

      Ok(())
    }    

    fn visit_statement(
      &mut self,
      statement: &Statement,
    ) -> CompilerResult<()> {

      match statement {

        Statement::Let { name, value } => {

          self.resolver
            .define_variable(name.clone())
            .map_err(CompilerError::semantic)?;

          self.visit_expression(value)?;
        }

        Statement::Assign { name, value } => {

          self.resolver
            .resolve_variable(name)
            .map_err(CompilerError::semantic)?;

          self.visit_expression(value)?;
        }

        Statement::Return(expr) => {

            self.visit_expression(expr)?;
        }

        Statement::Expression(expr) => {

           self.visit_expression(expr)?;
        }

        Statement::If {
                condition,
                then_block,
                else_block,
        } => {

                self.visit_expression(condition)?;
                self.visit_nested_block(then_block)?;

                if let Some(block) = else_block {
                        self.visit_nested_block(block)?;
                }
        }

        Statement::While {
                condition,
                body,
        } => {

                self.visit_expression(condition)?;
                self.visit_nested_block(body)?;
        }

        Statement::Loop {
                body,
        } => {

                self.visit_nested_block(body)?;
        }

        Statement::Break => {}

        Statement::Continue => {}
      }

          Ok(())
      }
    }

//}
 
