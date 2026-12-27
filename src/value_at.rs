//! Which value of which command a place in the text is in.
//!
//! This reads the words of one line, and not the tree. A line that is only half
//! typed often has no node for the value that comes next.

use crate::commands::{Command, Commands};
use crate::lexer::{self, Kind};
use crate::vocabulary::{CommandInfo, Separator, Signature, Usage, statement, value};
use crate::{Edition, Span};

/// A place among the values of a command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueAt {
    command: CommandInfo,
    name: Span,
    is_statement: bool,
    index: usize,
    signature: Option<usize>,
}

impl ValueAt {
    /// The command, or the function, whose value it is.
    #[must_use]
    pub const fn command(&self) -> &CommandInfo {
        &self.command
    }

    /// Where the command's name is, in bytes.
    #[must_use]
    pub fn name(&self) -> Span {
        self.name.clone()
    }

    /// Whether the command starts a statement here. Some names can also be a
    /// function, with other values.
    #[must_use]
    pub const fn is_statement(&self) -> bool {
        self.is_statement
    }

    /// Which value it is, from 0. A value that is left out still counts.
    #[must_use]
    pub const fn index(&self) -> usize {
        self.index
    }

    /// The command's signatures for this use, in AMOS's order.
    #[must_use]
    pub fn signatures(&self) -> &[Signature] {
        let usage = if self.is_statement {
            self.command.statement()
        } else {
            self.command.value()
        };
        usage.signatures()
    }

    /// Which signature fits the commas and `To` that are there so far.
    ///
    /// It is the one with the same number of values, or else the first that
    /// could still fit if more were typed. It does not look at their types.
    #[must_use]
    pub const fn signature(&self) -> Option<usize> {
        self.signature
    }
}

/// Finds the innermost command or function that has a value at `offset`.
///
/// `offset` is a byte in `source`. A command's values start after its name, and
/// a function's after its opening bracket. The rest of the line can be missing,
/// or wrong. Returns `None` in a comment, on the name of a command, or anywhere
/// else that is not among the values of one.
///
/// ```
/// use lang198x_amos::{Edition, value_at};
///
/// let source = "Ink 1,Rnd(";
/// let found = value_at(source, Edition::AmosPro, source.len()).expect("in Rnd");
/// assert_eq!((found.command().name(), found.index()), ("Rnd", 0));
///
/// let found = value_at(source, Edition::AmosPro, 6).expect("in Ink");
/// assert_eq!((found.command().name(), found.index()), ("Ink", 1));
/// ```
#[must_use]
pub fn value_at(source: &str, edition: Edition, offset: usize) -> Option<ValueAt> {
    let is_newline = |byte: &u8| matches!(byte, b'\n' | b'\r');
    let bytes = source.as_bytes();
    let start = bytes.get(..offset)?.iter().rposition(is_newline);
    let start = start.map_or(0, |at| at + 1);
    let end = bytes[start..].iter().position(is_newline);
    let line = source.get(start..end.map_or(source.len(), |len| start + len))?;
    let at = offset - start;

    let commands = Commands::new(edition);
    let calls = Calls::read(line, &commands).found;
    // A call comes after the one that it is in.
    let mut inside = calls.iter().rev().filter(|call| call.holds(at));
    let (call, command) = inside.find_map(|call| Some((call, call.command?)))?;
    let index = call.separators.iter().filter(|(_, end)| *end <= at).count();
    let mut found = ValueAt {
        command: CommandInfo::new(&commands, command),
        name: call.name.start + start..call.name.end + start,
        is_statement: call.is_statement,
        index,
        signature: None,
    };
    found.signature = call.fit(found.signatures(), index);
    Some(found)
}

/// A command with values, or a pair of brackets.
struct Call {
    /// Brackets that only group values, or that belong to an array or a
    /// procedure, have none.
    command: Option<Command>,
    is_statement: bool,
    name: Span,
    /// Where its values can be.
    values: Span,
    is_empty: bool,
    /// What comes between its values, and where each one ends. Anything that
    /// no signature has, such as a semicolon, is `None`.
    separators: Vec<(Option<Separator>, usize)>,
}

impl Call {
    fn holds(&self, at: usize) -> bool {
        // Straight after its name, a command could still become a longer one.
        let is_after = at > self.values.start || !self.is_statement && at == self.values.start;
        is_after && at <= self.values.end
    }

