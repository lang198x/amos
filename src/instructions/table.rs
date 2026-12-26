//! Every command that AMOS's own table describes in full, such as `Ink 1,2`.

use crate::commands::Command;
use crate::kinds;
use crate::parser::{Parser, Skip};

pub(super) fn parse(parser: &mut Parser<'_>, command: Command) -> Result<(), Skip> {
    let name = parser.here();
    parser.start(kinds::COMMAND_STATEMENT);
    parser.bump();
    let given = if parser.at_statement_end() {
        Ok(Default::default())
    } else {
        parser.values(true)
    };
    parser.finish();
    let mut forms = parser.commands.forms(command);
    forms.retain(|form| form.is_instruction());
    parser.check_values(&forms, &given?, &name);
    Ok(())
}
