//! `Trap`, which goes before the statement whose error it catches.

use crate::kinds;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.start(kinds::TRAP);
    parser.bump();
    let result = match parser.peek() {
        Some(kind) if !parser.at_statement_end() => parser.nested(|parser| parser.statement(kind)),
        _ => Err(parser.unexpected("the statement after Trap is missing")),
    };
    parser.finish();
    result
}
