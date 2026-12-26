//! `Fade 5`, `Fade 5,$FFF,,$F00` and `Fade 5 To 1,2`.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.start(kinds::COMMAND_STATEMENT);
    parser.bump();
    let result = values(parser);
    parser.finish();
    result
}

fn values(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.number()?;
    if parser.eat(Command::COMMA) {
        super::palette::colours(parser)?;
    } else if parser.eat(Command::TO) {
        parser.number()?;
        if parser.eat(Command::COMMA) {
            parser.number()?;
        }
    }
    Ok(())
}
