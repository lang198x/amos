//! What the statements being read are inside, and where each part ends.
//!
//! AMOS pairs loops with each other, and `If` with `End If`, but it does not
//! look at the two together. It accepts a loop that ends inside an `If` that
//! starts in it. A tree cannot hold two blocks that cross, so the parser reports
//! that as unsupported, and does not call it wrong.

use super::Parser;
use crate::Span;
use crate::commands::Command;
use crate::kinds;
use crate::lexer::Kind;

/// Something that holds statements.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Block {
    /// A loop, by the command that ends it.
    Loop(Command),
    /// An `If` that its `End If` ends.
    If,
    /// An `If` with a `Then`, which ends with its line.
    Line,
    Procedure,
}

/// A block that is open.
#[derive(Debug, Clone, Copy)]
pub(super) struct Open {
    block: Block,
    /// Whether its end came inside another block that starts in it.
    ended: bool,
}

impl Parser<'_> {
    /// Reads the statements of a block, up to the token that ends it. Says
    /// whether the block still needs that token.
    pub(crate) fn inside(&mut self, block: Block) -> bool {
        self.open.push(Open {
            block,
            ended: false,
        });
        self.statements();
        self.open.pop().is_some_and(|open| !open.ended)
    }

    /// The blocks that are open in this procedure, from the inside out.
    fn around(&self) -> impl Iterator<Item = (usize, Block)> {
        let open = self.open.iter().enumerate().rev();
        let here = open.take_while(|(_, open)| open.block != Block::Procedure);
        here.filter(|(_, open)| !open.ended)
            .map(|(index, open)| (index, open.block))
    }

    /// Whether the block being read ended inside another.
    pub(super) fn has_ended(&self) -> bool {
        self.open.last().is_some_and(|open| open.ended)
    }

    /// Whether the end of this line ends an `If`.
    pub(crate) fn in_line(&self) -> bool {
        let mut blocks = self.around().map(|(_, block)| block);
        blocks.find(|block| !matches!(block, Block::Loop(_))) == Some(Block::Line)
    }

    pub(crate) fn in_procedure(&self) -> bool {
        self.open.iter().any(|open| open.block == Block::Procedure)
    }

    /// How many loops `Exit` can leave, or `None` if that is not certain.
    pub(crate) fn loops(&self) -> Option<usize> {
        let loops = self.around();
        let loops = loops.filter(|(_, block)| matches!(block, Block::Loop(_)));
        self.escaped.is_empty().then(|| loops.count())
    }

    /// Whether the next token ends a block that is open. If it is a token that
    /// ends blocks but this one ends nothing, reports it and takes it.
    pub(super) fn ends(&mut self, command: Command) -> bool {
        match command {
            Command::NEXT | Command::UNTIL | Command::WEND | Command::LOOP => {
                self.ends_loop(command)
            }
            Command::END_IF | Command::ELSE | Command::ELSE_IF => self.ends_if(command),
            _ => self.ends_procedure(),
        }
    }

    fn ends_loop(&mut self, command: Command) -> bool {
        let is_this = |(_, block): &(usize, Block)| *block == Block::Loop(command);
        let first = self
            .around()
            .find(|(_, block)| matches!(block, Block::Loop(_)));
        if let Some(found) = first.filter(is_this) {
            if self.around().next() == Some(found) {
                return true;
            }
            self.open[found.0].ended = true;
            self.crossed("this loop ends inside an If that starts in it");
            return false;
        }
        // A loop further out ends here, so the ones inside it have no end.
        if self.around().any(|found| is_this(&found)) {
            return true;
        }
        if let Some(index) = self.escaped.iter().rposition(|end| *end == command) {
            self.escaped.remove(index);
            self.crossed("this loop starts in an If that ends before it");
            return false;
        }
        let start = match command {
            Command::NEXT => "For",
            Command::UNTIL => "Repeat",
            Command::WEND => "While",
            _ => "Do",
        };
        self.stray(start);
        false
    }

    fn ends_if(&mut self, command: Command) -> bool {
        let found = self
            .around()
            .find(|(_, block)| matches!(block, Block::If | Block::Line));
        match found {
            None => {
                self.stray("If");
                false
            }
            Some((index, Block::If)) if self.around().next() != Some((index, Block::If)) => {
                if command == Command::END_IF {
                    self.open[index].ended = true;
                }
                self.crossed("this If has a loop in it that ends after it");
                false
            }
            Some(_) => true,
        }
    }

    fn ends_procedure(&mut self) -> bool {
        if !self.in_procedure() {
            self.stray("Procedure");
        } else if self.at_line_start() {
            return true;
        } else {
            self.unexpected("End Proc must come first on its line");
            self.skip(false);
        }
        false
    }

    /// Takes the end of a block that crosses another.
    fn crossed(&mut self, message: &str) {
        self.unsupported(message);
        self.start(kinds::UNSUPPORTED);
        self.bump();
        self.rest();
        self.finish();
        self.separator();
    }

    /// Takes the end of a block that never started.
    fn stray(&mut self, start: &str) {
        let name = self.next_name();
        self.unexpected(&format!("{name} without {start}"));
        self.start(lang198x_syntax::SyntaxKind::ERROR);
        self.bump();
        if name != "Else" {
            self.rest();
        }
        self.finish();
        self.eat(Command::COLON);
    }

    /// Reads the statements of a loop and says whether its end comes next. If it
    /// does not, reports that at `start`.
    pub(crate) fn body(&mut self, start: &Span, end: Command) -> bool {
        self.separator();
        if !self.inside(Block::Loop(end)) {
            return false;
        }
        if self.at(end) {
            return true;
        }
        if self.in_line() && self.peek().is_some() {
            // The Creator accepts this. Professional calls it a jump into a loop.
            self.not_supported(start, "this loop ends outside the If that it starts in");
            self.escaped.push(end);
        } else {
            let end = self.commands.name(end);
            let name = self.source[start.clone()].to_owned();
            self.invalid(start, &format!("{} without {end}", capital(&name)));
        }
        false
    }

    /// Whether nothing but spaces comes before the next token on its line.
    pub(crate) fn at_line_start(&self) -> bool {
        matches!(self.before(), None | Some(Kind::Newline))
    }

    /// The last token that is not a space.
    pub(crate) fn before(&self) -> Option<Kind> {
        let mut before = self.tokens[..self.next].iter().rev();
        let last = before.find(|token| token.kind != Kind::Space);
        last.map(|token| token.kind)
    }
}

fn capital(name: &str) -> String {
    let mut letters = name.chars();
    let first = letters.next().map(|letter| letter.to_ascii_uppercase());
    let rest = letters.map(|letter| letter.to_ascii_lowercase());
    first.into_iter().chain(rest).collect()
}