    fn fit(&self, signatures: &[Signature], index: usize) -> Option<usize> {
        let same = |signature: &Signature, count: usize| {
            let given = self.separators[..count].iter().map(|(found, _)| *found);
            signature.values().len() > count
                && given.eq(signature.separators()[..count].iter().copied().map(Some))
        };
        let all = self.separators.len();
        let find = |fits: &dyn Fn(&Signature) -> bool| signatures.iter().position(fits);
        let whole = find(&|signature| signature.values().len() == all + 1 && same(signature, all));
        whole
            .filter(|_| all > 0 || !self.is_empty)
            .or_else(|| find(&|signature| same(signature, index)))
            .or_else(|| {
                let has_none = find(&|signature| signature.values().is_empty());
                has_none.filter(|_| all == 0 && self.is_empty)
            })
    }
}

/// The calls of one line, in order of where they start.
#[derive(Default)]
struct Calls {
    found: Vec<Call>,
    /// The calls that have not ended yet, from the outside in.
    open: Vec<usize>,
}

impl Calls {
    fn read(line: &str, commands: &Commands) -> Self {
        let mut calls = Self::default();
        let tokens = lexer::lex(line, commands, &[]);
        let mut tokens = tokens
            .into_iter()
            .filter(|token| token.kind != Kind::Space)
            .peekable();
        let mut at_start = true;
        // The function that an opening bracket would belong to.
        let mut function = None;
        while let Some(token) = tokens.next() {
            let (kind, span) = (token.kind, token.span);
            let before = function.take();
            let was_start = std::mem::replace(&mut at_start, false);
            let Kind::Command(command) = kind else {
                match kind {
                    Kind::Comment | Kind::Newline => {
                        calls.end(span.start);
                        break;
                    }
                    Kind::Label => at_start = was_start,
                    _ => calls.fill(),
                }
                continue;
            };
            match command {
                Command::COLON | Command::THEN | Command::ELSE | Command::ELSE_IF => {
                    calls.end(span.start);
                    at_start = command != Command::ELSE_IF;
                }
                Command::COMMA => calls.separate(Some(Separator::Comma), span.end),
                Command::TO => calls.separate(Some(Separator::To), span.end),
                Command::SEMICOLON | Command::AS | Command::USING | Command::STEP => {
                    calls.separate(None, span.end);
                }
                Command::LEFT_BRACKET | Command::LEFT_SQUARE => {
                    calls.fill();
                    let before = before.filter(|_| command == Command::LEFT_BRACKET);
                    let (command, name) = before.map_or((None, span.clone()), |(command, name)| {
                        (Some(command), name)
                    });
                    calls.begin(command, false, name, span.end..line.len());
                }
                Command::RIGHT_BRACKET | Command::RIGHT_SQUARE => calls.close(span.start),
                Command::TRAP if was_start => at_start = true,
                _ => {
                    let is_value = value(commands, command) != Usage::No;
                    let has_bracket = matches!(
                        tokens.peek().map(|next| next.kind),
                        Some(Kind::Command(Command::LEFT_BRACKET))
                    );
                    let is_statement = was_start
                        && match statement(commands, command) {
                            Usage::No => false,
                            Usage::Signatures(_) => true,
                            // `Mid$(A$,1)=B$` starts as the function does.
                            Usage::OwnRules => !(is_value && has_bracket),
                        };
                    if is_statement {
                        calls.begin(Some(command), true, span.clone(), span.end..line.len());
                    } else {
                        calls.fill();
                        function = is_value.then_some((command, span));
                    }
                }
            }
        }
        calls
    }

    fn begin(&mut self, command: Option<Command>, is_statement: bool, name: Span, values: Span) {
        self.open.push(self.found.len());
        self.found.push(Call {
            command,
            is_statement,
            name,
            values,
            is_empty: true,
            separators: Vec::new(),
        });
    }

    fn innermost(&mut self) -> Option<&mut Call> {
        self.found.get_mut(*self.open.last()?)
    }

    /// Notes that the innermost call has something in it.
    fn fill(&mut self) {
        if let Some(call) = self.innermost() {
            call.is_empty = false;
        }
    }

    fn separate(&mut self, separator: Option<Separator>, end: usize) {
        if let Some(call) = self.innermost() {
            // `Polygon To 1,2` has a word straight after its name.
            let is_first = call.is_empty && call.separators.is_empty();
            if !(is_first && call.is_statement && separator == Some(Separator::To)) {
                call.separators.push((separator, end));
            }
        }
    }

    /// Ends the innermost brackets. A closing bracket on its own ends nothing.
    fn close(&mut self, at: usize) {
        if let Some(call) = self.innermost()
            && !call.is_statement
        {
            call.values.end = at;
            self.open.pop();
        }
    }

    /// Ends the statement, and any brackets that are still open.
    fn end(&mut self, at: usize) {
        for index in self.open.drain(..) {
            self.found[index].values.end = at;
        }
    }
}
