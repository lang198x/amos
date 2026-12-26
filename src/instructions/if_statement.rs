//! `If`. With `Then`, it ends with its line. Without, it ends at `End If`.

use crate::commands::Command;
use crate::kinds;
use crate::lexer::Kind;
use crate::parser::{Parser, Skip, Within};

pub(super) fn parse(parser: &mut Parser<'_>) -> Result<(), Skip> {
    let place = parser.here();
    let start = parser.checkpoint();
    parser.bump();
    parser.condition();
    let is_line = parser.at(Command::THEN);
    let kind = if is_line {
        kinds::IF_LINE
    } else {
        kinds::IF_BLOCK
    };
    parser.start_at(start, kind);
    let result = parser.nested(|parser| {
        if is_line {
            line(parser);
        } else {
            block(parser, &place);
        }
    });
    parser.finish();
    result
}

fn line(parser: &mut Parser<'_>) {
    parser.bump();
    branch(parser, Within::Line);
    if parser.at(Command::ELSE) {
        parser.start(kinds::ELSE);
        parser.bump();
        parser.eat(Command::COLON);
        branch(parser, Within::Line);
        parser.finish();
    }
}

fn block(parser: &mut Parser<'_>, start: &crate::Span) {
    parser.separator();
    parser.statements(Within::Block);
    while parser.at(Command::ELSE_IF) {
        parser.start(kinds::ELSE_IF);
        parser.bump();
        parser.condition();
        parser.separator();
        parser.statements(Within::Block);
        parser.finish();
    }
    if parser.at(Command::ELSE) {
        parser.start(kinds::ELSE);
        parser.bump();
        parser.eat(Command::COLON);
        branch(parser, Within::Block);
        parser.finish();
    }
    if parser.eat(Command::END_IF) {
        return;
    }
    if parser.peek().is_none() {
        parser.invalid(start, "If without End If");
    } else {
        let name = parser.next_name();
        parser.unexpected(&format!("{name} cannot come after Else"));
        parser.skip_token();
        parser.statements(Within::Block);
        parser.eat(Command::END_IF);
    }
}

/// Reads the statements after `Then` or `Else`, or the line number to go to.
fn branch(parser: &mut Parser<'_>, within: Within) {
    if parser.peek() == Some(Kind::LabelReference) {
        parser.unsupported("labels are not supported yet");
        parser.bump();
        if within == Within::Line {
            return;
        }
        parser.separator();
    }
    parser.statements(within);
}
