//! `Pop Proc[VALUE]`, which leaves a procedure before its end. Only AMOS
//! Professional lets it give back a value.

use crate::commands::Command;
use crate::kinds;
use crate::lexer::Kind;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    if !parser.in_procedure() {
        return Err(parser.unexpected("Pop Proc must be in a procedure"));
    }
    let start = parser.here();
    if parser.second() == Some(Kind::Command(Command::LEFT_SQUARE)) {
        parser.only_professional(&start, "a value after Pop Proc");
    }
    parser.start(kinds::POP_PROC);
    let result = super::procedure::value(parser);
    parser.finish();
    result
}
