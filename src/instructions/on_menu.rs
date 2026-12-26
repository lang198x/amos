//! `On Menu Goto ONE,TWO`, and `On Menu On`, `On Menu Off` and `On Menu Del`.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>, command: Command) -> Result<(), Skip> {
    parser.start(kinds::ON_MENU);
    parser.bump();
    let result = if command == Command::ON_MENU {
        super::on::list(parser)
    } else {
        Ok(())
    };
    parser.finish();
    result
}
