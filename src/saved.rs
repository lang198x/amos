//! `check` for a saved program: list it, then parse the listing.

use crate::list::{Listing, SHOWN_AS_CODES};
use lang198x_amos::ast::{SourceFile, View as _};
use lang198x_amos::syntax::Parse;
use lang198x_amos::{DiagnosticKind, Edition, ParseError, location, parse_saved};
use std::fmt::Write as _;

/// What a check found, worst last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    Supported,
    /// Some part has no text, or is outside the parser.
    Unsupported,
    /// Some part breaks a rule, or the edition does not have it.
    Wrong,
}

/// The findings, one line for each kind.
pub struct Report {
    pub outcome: Outcome,
    pub statements: usize,
    pub findings: Vec<Finding>,
}

/// One kind of finding: where it first happens, and how often it does.
pub struct Finding {
    text: usize,
    byte: usize,
    count: usize,
    message: String,
}

impl Report {
    fn add(&mut self, outcome: Outcome, message: String, count: usize, text: usize, byte: usize) {
        self.outcome = self.outcome.max(outcome);
        if let Some(found) = self.findings.iter_mut().find(|f| f.message == message) {
            found.count += count;
            if text < found.text {
                (found.text, found.byte) = (text, byte);
            }
            return;
        }
        self.findings.push(Finding {
            text,
            byte,
            count,
            message,
        });
    }

    /// The findings as lines of text, in the order of the program.
    pub fn describe(&self, path: &str, listing: &str) -> String {
        let mut text = String::new();
        for finding in &self.findings {
            let (line, column) = location(listing, finding.text).unwrap_or((1, 1));
            let _ = write!(
                text,
                "{path}: line {line}, column {column} (byte {}): {}",
                finding.byte, finding.message
            );
            let _ = match finding.count {
                1 => writeln!(text),
                count => writeln!(text, " (and {} more)", count - 1),
            };
        }
        text
    }
}

/// Checks a listing for the edition it was made for. `release` is that
/// edition's name in a message.
pub fn check(listing: &Listing, edition: Edition, release: &str) -> Result<Report, ParseError> {
    let mut report = Report {
        outcome: Outcome::Supported,
        statements: 0,
        findings: Vec::new(),
    };
    for (name, at) in &listing.absent {
        let message = format!("not in {release}: {name}");
        report.add(Outcome::Wrong, message, 1, *at, listing.byte_at(*at));
    }
    // Any character can be in a string or a comment, however it is shown.
    let gaps = listing.missing.iter();
    let gaps = gaps.filter(|(what, _)| *what != SHOWN_AS_CODES);
    let gaps = gaps.map(|(what, missing)| (format!("no text for {what}"), missing));
    let misplaced = listing.misplaced.iter();
    let misplaced = misplaced.map(|missing| ("text outside ASCII".to_owned(), missing));
    for (message, missing) in gaps.chain(misplaced) {
        report.add(
            Outcome::Unsupported,
            format!("unsupported: {message}"),
            missing.count,
            missing.first,
            listing.byte_at(missing.first),
        );
    }
    let program = parse_saved(&listing.text, edition, &listing.words)?;
    report.statements = statements(&program);
    for diagnostic in program.diagnostics() {
        let at = diagnostic.range().start().to_usize();
        // The marker for a missing part is not the program's own text.
        if listing.is_marked(at) {
            continue;
        }
        let (outcome, kind) = match diagnostic.kind() {
            DiagnosticKind::Invalid => (Outcome::Wrong, "invalid"),
            _ => (Outcome::Unsupported, "unsupported"),
        };
        let message = format!("{kind}: {}", diagnostic.message());
        report.add(outcome, message, 1, at, listing.byte_at(at));
    }
    report.findings.sort_by_key(|finding| finding.text);
    Ok(report)
}

/// How many statements a program has. A block counts as one.
pub fn statements(program: &Parse) -> usize {
    SourceFile::cast(program.tree().root()).map_or(0, |file| file.statements().count())
}
