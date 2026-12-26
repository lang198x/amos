//! The statements that the parser supports, one in each file, or one family.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip};

mod alone;
pub(crate) mod assignment;
mod cls;
mod data;
mod def_fn;
mod dim;
mod do_loop;
mod end;
mod error;
mod every;
mod exit;
mod for_next;
mod if_statement;
mod jump;
mod menu_text;
mod on;
mod on_break;
mod on_error;
mod on_menu;
mod pop_proc;
mod print;
mod procedure;
mod read;
mod repeat_until;
mod restore;
mod resume;
mod shared;
mod trap;
mod wait_key;
mod while_wend;

/// Reads the statement that starts with `command`, which comes next.
pub(crate) fn parse(parser: &mut Parser<'_>, command: Command) -> Result<(), Skip> {
    match command {
        Command::IF => if_statement::parse(parser),
        Command::PRINT | Command::PRINT_TO_FILE => print::parse(parser, command),
        Command::MENU_TEXT => menu_text::parse(parser),
        Command::CLS => cls::parse(parser),
        Command::WAIT_KEY => wait_key::parse(parser),
        Command::END => end::parse(parser),
        Command::FOR => for_next::parse(parser),
        Command::REPEAT => repeat_until::parse(parser),
        Command::WHILE => while_wend::parse(parser),
        Command::DO => do_loop::parse(parser),
        Command::EXIT | Command::EXIT_IF => exit::parse(parser, command),
        Command::GOTO => jump::parse(parser, kinds::GOTO),
        Command::GOSUB => jump::parse(parser, kinds::GOSUB),
        Command::RETURN => alone::parse(parser, kinds::RETURN),
        Command::POP => alone::parse(parser, kinds::POP),
        Command::ON => on::parse(parser),
        Command::ON_ERROR => on_error::parse(parser),
        Command::ON_BREAK_PROC => on_break::parse(parser),
        Command::ON_MENU | Command::ON_MENU_ON | Command::ON_MENU_OFF | Command::ON_MENU_DEL => {
            on_menu::parse(parser, command)
        }
        Command::EVERY | Command::EVERY_ON | Command::EVERY_OFF => every::parse(parser, command),
        Command::RESUME | Command::RESUME_NEXT | Command::RESUME_LABEL => {
            resume::parse(parser, command)
        }
        Command::ERROR => error::parse(parser),
        Command::TRAP => trap::parse(parser),
        Command::PROCEDURE => procedure::parse(parser),
        Command::PROC => parser.call(),
        Command::POP_PROC => pop_proc::parse(parser),
        Command::SHARED => shared::parse(parser, kinds::SHARED),
        Command::GLOBAL => shared::parse(parser, kinds::GLOBAL),
        Command::DIM => dim::parse(parser),
        Command::DATA => data::parse(parser),
        Command::READ => read::parse(parser),
        Command::RESTORE => restore::parse(parser),
        Command::DEF_FN => def_fn::parse(parser),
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
