//! Building a syntax tree from tokens.
//!
//! The rules follow AMOS Professional's own checker, `+Verif.s`, in the
//! publisher's released source:
//!
//! - A statement ends at a colon, at the end of its line or before `Else`.
//! - A colon with no statement before it is an error.
//! - A label needs no colon of its own before the next statement.
//!
//! Where a statement does not fit, the parser records a diagnostic, puts what it
//! could not read in an `ERROR` node, and goes on after it.

use lang198x_syntax::{
    Checkpoint, Diagnostic, DiagnosticKind, Parse, SyntaxKind, TextRange, TextSize, TreeBuilder,
};

use crate::commands::{Command, Commands};
use crate::lexer::{self, Kind, Token, Word};
use crate::{ParseError, Span, instructions, kinds};

mod expression;
mod names;
mod structure;
mod values;

use names::{Labels, Procedures};
pub(crate) use structure::Block;
use structure::Open;
pub(crate) use values::Type;

/// How deeply expressions and `If` blocks can nest. The limit keeps the parser
/// well inside a thread's stack.
const MAX_DEPTH: usize = 128;

/// Something did not fit, and has a diagnostic. The caller skips the rest.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Skip;

pub(crate) struct Parser<'a> {
    source: &'a str,
    pub(crate) commands: Commands,
    tokens: Vec<Token>,
    /// The next token to go into the tree.
    next: usize,
    tree: TreeBuilder<'a>,
    diagnostics: Vec<Diagnostic>,
    depth: usize,
    /// The blocks that are open, from the outside in.
    open: Vec<Open>,
    /// The commands that end loops which started in an `If` with a `Then`, and
    /// did not end in it.
    escaped: Vec<Command>,
    labels: Labels,
    procedures: Procedures,
    /// Whether the program takes lines from other files, which can hold labels
    /// and procedures too.
    includes: bool,
}

pub(crate) fn parse(source: &str, commands: Commands, words: &[Word]) -> Result<Parse, ParseError> {
    let tokens = lexer::lex(source, &commands, words);
    let includes = tokens
        .iter()
        .any(|token| token.kind == Kind::Command(Command::INCLUDE));
    let mut parser = Parser {
        source,
        commands,
        tokens,
        next: 0,
        tree: TreeBuilder::new(source),
        diagnostics: Vec::new(),
        depth: 0,
        open: Vec::new(),
        escaped: Vec::new(),
        labels: Labels::default(),
        procedures: Procedures::default(),
        includes,
    };
    parser.characters();
    parser.tree.start_node(kinds::SOURCE_FILE);
    parser.statements();
    parser.find_labels();
    parser.find_procedures();
    parser.spaces();
    parser.tree.finish_node();
    let tree = parser.tree.finish().map_err(ParseError::Build)?;
    parser
        .diagnostics
        .sort_by_key(|found| found.range().start());
    Parse::new(tree, parser.diagnostics).map_err(ParseError::Diagnostic)
}

