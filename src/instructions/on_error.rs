//! `On Error Goto LABEL` and `On Error Proc NAME`. On its own, it turns off what
//! an earlier one set.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.start(kinds::ON_ERROR);
    parser.bump();
    let result = if parser.eat(Command::GOTO) {
        parser.target()
    } else if parser.at(Command::PROC) {
        parser.call()
    } else {
        Ok(())
    };
    parser.finish();
    result
}
