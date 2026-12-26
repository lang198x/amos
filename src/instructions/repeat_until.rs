//! `Repeat` and `Until`, with a condition at the end.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    let start = parser.here();
    parser.start(kinds::REPEAT_LOOP);
    parser.bump();
    let result = parser.nested(|parser| {
        if parser.body(&start, Command::UNTIL) {
            parser.start(kinds::UNTIL);
            parser.bump();
            if parser.expression().is_err() {
                parser.skip(false);
            }
            parser.finish();
        }
    });
    parser.finish();
    result
}
