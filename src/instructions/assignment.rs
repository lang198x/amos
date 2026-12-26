//! `A=1`, `A(1)=2` and `X Mouse=3`. A name with neither a bracket nor an equals
//! sign after it calls a procedure.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip};

pub(crate) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    if !parser.follows(Command::EQUALS) && !parser.follows(Command::LEFT_BRACKET) {
        parser.unsupported("procedure calls are not supported yet");
        parser.start(kinds::CALL);
        parser.bump();
        parser.rest();
        parser.finish();
        return Ok(());
    }
    parser.start(kinds::ASSIGNMENT);
    let result = parser
        .named(kinds::NAME, kinds::ARRAY_ITEM)
        .and_then(|()| value(parser));
    parser.finish();
    result
}

pub(super) fn parse_reserved(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.start(kinds::ASSIGNMENT);
    let result = parser.function().and_then(|()| value(parser));
    parser.finish();
    result
}

fn value(parser: &mut Parser<'_>) -> Result<(), Skip> {
    if !parser.eat(Command::EQUALS) {
        return Err(parser.unexpected("an equals sign is missing"));
    }
    parser.expression()
}
