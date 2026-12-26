//! `Read A,B$(1)`.

use crate::kinds;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.start(kinds::READ);
    parser.bump();
    let result = parser.list(|parser| parser.variable().map(|_| ()));
    parser.finish();
    result
}
