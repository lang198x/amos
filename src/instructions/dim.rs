//! `Dim A(10),B$(2,2)`.

use crate::commands::Command;
use crate::kinds;
use crate::lexer::Kind;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.start(kinds::DIM);
    parser.bump();
    let result = parser.list(|parser| {
        if parser.peek() == Some(Kind::Name)
            && parser.second() == Some(Kind::Command(Command::LEFT_BRACKET))
        {
            parser.named(kinds::NAME, kinds::ARRAY_ITEM).map(|_| ())
        } else {
            Err(parser.unexpected("an array and its size are missing"))
        }
    });
    parser.finish();
    result
}
