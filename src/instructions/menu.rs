//! The menu commands that take an item, such as `Menu Active(1,2)`, `Set Menu` and
//! `Menu Key`. `Menu$` has a module of its own.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip, Type};

pub(super) fn parse(parser: &mut Parser<'_>, command: Command) -> Result<(), Skip> {
    parser.start(kinds::COMMAND_STATEMENT);
    parser.bump();
    let result = values(parser, command);
    parser.finish();
    result
}

fn values(parser: &mut Parser<'_>, command: Command) -> Result<(), Skip> {
    let is_item = parser.at(Command::LEFT_BRACKET);
    match command {
        Command::MENU_DEL if !is_item => return Ok(()),
        Command::MENU_DEL | Command::SET_MENU | Command::MENU_KEY => {}
        // The others can take the number of a level instead.
        _ if !is_item => return parser.number(),
        _ => {}
    }
    if !is_item {
        return Err(parser.unexpected("the item of the menu is missing"));
    }
    parser.places()?;
    match command {
        Command::SET_MENU => {
            parser.to()?;
            parser.number()?;
            parser.comma()?;
            parser.number()
        }
        Command::MENU_KEY if parser.eat(Command::TO) => key(parser),
        _ => Ok(()),
    }
}

/// Reads a key: a string, or a number and perhaps which shift keys go with it.
fn key(parser: &mut Parser<'_>) -> Result<(), Skip> {
    if parser.expression()? != Type::Text && parser.eat(Command::COMMA) {
        parser.number()?;
    }
    Ok(())
}
