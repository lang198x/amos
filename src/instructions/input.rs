//! `Input`, `Line Input` and the forms that read a file. A string can come
//! first, with a semicolon after it, to show as a prompt.

use crate::commands::Command;
use crate::kinds;
use crate::lexer::Kind;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>, command: Command) -> Result<(), Skip> {
    parser.start(kinds::COMMAND_STATEMENT);
    parser.bump();
    let result = values(parser, command);
    parser.finish();
    result
}

fn values(parser: &mut Parser<'_>, command: Command) -> Result<(), Skip> {
    if command == Command::INPUT_FROM_FILE || command == Command::LINE_INPUT_FROM_FILE {
        parser.number()?;
        parser.comma()?;
    } else if parser.peek() != Some(Kind::Name) {
        parser.text()?;
        if !parser.eat(Command::SEMICOLON) {
            return Err(parser.unexpected("a semicolon is missing after this prompt"));
        }
    }
    parser.list(|parser| parser.variable().map(|_| ()))?;
    parser.eat(Command::SEMICOLON);
    Ok(())
}
