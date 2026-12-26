//! The statements that the parser supports, one in each file.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip};

pub(crate) mod assignment;
mod cls;
mod end;
mod if_statement;
mod menu_text;
mod print;
mod wait_key;

/// Reads the statement that starts with `command`, which comes next.
pub(crate) fn parse(parser: &mut Parser<'_>, command: Command) -> Result<(), Skip> {
    match command {
        Command::IF => if_statement::parse(parser),
        Command::PRINT | Command::PRINT_TO_FILE => print::parse(parser, command),
        Command::MENU_TEXT => menu_text::parse(parser),
        Command::CLS => cls::parse(parser),
        Command::WAIT_KEY => wait_key::parse(parser),
        Command::END => end::parse(parser),
        _ if command.is_reserved_variable() => assignment::parse_reserved(parser),
        _ if !command.is_word() => Err(parser.unexpected("a statement cannot start here")),
        _ => {
            let name = parser.next_name();
            parser.unsupported(format!("{name} is not supported yet"));
            parser.start(kinds::UNSUPPORTED);
            parser.bump();
            parser.rest();
            parser.finish();
            Ok(())
        }
    }
}
