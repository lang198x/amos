//! `Exit 2` and `Exit If A=1,2`, which leave one loop or more. How many can
//! only be a whole number, not an expression.

use crate::commands::Command;
use crate::kinds;
use crate::lexer::Kind;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>, command: Command) -> Result<(), Skip> {
    let start = parser.here();
    parser.start(kinds::EXIT);
    parser.bump();
    let count = if command == Command::EXIT_IF {
        parser.expression().and_then(|()| {
            if !parser.eat(Command::COMMA) {
                Ok(1)
            } else if parser.peek() == Some(Kind::Integer) {
                Ok(count(parser))
            } else {
                Err(parser.unexpected("the number of loops to leave is missing"))
            }
        })
    } else if parser.peek() == Some(Kind::Integer) {
        Ok(count(parser))
    } else {
        Ok(1)
    };
    parser.finish();
    let count = count?;
    if parser.loops().is_some_and(|loops| count > loops) {
        parser.invalid(&start, "there are not enough loops to leave");
    }
    Ok(())
}

fn count(parser: &mut Parser<'_>) -> usize {
    let count = parser.whole_number();
    parser.start(kinds::LITERAL);
    parser.bump();
    parser.finish();
    count
}
