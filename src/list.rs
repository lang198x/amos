//! `list`: show a saved AMOS program as text.

use format198x_commodore_amiga_amos::{
    AmosFile, BodyError, Edition, HiddenKind, Line, Lister, ParseError, Piece, Record, TokenKind,
};
use std::{collections::BTreeMap, fmt::Write as _};

/// The token that carries a command from an extension.
const EXTENSION: [u8; 2] = [0, 0x4E];

/// What `missing` calls bytes that are shown as `\xNN`.
pub const OUTSIDE_ASCII: &str = "text outside ASCII";

/// A saved program as text, and what the text leaves out.
#[derive(Default)]
pub struct Listing {
    pub text: String,
    /// What is missing, by name. If empty, the text is complete.
    pub missing: BTreeMap<String, Missing>,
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
/// Text outside printable ASCII is shown as `\xNN`. Real programs use codes
/// that belong to AMOS's own fonts, so no standard encoding is right for them.
pub fn list(bytes: &[u8], edition: Edition) -> Result<Listing, ParseError> {
    let file = AmosFile::parse(bytes)?;
    let lister = Lister::default().for_edition(edition);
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
        for piece in lister.list(line).pieces() {
            let start = self.text.len();
            let source = piece.source().map(|range| range.start);
            if let Some(byte) = source {
                self.origins.push((start, byte));
            }
            self.piece(piece, file);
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

    fn piece(&mut self, piece: &Piece<'_>, file: &[u8]) {
        let Some(text) = piece.text() else {
            let token = piece.source().and_then(|range| file.get(range));
            self.leave_out(&describe(token.unwrap_or_default()));
            return;
        };
        for &byte in text {
            if matches!(byte, b' '..=b'~') {
                self.text.push(char::from(byte));
            } else {
                self.miss(OUTSIDE_ASCII);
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
