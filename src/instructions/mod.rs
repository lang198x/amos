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

/// Reads a statement that starts with a command.
type Reader = fn(&mut Parser<'_>, Command) -> Result<(), Skip>;

/// The reader of a command that AMOS's table does not describe in full.
pub(crate) fn special(command: Command) -> Option<Reader> {
    let reader: Reader = match command {
        Command::IF => |parser, _| if_statement::parse(parser),
        Command::PRINT | Command::PRINT_TO_FILE | Command::LPRINT => print::parse,
        Command::MENU_TEXT => |parser, _| menu_text::parse(parser),
        Command::END => |parser, _| end::parse(parser),
        Command::FOR => |parser, _| for_next::parse(parser),
        Command::REPEAT => |parser, _| repeat_until::parse(parser),
        Command::WHILE => |parser, _| while_wend::parse(parser),
        Command::DO => |parser, _| do_loop::parse(parser),
        Command::EXIT | Command::EXIT_IF => exit::parse,
        Command::GOTO => |parser, _| jump::parse(parser, kinds::GOTO),
        Command::GOSUB => |parser, _| jump::parse(parser, kinds::GOSUB),
        Command::RETURN => |parser, _| alone::parse(parser, kinds::RETURN),
        Command::POP => |parser, _| alone::parse(parser, kinds::POP),
        Command::ON => |parser, _| on::parse(parser),
        Command::ON_ERROR => |parser, _| on_error::parse(parser),
        Command::ON_BREAK_PROC => |parser, _| on_break::parse(parser),
        Command::ON_MENU | Command::ON_MENU_ON | Command::ON_MENU_OFF | Command::ON_MENU_DEL => {
            on_menu::parse
        }
        Command::EVERY | Command::EVERY_ON | Command::EVERY_OFF => every::parse,
        Command::RESUME | Command::RESUME_NEXT | Command::RESUME_LABEL => resume::parse,
        Command::ERROR => |parser, _| error::parse(parser),
        Command::TRAP => |parser, _| trap::parse(parser),
        Command::PROCEDURE => |parser, _| procedure::parse(parser),
        Command::PROC => |parser, _| parser.call(),
        Command::POP_PROC => |parser, _| pop_proc::parse(parser),
        Command::SHARED => |parser, _| shared::parse(parser, kinds::SHARED),
        Command::GLOBAL => |parser, _| shared::parse(parser, kinds::GLOBAL),
        Command::DIM => |parser, _| dim::parse(parser),
        Command::DATA => |parser, _| data::parse(parser),
        Command::READ => |parser, _| read::parse(parser),
        Command::RESTORE => |parser, _| restore::parse(parser),
        Command::DEF_FN => |parser, _| def_fn::parse(parser),
        Command::INC | Command::DEC => |parser, _| inc::parse(parser),
        Command::ADD => |parser, _| add::parse(parser),
        Command::SWAP => |parser, _| swap::parse(parser),
        Command::SORT => |parser, _| sort::parse(parser),
        Command::MID_TEXT | Command::LEFT_TEXT | Command::RIGHT_TEXT => {
            |parser, _| part_of_text::parse(parser)
        }
        Command::INPUT
        | Command::LINE_INPUT
        | Command::INPUT_FROM_FILE
        | Command::LINE_INPUT_FROM_FILE => input::parse,
        Command::PALETTE | Command::DEFAULT_PALETTE => |parser, _| palette::parse(parser),
        Command::FADE => |parser, _| fade::parse(parser),
        Command::FOLLOW => |parser, _| follow::parse(parser),
        Command::CALL => |parser, _| call::parse(parser),
        Command::POLYLINE | Command::POLYGON => |parser, _| polyline::parse(parser),
        Command::FIELD => |parser, _| field::parse(parser),
        Command::CHANNEL => |parser, _| channel::parse(parser),
        Command::SET_BUFFER | Command::SET_STACK => |parser, _| set_buffer::parse(parser),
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
        | Command::MENU_ONCE => menu::parse,
        _ => return None,
    };
    Some(reader)
}

/// Reads the statement that starts with `command`, which comes next.
pub(crate) fn parse(parser: &mut Parser<'_>, command: Command) -> Result<(), Skip> {
    if let Some(read) = special(command) {
        return read(parser, command);
    }
    match command {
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
