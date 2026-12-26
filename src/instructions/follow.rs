//! `Follow`, and `Follow A,B$` with any list of values.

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
    if parser.at_statement_end() {
        return Ok(());
    }
    parser.list(|parser| parser.expression().map(|_| ()))
}
