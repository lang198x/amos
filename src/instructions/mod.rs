//! The statements that the parser supports, one in each file, or one family.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip};

mod add;
mod alone;
pub(crate) mod assignment;
mod call;
mod channel;
mod data;
mod def_fn;
mod dim;
mod do_loop;
mod end;
mod error;
mod every;
mod exit;
mod fade;
mod field;
mod follow;
mod for_next;
mod if_statement;
mod inc;
mod input;
mod jump;
mod menu;
mod menu_text;
mod on;
mod on_break;
mod on_error;
mod on_menu;
mod palette;
mod part_of_text;
mod polyline;
mod pop_proc;
mod print;
mod procedure;
mod read;
mod repeat_until;
mod restore;
mod resume;
mod set_buffer;
mod shared;
mod sort;
mod swap;
mod table;
mod trap;
mod while_wend;

/// Reads the statement that starts with `command`, which comes next.
pub(crate) fn parse(parser: &mut Parser<'_>, command: Command) -> Result<(), Skip> {
    match command {
        Command::IF => if_statement::parse(parser),
        Command::PRINT | Command::PRINT_TO_FILE | Command::LPRINT => print::parse(parser, command),
        Command::MENU_TEXT => menu_text::parse(parser),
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
        Command::INC | Command::DEC => inc::parse(parser),
        Command::ADD => add::parse(parser),
        Command::SWAP => swap::parse(parser),
        Command::SORT => sort::parse(parser),
        Command::MID_TEXT | Command::LEFT_TEXT | Command::RIGHT_TEXT => part_of_text::parse(parser),
        Command::INPUT
        | Command::LINE_INPUT
        | Command::INPUT_FROM_FILE
        | Command::LINE_INPUT_FROM_FILE => input::parse(parser, command),
        Command::PALETTE | Command::DEFAULT_PALETTE => palette::parse(parser),
        Command::FADE => fade::parse(parser),
        Command::FOLLOW => follow::parse(parser),
        Command::CALL => call::parse(parser),
        Command::POLYLINE | Command::POLYGON => polyline::parse(parser),
        Command::FIELD => field::parse(parser),
        Command::CHANNEL => channel::parse(parser),
        Command::SET_BUFFER | Command::SET_STACK => set_buffer::parse(parser),
        Command::MENU_DEL
        | Command::SET_MENU
        | Command::MENU_KEY
        | Command::MENU_BAR
        | Command::MENU_LINE
        | Command::MENU_TLINE
        | Command::MENU_MOVABLE
        | Command::MENU_STATIC
        | Command::MENU_ITEM_MOVABLE
        | Command::MENU_ITEM_STATIC
        | Command::MENU_ACTIVE
        | Command::MENU_INACTIVE
        | Command::MENU_SEPARATE
        | Command::MENU_LINK
        | Command::MENU_CALLED
        | Command::MENU_ONCE => menu::parse(parser, command),
        _ if command.is_reserved_variable() => assignment::parse_reserved(parser),
        _ if !command.is_word() => Err(parser.unexpected("a statement cannot start here")),
        // The other program can define names and leave blocks open, so nothing
        // is certain without it.
        _ if command != Command::INCLUDE && parser.commands.is_instruction(command) => {
            table::parse(parser, command)
        }
        _ if parser.commands.gives_value(command) => {
            let message = format!("{} cannot start a statement", parser.next_name());
            Err(parser.unexpected(&message))
        }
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
