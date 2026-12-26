//! `Every 50 Gosub LABEL` and `Every 50 Proc NAME`, and `Every On` and
//! `Every Off`.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>, command: Command) -> Result<(), Skip> {
    parser.start(kinds::EVERY);
    parser.bump();
    let result = if command == Command::EVERY {
        parser.expression().and_then(|()| action(parser))
    } else {
        Ok(())
    };
    parser.finish();
    result
}

fn action(parser: &mut Parser<'_>) -> Result<(), Skip> {
    if parser.eat(Command::GOSUB) {
        parser.target()
    } else if parser.at(Command::PROC) {
        parser.call()
    } else {
        Err(parser.unexpected("Gosub or Proc is missing"))
    }
}
