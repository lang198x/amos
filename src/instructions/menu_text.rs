//! `Menu$(1,2)="Load","Picture"`. It takes up to four strings, and any but the
//! fourth can be left out before a comma.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.start(kinds::MENU_TEXT);
    let result = parser.function().and_then(|()| strings(parser));
    parser.finish();
    result
}

fn strings(parser: &mut Parser<'_>) -> Result<(), Skip> {
    if !parser.eat(Command::EQUALS) {
        return Err(parser.unexpected("an equals sign is missing"));
    }
    for _ in 0..3 {
        if !parser.at(Command::COMMA) {
            parser.expression()?;
        }
        if !parser.eat(Command::COMMA) {
            return Ok(());
        }
    }
    parser.expression()
}
