//! `Swap A,B`, for two variables of one type.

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
    let (wanted, _) = parser.variable()?;
    parser.comma()?;
    parser.variable_of(wanted)
}
