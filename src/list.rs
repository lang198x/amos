//! `list`: show a saved AMOS program as text.

use format198x_commodore_amiga_amos::{
    AmosFile, BodyError, HiddenKind, Lister, ParseError, Piece, Record,
};
use std::{collections::BTreeMap, fmt::Write as _};

/// The token that carries a command from an extension.
const EXTENSION: [u8; 2] = [0, 0x4E];

/// A saved program as text, and what the text leaves out.
#[derive(Default)]
pub struct Listing {
    pub text: String,
    /// What is missing, and how many times. If empty, the text is complete.
    pub missing: BTreeMap<String, usize>,
    /// Damage that stopped the listing early.
    pub damage: Option<BodyError>,
}

/// Lists the program in `bytes` as AMOS Professional's editor shows it.
///
/// Text outside printable ASCII is shown as `\xNN`. Real programs use codes
/// that belong to AMOS's own fonts, so no standard encoding is right for them.
pub fn list(bytes: &[u8]) -> Result<Listing, ParseError> {
    let file = AmosFile::parse(bytes)?;
    let lister = Lister::default();
    let mut listing = Listing::default();
    for record in file.records() {
        match record {
            Ok(Record::Line(line)) => {
                for piece in lister.list(&line).pieces() {
                    listing.piece(piece, bytes);
                }
                listing.text.push('\n');
            }
            Ok(Record::Hidden(hidden)) => {
                let kind = match hidden.kind() {
                    HiddenKind::MachineCode => "a procedure stored as machine code",
                    HiddenKind::Locked => "a locked procedure",
                    _ => "a procedure that cannot be read",
                };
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
                let _ = write!(self.text, "\\x{byte:02X}");
                *self
                    .missing
                    .entry("text outside ASCII".to_owned())
                    .or_default() += 1;
            }
        }
    }

    /// Marks a place where something is missing, and counts it.
    fn leave_out(&mut self, what: &str) {
        let _ = write!(self.text, "[{what}]");
        *self.missing.entry(what.to_owned()).or_default() += 1;
    }

    /// The missing parts, one to a line, or nothing if the text is complete.
    pub fn notes(&self) -> String {
        let mut notes = String::new();
        for (what, count) in &self.missing {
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