impl Parser<'_> {
    /// Reports what is wrong with single tokens, wherever they are.
    fn characters(&mut self) {
        for (at, ch) in self.source.char_indices() {
            if ch.is_control() && !matches!(ch, '\t' | '\r' | '\n') {
                let message = "control character in plain-text listing; native files require a format decoder";
                self.report(DiagnosticKind::Invalid, &(at..at + ch.len_utf8()), message);
            }
        }
        for index in 0..self.tokens.len() {
            let Token { kind, span } = self.tokens[index].clone();
            match kind {
                Kind::OpenText => {
                    self.report(
                        DiagnosticKind::Invalid,
                        &span,
                        "unterminated string literal",
                    );
                }
                Kind::TooLarge => self.report(
                    DiagnosticKind::Unsupported,
                    &span,
                    "AMOS cannot hold a whole number this large",
                ),
                Kind::Stray => self.report(
                    DiagnosticKind::Unsupported,
                    &span,
                    "AMOS leaves out this character",
                ),
                _ => {}
            }
        }
    }

    fn report(&mut self, kind: DiagnosticKind, span: &Span, message: impl Into<String>) {
        // The tree refuses a source that is too long for these to fit.
        let size = |at| TextSize::new(u32::try_from(at).unwrap_or(u32::MAX));
        let start = size(span.start);
        let range = TextRange::new(start, size(span.end)).unwrap_or(TextRange::empty(start));
        self.diagnostics.push(Diagnostic::new(kind, range, message));
    }

    /// The place of the next token that is not a space.
    fn ahead(&self) -> usize {
        let spaces = self.tokens[self.next..].iter();
        self.next + spaces.take_while(|token| token.kind == Kind::Space).count()
    }

    /// The next token that is not a space.
    pub(crate) fn peek(&self) -> Option<Kind> {
        self.tokens.get(self.ahead()).map(|token| token.kind)
    }

    pub(crate) fn at(&self, command: Command) -> bool {
        self.peek() == Some(Kind::Command(command))
    }

    /// The token after the next one, leaving out spaces.
    pub(crate) fn second(&self) -> Option<Kind> {
        let mut after = self.tokens[self.ahead()..].iter().skip(1);
        let second = after.find(|token| token.kind != Kind::Space);
        second.map(|token| token.kind)
    }

    /// Where the next token is. At the end, where the source ends.
    pub(crate) fn here(&self) -> Span {
        let end = self.source.len();
        let token = self.tokens.get(self.ahead());
        token.map_or(end..end, |token| token.span.clone())
    }

    fn one(&mut self) {
        if let Some(token) = self.tokens.get(self.next) {
            // A length that does not fit makes the builder refuse the source.
            let len = u32::try_from(token.span.len()).unwrap_or(u32::MAX);
            self.tree.token(token.kind.syntax(), TextSize::new(len));
            self.next += 1;
        }
    }

    fn spaces(&mut self) {
        for _ in self.next..self.ahead() {
            self.one();
        }
    }

    /// Puts the next token in the tree.
    pub(crate) fn bump(&mut self) {
        self.spaces();
        self.one();
    }

    /// Takes the next token if it is this command.
    pub(crate) fn eat(&mut self, command: Command) -> bool {
        let found = self.at(command);
        if found {
            self.bump();
        }
        found
    }

    pub(crate) fn start(&mut self, kind: SyntaxKind) {
        self.spaces();
        self.tree.start_node(kind);
    }

    pub(crate) fn finish(&mut self) {
        self.tree.finish_node();
    }

    pub(crate) fn start_at(&mut self, place: Checkpoint, kind: SyntaxKind) {
        self.tree.start_node_at(place, kind);
    }

    pub(crate) fn checkpoint(&mut self) -> Checkpoint {
        self.spaces();
        self.tree.checkpoint()
    }

    /// Whether nothing more of the statement is left.
    pub(crate) fn at_statement_end(&self) -> bool {
        matches!(
            self.peek(),
            None | Some(
                Kind::Newline | Kind::Command(Command::COLON | Command::ELSE | Command::ELSE_IF)
            )
        )
    }

    /// Reports that the next token does not fit. If AMOS would not have kept
    /// it, the parser cannot say what the program means, so it is not called
    /// wrong.
    pub(crate) fn unexpected(&mut self, message: &str) -> Skip {
        let span = self.here();
        match self.peek() {
            // These have a diagnostic already.
            Some(Kind::Stray | Kind::Control | Kind::OpenText | Kind::TooLarge) => {}
            _ => self.report(DiagnosticKind::Invalid, &span, message),
        }
        Skip
    }

    /// Reports that the program breaks one of AMOS's rules at `span`.
    pub(crate) fn invalid(&mut self, span: &Span, message: &str) {
        self.report(DiagnosticKind::Invalid, span, message);
    }

    /// Reports that the parser cannot read what is at `span`.
    fn not_supported(&mut self, span: &Span, message: &str) {
        self.report(DiagnosticKind::Unsupported, span, message);
    }

    /// Reports a form at `span` that the earlier editions refuse, unless this
    /// is AMOS Professional.
    pub(crate) fn only_professional(&mut self, span: &Span, form: &str) {
        if !self.commands.are_professional() {
            self.invalid(span, &format!("only AMOS Professional accepts {form}"));
        }
    }

    /// The token after the one that [`Self::second`] gives.
    pub(crate) fn third(&self) -> Option<Kind> {
        let after = self.tokens[self.ahead()..].iter().skip(1);
        let mut after = after.filter(|token| token.kind != Kind::Space).skip(1);
        after.next().map(|token| token.kind)
    }

    /// The end of the last token that was read.
    fn last_end(&self) -> usize {
        self.next
            .checked_sub(1)
            .map_or(0, |last| self.tokens[last].span.end)
    }

    /// Reports the next token as the start of something not supported yet.
    pub(crate) fn unsupported(&mut self, message: impl Into<String>) -> Skip {
        let span = self.here();
        self.report(DiagnosticKind::Unsupported, &span, message);
        Skip
    }

    /// Runs `inside` one level deeper, unless that is too deep.
    fn deeper<T>(&mut self, inside: impl FnOnce(&mut Self) -> Result<T, Skip>) -> Result<T, Skip> {
        if self.depth == MAX_DEPTH {
            return Err(self.unsupported("this is nested too deeply"));
        }
        self.depth += 1;
        let result = inside(self);
        self.depth -= 1;
        result
    }

    /// Puts the rest of the statement in an `ERROR` node. Stops early at `Then`
    /// if `then` is set.
    pub(crate) fn skip(&mut self, then: bool) {
        let stop = |parser: &Self| parser.at_statement_end() || then && parser.at(Command::THEN);
        if stop(self) {
            return;
        }
        self.start(SyntaxKind::ERROR);
        while !stop(self) {
            self.bump();
        }
        self.finish();
    }

    /// Puts the rest of the line in an `ERROR` node.
    pub(crate) fn skip_line(&mut self) {
        if !matches!(self.peek(), None | Some(Kind::Newline)) {
            self.start(SyntaxKind::ERROR);
            while !matches!(self.peek(), None | Some(Kind::Newline)) {
                self.bump();
            }
            self.finish();
        }
    }

    /// Puts the next token in an `ERROR` node.
    pub(crate) fn skip_token(&mut self) {
        self.start(SyntaxKind::ERROR);
        self.bump();
        self.finish();
    }

    /// Puts the rest of the statement in the open node, as it is.
    pub(crate) fn rest(&mut self) {
        while !self.at_statement_end() {
            self.bump();
        }
    }

    /// Reads statements up to the end of the block that they are in, and leaves
    /// the token that ends it.
    fn statements(&mut self) {
        while let Some(kind) = self.peek() {
            if self.has_ended() {
                return;
            }
            match kind {
                Kind::Newline if self.in_line() => return,
                Kind::Newline | Kind::Comment => self.bump(),
                Kind::Command(Command::COLON) => {
                    self.unsupported("empty colon statement is not qualified");
                    self.bump();
                }
                Kind::Label => self.label(),
                Kind::Command(command) if command.ends_block() => {
                    if self.ends(command) {
                        return;
                    }
                }
                _ => {
                    self.statement(kind);
                    self.separator();
                }
            }
        }
    }

    /// Reads one statement, which starts with `kind`.
    pub(crate) fn statement(&mut self, kind: Kind) {
        let result = match kind {
            Kind::Command(command) if command.priority().is_none() => {
                instructions::parse(self, command)
            }
            Kind::Name => match self.second() {
                Some(Kind::Command(Command::EQUALS | Command::LEFT_BRACKET)) => {
                    instructions::assignment::parse(self)
                }
                _ => self.call(),
            },
            _ => {
                self.unexpected("a statement cannot start here");
                Err(Skip)
            }
        };
        if result.is_err() {
            self.skip(false);
        }
    }

    /// Takes the colon after a statement, if there is one. Anything else that
    /// is not the end of the statement is an error.
    pub(crate) fn separator(&mut self) {
        // The colon or the line before the end of a block can belong to another
        // block inside it, which has no end of its own.
        if matches!(self.peek(), Some(Kind::Command(command)) if command.ends_block())
            && self.is_after_separator()
        {
            return;
        }
        if !self.at_statement_end() {
            self.unexpected("a colon or a new line is missing before this");
            self.skip(false);
        }
        self.eat(Command::COLON);
    }

    fn is_after_separator(&self) -> bool {
        matches!(
            self.before(),
            Some(Kind::Newline | Kind::Command(Command::COLON | Command::THEN))
        )
    }

    /// The name of the command that comes next.
    pub(crate) fn next_name(&self) -> String {
        match self.peek() {
            Some(Kind::Command(command)) => self.commands.name(command),
            _ => String::new(),
        }
    }

    /// Reads a condition. What does not fit goes in an `ERROR` node, up to
    /// `Then` or the end of the statement.
    pub(crate) fn condition(&mut self) {
        let mut read = self.truth();
        if read.is_ok() && !self.at_statement_end() && !self.at(Command::THEN) {
            read = Err(self.unexpected("this is not part of the condition"));
        }
        if read.is_err() {
            self.skip(true);
        }
    }

    /// Reads the value that decides an `If` or an `Exit If`. Only AMOS
    /// Professional refuses a string.
    pub(crate) fn truth(&mut self) -> Result<(), Skip> {
        if self.commands.are_professional() {
            self.number()
        } else {
            self.expression().map(|_| ())
        }
    }

    pub(crate) fn nested(&mut self, inside: impl FnOnce(&mut Self)) -> Result<(), Skip> {
        self.deeper(|parser| {
            inside(parser);
            Ok(())
        })
    }
}
