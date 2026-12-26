//! Building the syntax tree from the parser's draft.

use lang198x_syntax::{BuildError, SyntaxKind, SyntaxTree, TextSize, TreeBuilder};

use crate::draft::{Expression, Statement, StatementKind};
use crate::token::{Token, TokenKind};
use crate::{Span, kinds};

/// Builds a tree that holds every token, with a node for each statement and
/// expression.
pub(crate) fn build(
    source: &str,
    tokens: &[Token],
    statements: &[Statement],
) -> Result<SyntaxTree, BuildError> {
    let mut tree = Tree {
        builder: TreeBuilder::new(source),
        tokens,
    };
    tree.builder.start_node(kinds::SOURCE_FILE);
    for statement in statements {
        tree.statement(statement);
    }
    tree.tokens_before(source.len());
    tree.builder.finish_node();
    tree.builder.finish()
}

struct Tree<'a> {
    builder: TreeBuilder<'a>,
    /// The tokens still to add.
    tokens: &'a [Token],
}

impl Tree<'_> {
    fn tokens_before(&mut self, end: usize) {
        while let Some((token, rest)) = self.tokens.split_first()
            && token.span.start < end
        {
            // A length that does not fit makes the builder report the text as
            // too long, as it is.
            let len = u32::try_from(token.span.len()).unwrap_or(u32::MAX);
            self.builder
                .token(token_kind(token.kind), TextSize::new(len));
            self.tokens = rest;
        }
    }

    fn node(&mut self, kind: SyntaxKind, span: &Span, inside: impl FnOnce(&mut Self)) {
        self.tokens_before(span.start);
        self.builder.start_node(kind);
        inside(self);
        self.tokens_before(span.end);
        self.builder.finish_node();
    }

    fn statement(&mut self, statement: &Statement) {
        let kind = match statement.kind {
            StatementKind::Assignment { .. } => kinds::ASSIGNMENT,
            StatementKind::If { .. } => kinds::IF_BLOCK,
            StatementKind::Cls { .. } => kinds::CLS,
            StatementKind::Print { .. } => kinds::PRINT,
            StatementKind::WaitKey => kinds::WAIT_KEY,
            StatementKind::End => kinds::END,
            StatementKind::Unsupported => kinds::UNSUPPORTED,
            StatementKind::UnresolvedInvocation => kinds::CALL,
        };
        self.node(kind, &statement.span, |tree| match &statement.kind {
            StatementKind::Assignment { target, value } => {
                tree.node(kinds::NAME, target, |_| ());
                tree.expression(value);
            }
            StatementKind::If { condition, body } => {
                tree.expression(condition);
                for statement in body {
                    tree.statement(statement);
                }
            }
            StatementKind::Cls {
                colour: Some(value),
            }
            | StatementKind::Print { value } => tree.expression(value),
            _ => {}
        });
    }

    fn expression(&mut self, expression: &Expression) {
        match expression {
            Expression::IntegerLiteral(span) | Expression::StringLiteral(span) => {
                self.node(kinds::LITERAL, span, |_| ());
            }
            Expression::Name(span) => self.node(kinds::NAME, span, |_| ()),
            Expression::Negate { span, operand } => {
                self.node(kinds::UNARY_EXPR, span, |tree| tree.expression(operand));
            }
            Expression::Equal { span, left, right } => {
                self.node(kinds::BINARY_EXPR, span, |tree| {
                    tree.expression(left);
                    tree.expression(right);
                });
            }
        }
    }
}

const fn token_kind(kind: TokenKind) -> SyntaxKind {
    match kind {
        TokenKind::Whitespace => SyntaxKind::WHITESPACE,
        TokenKind::Newline => SyntaxKind::NEWLINE,
        TokenKind::Comment => SyntaxKind::COMMENT,
        TokenKind::Word => kinds::WORD,
        TokenKind::Integer => kinds::INTEGER,
        TokenKind::String => kinds::STRING,
        TokenKind::UnterminatedString => kinds::UNTERMINATED_STRING,
        TokenKind::Colon => kinds::COLON,
        TokenKind::Symbol => kinds::SYMBOL,
        TokenKind::InvalidControl => kinds::CONTROL,
    }
}
