//! `Mid$(A$,2)="x"`, and `Left$` and `Right$`, which change part of a variable.

use crate::commands::Command;
use crate::lexer::Kind;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    if parser.second() == Some(Kind::Command(Command::LEFT_BRACKET))
        && parser.third() != Some(Kind::Name)
    {
        return Err(parser.unexpected("this can only change a variable"));
    }
    super::assignment::parse_reserved(parser)
}
