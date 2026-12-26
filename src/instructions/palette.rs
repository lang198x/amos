//! `Palette` and `Default Palette`, with up to 32 colours. Any but the first can
//! be left out.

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
    colours(parser)
}

/// Reads a list of colours.
pub(super) fn colours(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.number()?;
    for _ in 1..32 {
        if !parser.eat(Command::COMMA) {
            break;
        }
        parser.number()?;
    }
    Ok(())
}
