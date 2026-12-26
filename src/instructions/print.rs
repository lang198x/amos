//! `Print`, `Print #` and `Lprint`. A comma or a semicolon goes between values, and one
//! can also come last. `Using` and a format can come before each value.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>, command: Command) -> Result<(), Skip> {
    parser.start(kinds::PRINT);
    parser.bump();
    let result = if command == Command::PRINT_TO_FILE || parser.eat(Command::HASH) {
        to_file(parser)
    } else {
        values(parser)
    };
    parser.finish();
    result
}

fn to_file(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.number()?;
    if parser.eat(Command::COMMA) {
        values(parser)
    } else {
        Ok(())
    }
}

fn values(parser: &mut Parser<'_>) -> Result<(), Skip> {
    while !parser.at_statement_end() {
        if parser.eat(Command::USING) {
            parser.text()?;
            if !parser.eat(Command::SEMICOLON) {
                return Err(parser.unexpected("a semicolon is missing after this format"));
            }
        }
        parser.expression()?;
        if !parser.eat(Command::COMMA) && !parser.eat(Command::SEMICOLON) {
            break;
        }
    }
    Ok(())
}
