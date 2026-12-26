//! `Shared A,B$()` and `Global A,B$()`. Each must be alone on its line.

use lang198x_syntax::SyntaxKind;

use crate::commands::Command;
use crate::kinds;
use crate::lexer::Kind;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>, kind: SyntaxKind) -> Result<(), Skip> {
    let message = format!("{} must be alone on its line", parser.next_name());
    if !parser.at_line_start() {
        return Err(parser.unexpected(&message));
    }
    parser.start(kind);
    parser.bump();
    let result = parser
        .list(name)
        .and_then(|()| super::procedure::alone(parser, &message));
    parser.finish();
    result
}

/// Reads a variable, or an array with an empty pair of brackets.
fn name(parser: &mut Parser<'_>) -> Result<(), Skip> {
    if parser.peek() != Some(Kind::Name) {
        return Err(parser.unexpected("a variable is missing"));
    }
    let start = parser.checkpoint();
    parser.bump();
    if !parser.at(Command::LEFT_BRACKET) {
        parser.start_at(start, kinds::NAME);
        parser.finish();
        return Ok(());
    }
    parser.start_at(start, kinds::ARRAY_ITEM);
    parser.start(kinds::ARGUMENTS);
    parser.bump();
    let result = if parser.eat(Command::RIGHT_BRACKET) {
        Ok(())
    } else {
        Err(parser.unexpected("an array here has empty brackets"))
    };
    parser.finish();
    parser.finish();
    result
}
