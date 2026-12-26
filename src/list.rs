//! `list`: show a saved AMOS program as text.

use format198x_commodore_amiga_amos::{
    AmosFile, BodyError, EXTENSIONS, Edition, HiddenKind, Line, Lister, NameKind, OTHER_EXTENSIONS,
    ParseError, Piece, Record, TokenKind,
};
use lang198x_amos::{Word, WordKind};
use std::{collections::BTreeMap, fmt::Write as _};

/// The token that carries a command from an extension.
const EXTENSION: [u8; 2] = [0, 0x4E];

/// What `missing` calls bytes that are shown as `\xNN`.
pub const SHOWN_AS_CODES: &str = "characters shown as \\xNN";

/// A saved program as text, and what the text leaves out.
#[derive(Default)]
pub struct Listing {
    pub text: String,
    /// What is missing, by name. If empty, the text is complete.
    pub missing: BTreeMap<String, Missing>,
    /// Bytes outside ASCII that are not in a string or a comment.
    pub misplaced: Option<Missing>,
    /// What each word of the text was saved as.
    pub words: Vec<Word>,
    /// Commands that the edition does not have, and where their text starts.
    pub absent: Vec<(String, usize)>,
    /// Damage that stopped the listing early.
    pub damage: Option<BodyError>,
    /// Where each token's text starts, and the byte that the token starts at.
    origins: Vec<(usize, usize)>,
    /// Where each line that holds a marker for a missing part starts.
    marked: Vec<usize>,
}

/// How often something is missing, and where in the text it first is.
pub struct Missing {
    pub count: usize,
    pub first: usize,
}

/// Lists the program in `bytes` as this edition's editor shows it.
///
/// Text outside ASCII is shown as Latin-1, which is what the editors show. A
/// byte that is not a visible character there is shown as `\xNN`.
pub fn list(bytes: &[u8], edition: Edition) -> Result<Listing, ParseError> {
    let file = AmosFile::parse(bytes)?;
    let extensions: Vec<_> = EXTENSIONS.iter().chain(OTHER_EXTENSIONS).copied().collect();
    let lister = Lister::with_extensions(&extensions).for_edition(edition);
    let mut listing = Listing::default();
    for record in file.records() {
        match record {
            Ok(Record::Line(line)) => {
                listing.line(&line, &lister, edition, bytes);
            }
            Ok(Record::Hidden(hidden)) => {
                let kind = match hidden.kind() {
                    HiddenKind::MachineCode => "a procedure stored as machine code",
                    HiddenKind::Locked => "a locked procedure",
                    _ => "a procedure that cannot be read",
                };
                listing.origins.push((listing.text.len(), hidden.offset()));
                listing.leave_out(&format!("the inside of {kind}"));
                listing.text.push('\n');
            }
            Ok(_) => {}
            Err(error) => {
                listing.damage = Some(error);
                break;
            }
        }
    }
    Ok(listing)
}

impl Listing {
    fn line(&mut self, line: &Line<'_>, lister: &Lister<'_>, edition: Edition, file: &[u8]) {
        self.origins.push((self.text.len(), line.offset()));
        let mut absent = line.tokens().filter_map(|token| match token.kind() {
            TokenKind::Command { code, .. } if !edition.has_command(code) => Some(token.offset()),
            _ => None,
        });
        let mut next_absent = absent.next();
        let mut tokens = line.tokens();
        for piece in lister.list(line).pieces() {
            let start = self.text.len();
            let source = piece.source().map(|range| range.start);
            if let Some(byte) = source {
                self.origins.push((start, byte));
            }
            let is_word = source.is_some() && piece.text().is_some();
            let token = if is_word {
                tokens.find(|token| Some(token.offset()) == source)
            } else {
                None
            };
            let kind = token.map(|token| token.kind());
            self.piece(piece, kind, file);
            if is_word {
                self.word(start, kind);
            }
            if source.is_some() && source == next_absent {
                next_absent = absent.next();
                if piece.text().is_some() {
                    let name = self.text[start..].trim().to_owned();
                    self.absent.push((name, start));
                }
            }
        }
        self.text.push('\n');
    }

