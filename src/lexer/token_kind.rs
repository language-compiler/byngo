#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {

    // Identifiers
    Identifier,

    // Literals
    Integer,
    Float,
    String,

    // Keywords
    Let,
    Fn,
    Return,
    If,
    Else,
    While,
    True,
    False,

    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Equal,
    EqualEqual,

    // Delimiters
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Colon,
    Semicolon,

    // Special
    EOF,
    Unknown,
}
