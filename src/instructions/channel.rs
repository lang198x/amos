//! `Channel 1 To Sprite 2`. An address can take the place of `Sprite`.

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
    parser.number()?;
    parser.to()?;
    if let Some(Kind::Command(
        Command::SPRITE
        | Command::BOB
        | Command::RAINBOW
        | Command::SCREEN_DISPLAY
        | Command::SCREEN_OFFSET
        | Command::SCREEN_SIZE,
    )) = parser.peek()
    {
        parser.bump();
    }
    parser.number()
}
