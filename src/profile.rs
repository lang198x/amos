use lang198x_syntax::{DiagnosticKind, Parse};

use crate::{Edition, ParseError, parse};

/// Explicit release/component selection. Unknown selections never pass a check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile<'a> {
    pub id: &'a str,
    pub extensions: &'a [&'a str],
}

impl Profile<'_> {
    /// Whether this crate knows the release and all its extensions.
    #[must_use]
    pub fn is_known(&self) -> bool {
        self.id == "amos-pro-2.00-observed" && self.extensions.is_empty()
    }
}

/// Outcome of checking source against this tool's bounded implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    /// Source structure is supported; this is not a native execution verdict.
    SupportedStructure,
    Invalid,
    Unsupported,
    UnknownCompatibility,
}

/// Structure and profile findings from the canonical parser/checker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    pub parse: Parse,
    pub status: CheckStatus,
}

/// Check the supported source surface with an explicit profile.
///
/// Only `amos-pro-2.00-observed` without additional extension claims is currently
/// recognised. Even that profile has native observations for a small corpus,
/// not a conformance guarantee for arbitrary programs.
///
/// # Errors
///
/// As for [`parse`].
pub fn check(source: &str, profile: &Profile<'_>) -> Result<Checked, ParseError> {
    let parse = parse(source, Edition::AmosPro)?;
    let mut found = parse.diagnostics().iter();
    let status = if found.any(|finding| finding.kind() == DiagnosticKind::Invalid) {
        CheckStatus::Invalid
    } else if !profile.is_known() {
        CheckStatus::UnknownCompatibility
    } else if parse.diagnostics().is_empty() {
        CheckStatus::SupportedStructure
    } else {
        CheckStatus::Unsupported
    };
    Ok(Checked { parse, status })
}
