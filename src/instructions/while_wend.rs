//! `While` and `Wend`, with a condition at the start.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    let start = parser.here();
    parser.start(kinds::WHILE_LOOP);
    parser.bump();
    if parser.expression().is_err() {
        parser.skip(false);
    }
    let result = parser.nested(|parser| {
        if parser.body(&start, Command::WEND) {
            parser.bump();
        }
    });
    parser.finish();
    result
}
