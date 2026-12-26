//! What the parser finds, before it goes into the tree.

use crate::Span;

/// An expression, with its place in the source.
#[derive(Debug)]
pub(crate) enum Expression {
    IntegerLiteral(Span),
    Name(Span),
    Negate {
        span: Span,
        operand: Box<Expression>,
    },
    Equal {
        span: Span,
        left: Box<Expression>,
        right: Box<Expression>,
    },
    StringLiteral(Span),
}

#[derive(Debug)]
pub(crate) enum StatementKind {
    Assignment {
        target: Span,
        value: Expression,
    },
    If {
        condition: Expression,
        body: Vec<Statement>,
    },
    Cls {
        colour: Option<Expression>,
    },
    Print {
        value: Expression,
    },
    WaitKey,
    End,
    /// A form that is not read yet.
    Unsupported,
    /// Perhaps a call to a procedure or an extension.
    UnresolvedInvocation,
}

/// A statement. Its place leaves out the spaces and the separator around it.
#[derive(Debug)]
pub(crate) struct Statement {
    pub(crate) span: Span,
    pub(crate) kind: StatementKind,
}
