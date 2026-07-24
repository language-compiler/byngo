use crate::core::error::CompilerError;
use crate::core::result::CompilerResult;

use crate::lexer::token::Token;
use crate::lexer::token_kind::TokenKind;
use crate::parser::nodes::FunctionNode;
use crate::parser::cursor::ParserCursor;
use crate::parser::nodes::ProgramNode;
pub struct Parser {
    cursor: ParserCursor,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            cursor: ParserCursor::new(tokens),
        }
    }
    
    fn parse_statement(
      &mut self,
    ) -> CompilerResult<crate::parser::nodes::StatementNode> {

      match self.peek() {

        Some(token) => {

            match token.kind {

                TokenKind::Let => {
                    self.parse_let_statement()
                }

                TokenKind::Return => {
                    self.parse_return_statement()
                }

                _ => {
                    self.parse_expression_statement()
                }
            }
        }

        None => {
            Err(
                CompilerError::parser(
                    "Unexpected end of file"
                )
            )
        }
      }
    }

    fn parse_return_statement(
      &mut self,
    ) -> CompilerResult<crate::parser::nodes::StatementNode> {

      use crate::parser::nodes::StatementNode;

      self.expect(TokenKind::Return)?;

      let value = self.parse_expression()?;

      Ok(
        StatementNode::Return(value)
      )
    }

    pub fn parse(&mut self) -> CompilerResult<ProgramNode> {
        self.parse_program()
    }

    fn parse_program(&mut self) -> CompilerResult<ProgramNode> {

      self.expect(TokenKind::Program)?;

      let name = self.expect(TokenKind::Identifier)?.lexeme;

      let mut functions = Vec::new();

      while !self.matches(TokenKind::EOF) {
        functions.push(
            self.parse_function()?
        );
      }

      Ok(
        ProgramNode {
            name,
            functions,
        }
      )
    }

    fn parse_function(
      &mut self,
    ) -> CompilerResult<crate::parser::nodes::FunctionNode> {

      use crate::parser::nodes::{
        BlockNode,
        FunctionNode,
      };
      
      self.expect(TokenKind::Function)?;

      let name = self.expect(TokenKind::Identifier)?.lexeme;

      self.expect(TokenKind::LeftParen)?;
      self.expect(TokenKind::RightParen)?;

      let body = self.parse_block()?;

      Ok(
          FunctionNode {
        	name,
        	body,
          }
      )

    }

    fn peek(&self) -> Option<&Token> {
        self.cursor.peek()
    }

    fn advance(&mut self) -> Option<&Token> {
        self.cursor.advance()
    }

    fn expect(&mut self, kind: TokenKind) -> CompilerResult<Token> {
        let token = self
            .advance()
            .ok_or_else(|| CompilerError::parser("Unexpected end of file"))?
            .clone();

        if token.kind != kind {
            return Err(
                CompilerError::parser(format!(
                    "Expected {:?}, found {:?}",
                    kind,
                    token.kind
                ))
            );
        }

        Ok(token)
    }

    fn matches(&mut self, kind: TokenKind) -> bool {
        if let Some(token) = self.peek() {
            if token.kind == kind {
                self.advance();
                return true;
            }
        }

        false
    }

    fn parse_block(
       &mut self,
    ) -> CompilerResult<crate::parser::nodes::BlockNode> {

      use crate::parser::nodes::BlockNode;

      self.expect(TokenKind::LeftBrace)?;

      let mut statements = Vec::new();

      while !self.matches(TokenKind::RightBrace) {

        if self.matches(TokenKind::EOF) {
            return Err(
                CompilerError::parser(
                    "Unexpected end of block"
                )
            );
        }

        // Placeholder until we implement statements
	statements.push(
    	   self.parse_statement()?
	);
      }

      Ok(
        BlockNode {
            statements,
        }
      )
    }
    
   fn parse_expression(
     &mut self,
   ) -> CompilerResult<crate::parser::nodes::ExpressionNode> {

     self.parse_call_expression()

   }
   fn parse_expression_statement(
     &mut self,
   ) -> CompilerResult<crate::parser::nodes::StatementNode> {

    use crate::parser::nodes::StatementNode;

    let expr = self.parse_expression()?;

    Ok(
        StatementNode::Expression(expr)
    )
   }

   fn parse_call_expression(
     &mut self,
   ) -> CompilerResult<crate::parser::nodes::ExpressionNode> {

     let mut expr = self.parse_primary()?;

     while self.matches(TokenKind::LeftParen) {

        expr = self.finish_call(expr)?;

     }

     Ok(expr)
   }

   fn parse_let_statement(
     &mut self,
   ) -> CompilerResult<crate::parser::nodes::StatementNode> {

    use crate::parser::nodes::StatementNode;

    self.expect(TokenKind::Let)?;

    let name =
        self.expect(TokenKind::Identifier)?
            .lexeme;

    self.expect(TokenKind::Equal)?;

    let value = self.parse_expression()?;

    Ok(
        StatementNode::Let {
            name,
            value,
        }
    )
  }

  fn parse_primary(
    &mut self,
  ) -> CompilerResult<crate::parser::nodes::ExpressionNode> {

    use crate::parser::nodes::ExpressionNode;

    let token = self
        .advance()
        .ok_or_else(|| CompilerError::parser("Unexpected end of expression"))?
        .clone();

    match token.kind {

        TokenKind::Identifier => {
            Ok(ExpressionNode::Identifier(token.lexeme))
        }

        TokenKind::Integer => {
            Ok(
                ExpressionNode::IntegerLiteral(
                    token.lexeme.parse().unwrap()
                )
            )
        }

        TokenKind::String => {
            Ok(
                ExpressionNode::StringLiteral(
                    token.lexeme
                )
            )
        }

        _ => Err(
            CompilerError::parser(
                format!(
                    "Unexpected token {:?}",
                    token.kind
                )
            )
        ),
    }
  }
  fn finish_call(
    &mut self,
    callee: crate::parser::nodes::ExpressionNode,
  ) -> CompilerResult<crate::parser::nodes::ExpressionNode> {

    use crate::parser::nodes::ExpressionNode;

    let mut arguments = Vec::new();

    if !self.matches(TokenKind::RightParen) {

        loop {

            arguments.push(
                self.parse_expression()?
            );

            if self.matches(TokenKind::RightParen) {
                break;
            }

            self.expect(TokenKind::Comma)?;
        }
    }

    Ok(
        ExpressionNode::Call {
            callee: Box::new(callee),
            arguments,
        }
    )
  }

}
