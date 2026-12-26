//! `Restore`, with or without a label.

use crate::kinds;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.start(kinds::RESTORE);
    parser.bump();
    let result = if parser.at_statement_end() {
        Ok(())
    } else {
        parser.target()
    };
    parser.finish();
    result
}
