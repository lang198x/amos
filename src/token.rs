use crate::Span;

/// What a token is, before it goes into the tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TokenKind {
    Whitespace,
    Newline,
    Word,
    Integer,
    String,
    UnterminatedString,
    Colon,
    Comment,
    Symbol,
    InvalidControl,
}

/// A token's kind, and its place in the source.
#[derive(Debug)]
pub(crate) struct Token {
    pub(crate) kind: TokenKind,
    pub(crate) span: Span,
}
