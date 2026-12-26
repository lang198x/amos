//! `For I=1 To 10 Step 2` and `Next I`. `Next` can leave out the variable.

use crate::commands::Command;
use crate::parser::{Parser, Skip, Type};
use crate::{Span, kinds};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    let start = parser.here();
    parser.start(kinds::FOR_LOOP);
    parser.bump();
    let variable = parser.here();
    let header = header(parser);
    if header.is_err() {
        parser.skip(false);
    }
    let result = parser.nested(|parser| {
        if parser.body(&start, Command::NEXT) {
            next(parser, header.is_ok().then_some(&variable));
        }
    });
    parser.finish();
    result
}

fn header(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.variable_of(Type::Number)?;
    if !parser.eat(Command::EQUALS) {
        return Err(parser.unexpected("an equals sign is missing"));
    }
    parser.number()?;
    parser.to()?;
    parser.number()?;
    if parser.eat(Command::STEP) {
        parser.number()?;
    }
    Ok(())
}

fn next(parser: &mut Parser<'_>, wanted: Option<&Span>) {
    parser.start(kinds::NEXT);
    parser.bump();
    if !parser.at_statement_end() {
        let found = parser.here();
        if parser.variable().is_err() {
            parser.skip(false);
        } else if wanted.is_some_and(|wanted| !parser.same_name(wanted, &found)) {
            parser.invalid(&found, "this is not the variable of its For");
        }
    }
    parser.finish();
}
