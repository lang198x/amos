//! Splitting a listing into words, as AMOS's editor does.
//!
//! Source: `Tokenise` in AMOS Professional's editor, `+Edit.s`, and `ValRout`,
//! which it calls to read a number, in `+ILib.s`.

use crate::Span;
use crate::commands::{Command, Commands, is_space};
use lang198x_syntax::SyntaxKind;

use crate::kinds;

/// What a piece of the source is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Space,
    Newline,
    Comment,
    /// A variable or a procedure.
    Name,
    /// A label where it is defined, with its colon, or a line number.
    Label,
    /// Digits after `Then` or `Else`, which name a line to go to.
    LabelReference,
    Integer,
    Decimal,
    /// A whole number that is too large. AMOS drops its digits.
    TooLarge,
    Text,
    /// A string with no closing quote on its line.
    OpenText,
    Command(Command),
    /// A character that a text listing cannot hold.
    Control,
    /// A character that AMOS drops.
    Stray,
}

impl Kind {
    pub(crate) const fn syntax(self) -> SyntaxKind {
        match self {
            Self::Space => SyntaxKind::WHITESPACE,
            Self::Newline => SyntaxKind::NEWLINE,
            Self::Comment => SyntaxKind::COMMENT,
            Self::Name => kinds::IDENT,
            Self::Label => kinds::LABEL,
            Self::LabelReference => kinds::LABEL_REF,
            Self::Integer | Self::TooLarge => kinds::INTEGER,
            Self::Decimal => kinds::DECIMAL,
            Self::Text => kinds::STRING,
            Self::OpenText => kinds::UNTERMINATED_STRING,
            Self::Control => kinds::CONTROL,
            Self::Stray => SyntaxKind::ERROR,
            Self::Command(command) => match command {
                Command::COLON => kinds::COLON,
                Command::COMMA => kinds::COMMA,
                Command::SEMICOLON => kinds::SEMICOLON,
                Command::HASH => kinds::HASH,
                Command::LEFT_BRACKET => kinds::L_PAREN,
                Command::RIGHT_BRACKET => kinds::R_PAREN,
                Command::LEFT_SQUARE => kinds::L_BRACK,
                Command::RIGHT_SQUARE => kinds::R_BRACK,
                command if command.priority().is_some() => kinds::OPERATOR,
                _ => kinds::COMMAND,
            },
        }
    }
}

/// A piece of the source, and where it is.
#[derive(Debug, Clone)]
pub(crate) struct Token {
    pub(crate) kind: Kind,
    pub(crate) span: Span,
}

/// A word of a saved program's listing.
///
/// A saved program records how AMOS split it. That can differ from how its
/// listing would be split now. `MONITOR` is a good name for a variable in
/// AMOS The Creator, but a command in AMOS Professional.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    /// Where it is in the listing, without any spaces around it.
    pub span: Span,
    /// What it was saved as.
    pub kind: WordKind,
}

/// What a word was saved as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordKind {
    /// The name of a variable or a procedure, or of a label it refers to.
    Name,
    /// A label or a line number where it is defined, with any colon.
    Label,
    /// A number with a decimal point.
    Decimal,
    /// Anything else, which is read as it would be in a text listing.
    Other,
}

/// Splits `source` into tokens that cover all of it. `words` holds the words
/// that are known already, in order.
pub(crate) fn lex(source: &str, commands: &Commands, words: &[Word]) -> Vec<Token> {
    let mut words = words.iter().peekable();
    let mut tokens = Vec::new();
    let mut at = 0;
    let mut line_end = 0;
    let mut line_start = true;
    let mut after_branch = false;
    while let Some(first) = source[at..].chars().next() {
        while words.next_if(|word| word.span.start < at).is_some() {}
        let word = words
            .next_if(|word| word.span.start == at)
            .and_then(|word| {
                let text = source.get(word.span.clone())?;
                (!text.is_empty()).then_some((word.kind, text))
            });
        if at >= line_end {
            let next = source[at..].find(['\r', '\n']);
            line_end = next.map_or(source.len(), |next| at + next);
        }
        let (kind, len) = match word {
            _ if at == line_end => (Kind::Newline, newline(&source[at..])),
            Some((WordKind::Name, text)) => (Kind::Name, text.len()),
            Some((WordKind::Label, text)) => (Kind::Label, text.len()),
            Some((WordKind::Decimal, text)) => (Kind::Decimal, text.len()),
            Some((WordKind::Other, text)) => token(text, first, line_start, after_branch, commands),
            None => token(
                &source[at..line_end],
                first,
                line_start,
                after_branch,
                commands,
            ),
        };
        after_branch = match kind {
            Kind::Space => after_branch,
            _ => matches!(kind, Kind::Command(Command::THEN | Command::ELSE)),
        };
        line_start = match kind {
            Kind::Space => line_start,
            _ => kind == Kind::Newline,
        };
        tokens.push(Token {
            kind,
            span: at..at + len,
        });
        at += len;
    }
    tokens
}

