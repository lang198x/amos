//! `Return` and `Pop`, which take nothing.

use lang198x_syntax::SyntaxKind;

use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>, kind: SyntaxKind) -> Result<(), Skip> {
    parser.start(kind);
    parser.bump();
    parser.finish();
    Ok(())
}
