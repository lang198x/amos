//! `Set Buffer 20` and `Set Stack 50`. Each takes a plain whole number.

use crate::kinds;
use crate::lexer::Kind;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.start(kinds::COMMAND_STATEMENT);
    parser.bump();
    let result = values(parser);
    parser.finish();
    result
}

fn values(parser: &mut Parser<'_>) -> Result<(), Skip> {
    if parser.peek() != Some(Kind::Integer) {
        return Err(parser.unexpected("a whole number is missing"));
    }
    parser.number()
}
