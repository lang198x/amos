//! `On Break Proc NAME`. The earlier editions have the command but refuse it.

use crate::kinds;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    let start = parser.here();
    parser.only_professional(&start, "On Break Proc");
    parser.start(kinds::ON_BREAK);
    parser.bump();
    let result = parser.call();
    parser.finish();
    result
}
