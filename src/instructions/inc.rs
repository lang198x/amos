//! `Inc A` and `Dec A(1)`.

use crate::kinds;
use crate::parser::{Parser, Skip, Type};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.start(kinds::COMMAND_STATEMENT);
    parser.bump();
    let result = values(parser);
    parser.finish();
    result
}

fn values(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.variable_of(Type::Number)
}
