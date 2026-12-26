//! `Sort A(0)`, which takes an item of the array to sort.

use crate::commands::Command;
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
    let (_, span) = parser.variable()?;
    if parser.before() != Some(Kind::Command(Command::RIGHT_BRACKET)) {
        parser.invalid(&span, "this must be an item of an array");
    }
    Ok(())
}