/// How long the line ending that `text` starts with is.
fn newline(text: &str) -> usize {
    if text.starts_with("\r\n") { 2 } else { 1 }
}

fn token(
    rest: &str,
    first: char,
    line_start: bool,
    after_branch: bool,
    commands: &Commands,
) -> (Kind, usize) {
    let bytes = rest.as_bytes();
    let line = rest.len();
    match first {
        ' ' | '\t' => return (Kind::Space, run(bytes, is_space)),
        '\'' if line_start => return (Kind::Comment, line),
        '"' | '\'' => {
            return match rest[1..line].find(first) {
                Some(inside) => (Kind::Text, inside + 2),
                None => (Kind::OpenText, line),
            };
        }
        '0'..='9' if line_start || after_branch => {
            let digits = run(bytes, |b| b.is_ascii_digit());
            return if after_branch {
                (Kind::LabelReference, digits)
            } else {
                let colon = usize::from(bytes.get(digits) == Some(&b':'));
                (Kind::Label, digits + colon)
            };
        }
        _ if first.is_control() => return (Kind::Control, first.len_utf8()),
        _ => {}
    }
    if let Some(number) = number(&bytes[..line]) {
        return number;
    }
    match commands.find(&rest[..line]) {
        Some((Command::REM, _)) => return (Kind::Comment, line),
        Some((command, len)) => return (Kind::Command(command), len),
        None => {}
    }
    if !(first.is_ascii_alphabetic() || first == '_' || !first.is_ascii()) {
        return (Kind::Stray, first.len_utf8());
    }
    let named =
        |c: char| c.is_ascii_alphanumeric() || c == '_' || (!c.is_ascii() && !c.is_control());
    let len = rest.find(|c| !named(c)).unwrap_or(rest.len());
    match bytes.get(len) {
        Some(b':') if line_start => (Kind::Label, len + 1),
        Some(b'$' | b'#') => (Kind::Name, len + 1),
        _ => (Kind::Name, len),
    }
}

/// How many bytes from the start pass `test`.
fn run(bytes: &[u8], test: impl Fn(u8) -> bool) -> usize {
    bytes.iter().take_while(|&&byte| test(byte)).count()
}

/// Reads a number as AMOS does. Spaces can come between its digits, except in
/// hexadecimal.
fn number(line: &[u8]) -> Option<(Kind, usize)> {
    match line.first()? {
        b'$' => {
            let digits = run(&line[1..], |byte| byte.is_ascii_hexdigit());
            let kind = if digits > 8 {
                Kind::TooLarge
            } else {
                Kind::Integer
            };
            (digits > 0).then_some((kind, digits + 1))
        }
        b'%' => {
            let (end, value) = digits(line, 1, 2);
            let kind = if value.is_some_and(|value| value <= u64::from(u32::MAX)) {
                Kind::Integer
            } else {
                Kind::TooLarge
            };
            (end > 1).then_some((kind, end))
        }
        b'0'..=b'9' | b'.' => Some(decimal(line)),
        _ => None,
    }
}

fn decimal(line: &[u8]) -> (Kind, usize) {
    let (whole, value) = digits(line, 0, 10);
    let mut end = whole;
    let point = skip_spaces(line, end);
    let mut kind = match value {
        Some(value) if value > i32::MAX.unsigned_abs().into() => Kind::TooLarge,
        None => Kind::TooLarge,
        _ => Kind::Integer,
    };
    if line.get(point) == Some(&b'.') {
        kind = Kind::Decimal;
        end = digits(line, point + 1, 10).0;
    }
    // An `e` is part of the number only if a sign or a digit follows it, so
    // that `1 Else` is a number and a command.
    let letter = skip_spaces(line, end);
    if matches!(line.get(letter), Some(b'e' | b'E')) {
        let next = skip_spaces(line, letter + 1);
        match line.get(next) {
            Some(b'+' | b'-') => {
                kind = Kind::Decimal;
                end = digits(line, next + 1, 10).0;
            }
            Some(b'0'..=b'9') => {
                kind = Kind::Decimal;
                end = digits(line, next, 10).0;
            }
            _ => {}
        }
    }
    (kind, end)
}

fn skip_spaces(line: &[u8], from: usize) -> usize {
    from + run(line.get(from..).unwrap_or_default(), is_space)
}

/// Where a run of digits that may have spaces between them ends, and its value
/// if that is small enough to hold.
fn digits(line: &[u8], from: usize, base: u8) -> (usize, Option<u64>) {
    let mut end = from;
    let mut value = Some(0_u64);
    loop {
        let at = skip_spaces(line, end);
        let Some(digit) = line.get(at).map(|byte| byte.wrapping_sub(b'0')) else {
            return (end, value);
        };
        if digit >= base {
            return (end, value);
        }
        value = value
            .and_then(|value| value.checked_mul(base.into()))
            .and_then(|value| value.checked_add(digit.into()));
        end = at + 1;
    }
}
