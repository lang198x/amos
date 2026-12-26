//! `Field 1,10 As A$,5 As B$`.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip, Type};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.start(kinds::COMMAND_STATEMENT);
    parser.bump();
    let result = values(parser);
    parser.finish();
    result
}

fn values(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.number()?;
    parser.comma()?;
    parser.list(|parser| {
        parser.number()?;
        if !parser.eat(Command::AS) {
            return Err(parser.unexpected("As is missing"));
        }
        parser.variable_of(Type::Text)
    })
}
