//! `On A Goto ONE,TWO`, with `Goto`, `Gosub` or `Proc` and a list.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.start(kinds::ON);
    parser.bump();
    let result = parser.expression().and_then(|()| list(parser));
    parser.finish();
    result
}

/// Reads `Goto`, `Gosub` or `Proc` and the list after it.
pub(super) fn list(parser: &mut Parser<'_>) -> Result<(), Skip> {
    if parser.eat(Command::GOTO) || parser.eat(Command::GOSUB) {
        parser.targets()
    } else if parser.at(Command::PROC) {
        parser.list(Parser::call)
    } else {
        Err(parser.unexpected("Goto, Gosub or Proc is missing"))
    }
}
