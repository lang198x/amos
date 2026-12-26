//! `Polyline 1,2 To 3,4` and `Polygon`. A `To` can come first, to go on from the
//! last point.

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
    if !parser.at(Command::TO) {
        point(parser)?;
    }
    while parser.eat(Command::TO) {
        point(parser)?;
    }
    Ok(())
}

fn point(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.number()?;
    parser.comma()?;
    parser.number()
}
