//! `If`. With `Then`, it ends with its line. Without, it ends at `End If`.

use crate::commands::Command;
use crate::kinds;
use crate::lexer::Kind;
use crate::parser::{Block, Parser, Skip};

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
    branch(parser, Block::Line);
    if parser.at(Command::ELSE) {
        parser.start(kinds::ELSE);
        parser.bump();
        parser.eat(Command::COLON);
        branch(parser, Block::Line);
        parser.finish();
    }
}

fn block(parser: &mut Parser<'_>, start: &crate::Span) {
    parser.separator();
    let mut open = parser.inside(Block::If);
    while open && parser.at(Command::ELSE_IF) {
        parser.start(kinds::ELSE_IF);
        parser.bump();
        parser.condition();
        parser.separator();
        open = parser.inside(Block::If);
        parser.finish();
    }
    if open && parser.at(Command::ELSE) {
        parser.start(kinds::ELSE);
        parser.bump();
        parser.eat(Command::COLON);
        open = branch(parser, Block::If);
        parser.finish();
        while open && (parser.at(Command::ELSE) || parser.at(Command::ELSE_IF)) {
            let name = parser.next_name();
            parser.unexpected(&format!("{name} cannot come after Else"));
            parser.skip_token();
            open = parser.inside(Block::If);
        }
    }
    if open && !parser.eat(Command::END_IF) {
        parser.invalid(start, "If without End If");
    }
}

/// Reads the statements after `Then` or `Else`, or the line number to go to.
/// Says whether the `If` still needs its end.
fn branch(parser: &mut Parser<'_>, block: Block) -> bool {
    if parser.peek() == Some(Kind::LabelReference) {
        parser.line_number();
        if block == Block::Line {
            return true;
        }
        parser.separator();
    }
    parser.inside(block)
}
