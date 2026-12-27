//! Source-preserving parsing for a bounded part of AMOS.
//!
//! [`parse`] turns a text listing into a [syntax tree](syntax) that keeps every
//! byte, with the problems it found beside it. The [`ast`] module gives typed
//! views of the tree.
//!
//! Parsing says nothing about whether AMOS would run the program. See [`check`]
//! and the repository's coverage document before you interpret a result.
pub mod ast;
mod commands;
mod instructions;
pub mod kinds;
mod lexer;
mod location;
mod parser;
mod profile;
mod value_at;
mod vocabulary;

use std::fmt;

use commands::Commands;
use lang198x_syntax::{BuildError, DiagnosticOutsideText, Parse};

pub use lexer::{Word, WordKind};

/// An edition of AMOS, which decides the commands that a program can use.
pub use format198x_commodore_amiga_amos::Edition;
/// The shared syntax layer that this crate builds on, for its trees, ranges and
/// diagnostics.
pub use lang198x_syntax as syntax;
pub use lang198x_syntax::DiagnosticKind;
pub use location::location;
pub use profile::{CheckStatus, Checked, Profile, check};
pub use value_at::{ValueAt, value_at};
pub use vocabulary::{CommandInfo, Separator, Signature, Usage, ValueType, commands};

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

/// Parses a UTF-8 listing with the commands of one edition.
///
/// A statement that this parser does not support stays in the tree, and has a
/// diagnostic. Nothing is dropped to make a program pass.
///
/// # Errors
///
/// Fails only for text longer than 4 GiB. A broken program still parses.
pub fn parse(source: &str, edition: Edition) -> Result<Parse, ParseError> {
    parser::parse(source, Commands::new(edition), &[])
}

/// Parses the listing of a saved program, and splits it as it was saved.
///
/// `words` says what each word was saved as, in the order of the listing. The
/// edition gives the commands their names, but the program can also use those
/// that only a later edition has.
///
/// # Errors
///
/// Fails only for text longer than 4 GiB. A broken program still parses.
pub fn parse_saved(source: &str, edition: Edition, words: &[Word]) -> Result<Parse, ParseError> {
    parser::parse(source, Commands::all(edition), words)
}
