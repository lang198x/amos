//! `Goto` and `Gosub`, to a label or to an expression that gives its name.

use lang198x_syntax::SyntaxKind;

use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>, kind: SyntaxKind) -> Result<(), Skip> {
    parser.start(kind);
    parser.bump();
    let result = parser.target();
    parser.finish();
    result
}
