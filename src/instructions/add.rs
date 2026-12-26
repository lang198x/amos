//! `Add A,1` and `Add A,1,2 To 5`, which keeps `A` from 2 to 5.
//!
//! Without the `To`, AMOS skips the word after the third value. Easy AMOS and
//! The Creator say nothing, but testing the program crashes Professional.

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
    parser.variable_of(Type::Number)?;
    parser.comma()?;
    parser.number()?;
    if parser.eat(Command::COMMA) {
        parser.number()?;
        if !parser.eat(Command::TO) {
            return Err(parser.unsupported("Add with a third value but no To is not supported"));
        }
        parser.number()?;
    }
    Ok(())
}
