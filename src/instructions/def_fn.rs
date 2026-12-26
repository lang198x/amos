//! `Def Fn AREA(W,H)=W*H`. It must be alone on its line.

use crate::commands::Command;
use crate::kinds;
use crate::lexer::Kind;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    let message = "Def Fn must be alone on its line";
    if !parser.at_line_start() {
        return Err(parser.unexpected(message));
    }
    parser.start(kinds::DEF_FN);
    parser.bump();
    let result = definition(parser).and_then(|()| super::procedure::alone(parser, message));
    parser.finish();
    result
}

fn definition(parser: &mut Parser<'_>) -> Result<(), Skip> {
    if parser.peek() != Some(Kind::Name) {
        return Err(parser.unexpected("the name of the function is missing"));
    }
    let wanted = parser.type_of_name();
    parser.bump();
    if parser.at(Command::LEFT_BRACKET) {
        parser.start(kinds::PARAMETERS);
        parser.bump();
        let result = parser
            .list(|parser| parser.parameter().map(|_| ()))
            .and_then(|()| parser.close());
        parser.finish();
        result?;
    }
    if !parser.eat(Command::EQUALS) {
        return Err(parser.unexpected("an equals sign is missing"));
    }
    parser.of_type(wanted)
}
