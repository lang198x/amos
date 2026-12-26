//! `Cls`, with or without a colour. The form that clears part of a screen is
//! not supported yet.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.start(kinds::CLS);
    parser.bump();
    let result = if parser.at_statement_end() {
        Ok(())
    } else {
        parser.expression().and_then(|()| {
            if parser.at(Command::COMMA) {
                Err(parser.unsupported("Cls for part of a screen is not supported yet"))
            } else {
                Ok(())
            }
        })
    };
    parser.finish();
    result
}
