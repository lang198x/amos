//! `Read A,B$(1)`.

use crate::kinds;
use crate::lexer::Kind;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    parser.start(kinds::READ);
    parser.bump();
    let result = parser.list(|parser| {
        if parser.peek() == Some(Kind::Name) {
            parser.named(kinds::NAME, kinds::ARRAY_ITEM)
        } else {
            Err(parser.unexpected("a variable is missing"))
        }
    });
    parser.finish();
    result
}
