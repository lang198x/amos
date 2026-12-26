//! `Resume`, `Resume Next` and `Resume Label`. The first and the last can name a
//! label.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>, command: Command) -> Result<(), Skip> {
    parser.start(kinds::RESUME);
    parser.bump();
    let result = if command == Command::RESUME_NEXT || parser.at_statement_end() {
        Ok(())
    } else {
        parser.target()
    };
    parser.finish();
    result
}
