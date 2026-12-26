//! `Procedure NAME[A,B$]` and `End Proc[VALUE]`. Each starts a line. AMOS does
//! not let one procedure hold another.

use crate::commands::Command;
use crate::kinds;
use crate::lexer::Kind;
use crate::parser::{Block, Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    if parser.in_procedure() {
        return Err(parser.unexpected("a procedure cannot start inside another"));
    }
    if !parser.at_line_start() {
        return Err(parser.unexpected("Procedure must come first on its line"));
    }
    let start = parser.here();
    parser.start(kinds::PROCEDURE);
    parser.bump();
    if header(parser).is_err() {
        parser.skip_line();
    }
    let result = parser.nested(|parser| {
        parser.with_own_labels(|parser| {
            parser.inside(Block::Procedure);
            if parser.at(Command::END_PROC) {
                end(parser);
            } else {
                parser.invalid(&start, "Procedure without End Proc");
            }
        });
    });
    parser.finish();
    result
}

fn header(parser: &mut Parser<'_>) -> Result<(), Skip> {
    if parser.peek() != Some(Kind::Name) {
        return Err(parser.unexpected("the name of the procedure is missing"));
    }
    let name = parser.here();
    parser.bump();
    let mut types = Vec::new();
    let mut parameters = Ok(());
    if parser.at(Command::LEFT_SQUARE) {
        parser.start(kinds::PARAMETERS);
        parser.bump();
        parameters = parser
            .list(|parser| {
                types.push(parser.parameter()?);
                Ok(())
            })
            .and_then(|()| parser.close_square());
        parser.finish();
    }
    parser.define_procedure(&name, parameters.is_ok().then_some(types));
    parameters?;
    alone(parser, "Procedure must be alone on its line")
}

fn end(parser: &mut Parser<'_>) {
    parser.start(kinds::END_PROC);
    let result = value(parser);
    parser.finish();
    if result.is_err() {
        parser.skip_line();
    } else if !matches!(parser.peek(), None | Some(Kind::Newline)) {
        // AMOS Professional does not read the rest of the line. The earlier
        // editions refuse it.
        let rest = parser.here();
        parser.only_professional(&rest, "more on the line after End Proc");
        parser.unsupported("End Proc is not alone on its line");
        parser.skip_line();
    }
}

/// Reads `End Proc` or `Pop Proc`, and the value it gives back, if any.
pub(super) fn value(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.bump();
    if !parser.eat(Command::LEFT_SQUARE) {
        return Ok(());
    }
    parser.expression()?;
    parser.close_square()
}

/// Refuses anything else on the line.
pub(super) fn alone(parser: &mut Parser<'_>, message: &str) -> Result<(), Skip> {
    match parser.peek() {
        None | Some(Kind::Newline) => Ok(()),
        _ => Err(parser.unexpected(message)),
    }
}
