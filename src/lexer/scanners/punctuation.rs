use crate::core::error::CompilerError;
use crate::core::result::CompilerResult;

use crate::lexer::cursor::Cursor;
use crate::lexer::token::Token;
use crate::lexer::token_kind::TokenKind;

use crate::source::span::Span;

pub struct PunctuationScanner;

impl PunctuationScanner {
    pub fn can_scan(ch: char) -> bool {
        matches!(ch, ',' | ';' | ':')
    }

    pub fn scan(cursor: &mut Cursor) -> CompilerResult<Token> {
        let start = cursor.location();

        let ch = cursor.advance().unwrap();

        let kind = match ch {
            ',' => TokenKind::Comma,
            ';' => TokenKind::Semicolon,
            ':' => TokenKind::Colon,

            _ => {
                return Err(
                    CompilerError::lexer(
                        format!("unknown punctuation '{}'", ch)
                    )
                );
            }
        };

        Ok(
            Token::new(
                kind,
                ch.to_string(),
                Span::new(start, cursor.location()),
            )
        )
    }
}
