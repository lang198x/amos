use crate::Span;
use lang198x_syntax::DiagnosticKind;

/// A finding, before it is checked against the tree.
#[derive(Debug)]
pub(crate) struct Diagnostic {
    pub(crate) kind: DiagnosticKind,
    pub(crate) span: Span,
    pub(crate) message: &'static str,
}
