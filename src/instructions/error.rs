//! `Error 20`, which causes an error.

use crate::kinds;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.start(kinds::RAISE_ERROR);
    parser.bump();
    let result = parser.expression();
    parser.finish();
    result
}