    /// Records what the text from `start` was saved as.
    fn word(&mut self, start: usize, token: Option<TokenKind<'_>>) {
        let text = &self.text[start..];
        let start = start + text.len() - text.trim_start_matches(' ').len();
        let word = text.trim_matches(' ');
        let kind = match token {
            Some(TokenKind::Name {
                kind: NameKind::Label,
                ..
            }) => WordKind::Label,
            // `Goto 100` refers to a line number, which is read as a number.
            Some(TokenKind::Name { .. }) if !starts_with_digit(word) => WordKind::Name,
            Some(TokenKind::Float(_) | TokenKind::Double(_)) => WordKind::Decimal,
            _ => WordKind::Other,
        };
        self.words.push(Word {
            span: start..start + word.len(),
            kind,
        });
    }

    /// The byte of the file that the text at `at` comes from. For a space that
    /// AMOS adds, it is that of the token before it.
    pub fn byte_at(&self, at: usize) -> usize {
        let after = self.origins.partition_point(|(text, _)| *text <= at);
        after
            .checked_sub(1)
            .map_or(0, |index| self.origins[index].1)
    }

    /// Whether the text at `at` is on a line with a marker for a missing part.
    pub fn is_marked(&self, at: usize) -> bool {
        self.marked.binary_search(&self.line_start(at)).is_ok()
    }

    fn piece(&mut self, piece: &Piece<'_>, kind: Option<TokenKind<'_>>, file: &[u8]) {
        let Some(text) = piece.text() else {
            let token = piece.source().and_then(|range| file.get(range));
            self.leave_out(&describe(token.unwrap_or_default()));
            return;
        };
        let holds_text = matches!(
            kind,
            Some(TokenKind::Text { .. } | TokenKind::Remark { .. })
        );
        for &byte in text {
            if !matches!(byte, b' '..=b'~') && !holds_text {
                let first = self.text.len();
                let misplaced = self.misplaced.get_or_insert(Missing { count: 0, first });
                misplaced.count += 1;
            }
            if is_visible(byte) {
                // Latin-1 has the same numbers as the start of Unicode.
                self.text.push(char::from(byte));
            } else {
                self.miss(SHOWN_AS_CODES);
                let _ = write!(self.text, "\\x{byte:02X}");
            }
        }
    }

    /// Marks a place where something is missing, and counts it.
    fn leave_out(&mut self, what: &str) {
        self.miss(what);
        let _ = write!(self.text, "[{what}]");
        let start = self.line_start(self.text.len());
        if self.marked.last() != Some(&start) {
            self.marked.push(start);
        }
    }

    fn line_start(&self, at: usize) -> usize {
        self.text[..at].rfind('\n').map_or(0, |newline| newline + 1)
    }

    fn miss(&mut self, what: &str) {
        let first = self.text.len();
        let missing = self.missing.entry(what.to_owned());
        missing.or_insert(Missing { count: 0, first }).count += 1;
    }

    /// The missing parts, one to a line, or nothing if the text is complete.
    pub fn notes(&self) -> String {
        let mut notes = String::new();
        for (what, Missing { count, .. }) in &self.missing {
            let _ = match count {
                1 => writeln!(notes, "  {what}, once"),
                _ => writeln!(notes, "  {what}, {count} times"),
            };
        }
        notes
    }
}

/// Whether a byte is a character that can be seen in Latin-1. `$A0` is a space
/// there, and `$AD` a hyphen that is often hidden, though AMOS shows it.
fn is_visible(byte: u8) -> bool {
    matches!(byte, b' '..=b'~' | 0xA1..=0xAC | 0xAE..=0xFF)
}

fn starts_with_digit(word: &str) -> bool {
    word.starts_with(|first: char| first.is_ascii_digit())
}

/// What a token without a text is.
fn describe(token: &[u8]) -> String {
    match token {
        [first, second, slot, _, code @ ..] if [*first, *second] == EXTENSION => {
            let code: String = code.iter().map(|byte| format!("{byte:02X}")).collect();
            format!("command ${code} of extension {slot}")
        }
        [first, second, ..] => format!("token ${first:02X}{second:02X}"),
        _ => "an unread byte".to_owned(),
    }
}
