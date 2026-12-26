//! `Data 1,"two",3+4`. A value can be left out. It comes first on its line, or
//! after a label.

use crate::commands::Command;
use crate::kinds;
use crate::lexer::Kind;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    if !matches!(parser.before(), None | Some(Kind::Newline | Kind::Label)) {
        return Err(parser.unexpected("Data must come first on its line"));
    }
    parser.start(kinds::DATA);
    parser.bump();
    let result = parser.list(|parser| {
        if parser.at(Command::COMMA) || parser.at_statement_end() {
            Ok(())
        } else {
            parser.expression().map(|_| ())
        }
    });
    parser.finish();
    result
}
