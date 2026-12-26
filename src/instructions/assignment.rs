//! `A=1`, `A(1)=2` and `X Mouse=3`.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip, Type};

pub(crate) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.start(kinds::ASSIGNMENT);
    let result = parser
        .named(kinds::NAME, kinds::ARRAY_ITEM)
        .and_then(|found| value(parser, found));
    parser.finish();
    result
}

pub(super) fn parse_reserved(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.start(kinds::ASSIGNMENT);
    let result = parser.function().and_then(|found| value(parser, found));
    parser.finish();
    result
}

fn value(parser: &mut Parser<'_>, wanted: Type) -> Result<(), Skip> {
    if !parser.eat(Command::EQUALS) {
        return Err(parser.unexpected("an equals sign is missing"));
    }
    parser.of_type(wanted)
}
