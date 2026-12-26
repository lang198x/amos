//! Source-preserving parsing for a bounded part of AMOS.
//!
//! [`parse`] turns a text listing into a [syntax tree](syntax) that keeps every
//! byte, with the problems it found beside it. The [`ast`] module gives typed
//! views of the tree.
//!
//! Parsing says nothing about whether AMOS would run the program. See [`check`]
//! and the repository's coverage document before you interpret a result.
pub mod ast;
mod diagnostic;
mod draft;
mod expression;
mod instructions;
pub mod kinds;
mod lexer;
mod location;
mod parser;
mod profile;
mod segments;
mod token;
mod tree;

use std::fmt;

use lang198x_syntax::{BuildError, DiagnosticOutsideText, Parse, TextRange, TextSize};

/// The shared syntax layer that this crate builds on, for its trees, ranges and
/// diagnostics.
pub use lang198x_syntax as syntax;
pub use lang198x_syntax::DiagnosticKind;
pub use location::location;
pub use profile::{CheckStatus, Checked, Profile, check};

use diagnostic::Diagnostic;

/// Half-open UTF-8 byte range in the unmodified input.
type Span = std::ops::Range<usize>;

/// Why [`parse`] could not produce a tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseError {
    /// The tree could not be built, because the text is longer than 4 GiB.
    Build(BuildError),
    /// A diagnostic did not fit the text. This is a bug in this crate.
    Diagnostic(DiagnosticOutsideText),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Build(error) => write!(f, "the syntax tree could not be built: {error}"),
            Self::Diagnostic(error) => write!(f, "a diagnostic did not fit the text: {error:?}"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Parses a UTF-8 listing, without saying which release would accept it.
///
/// A statement that this parser does not support stays in the tree, and has a
/// diagnostic. Nothing is dropped to make a program pass.
///
/// # Errors
///
/// Fails only for text longer than 4 GiB. A broken program still parses.
pub fn parse(source: &str) -> Result<Parse, ParseError> {
    let (tokens, mut diagnostics) = lexer::lex(source);
    for (offset, ch) in source.char_indices() {
        if ch.is_control() && !matches!(ch, '\t' | '\r' | '\n') {
            diagnostics.push(Diagnostic {
                kind: DiagnosticKind::Invalid,
                span: offset..offset + ch.len_utf8(),
                message: "control character in plain-text listing; native files require a format decoder",
            });
        }
    }
    let statements = parser::parse(source, &tokens, &mut diagnostics);
    let tree = tree::build(source, &tokens, &statements).map_err(ParseError::Build)?;
    let diagnostics = diagnostics
        .into_iter()
        .map(|found| {
            lang198x_syntax::Diagnostic::new(found.kind, range(&found.span), found.message)
        })
        .collect();
    Parse::new(tree, diagnostics).map_err(ParseError::Diagnostic)
}

/// The tree has already refused a source that is too long for these to fit.
fn range(span: &Span) -> TextRange {
    let size = |at| TextSize::new(u32::try_from(at).unwrap_or(u32::MAX));
    let start = size(span.start);
    TextRange::new(start, size(span.end)).unwrap_or(TextRange::empty(start))
}
