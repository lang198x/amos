//! `Do` and `Loop`, which go round until something leaves them.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    let start = parser.here();
    parser.start(kinds::DO_LOOP);
    parser.bump();
    let result = parser.nested(|parser| {
        if parser.body(&start, Command::LOOP) {
            parser.bump();
        }
    });
    parser.finish();
    result
}
