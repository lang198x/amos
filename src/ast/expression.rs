//! Views of expressions.

use lang198x_syntax::SyntaxToken;

use super::{View, children, kinds, tokens, view, view_enum};

view_enum! {
    /// Anything that has a value.
    Expression {
        /// A number or a string.
        Literal(Literal),
        /// A variable.
        Name(Name),
        /// A minus sign and the value after it.
        Unary(UnaryExpr),
        /// Two values with an operator between them.
        Binary(BinaryExpr),
    }
}

view!(
    /// A number or a string.
    Literal,
    kinds::LITERAL
);

impl Literal {
    /// The number or string as written, with a string's quotes.
    #[must_use]
    pub fn token(&self) -> Option<SyntaxToken> {
        tokens(self.syntax()).next()
    }
}

view!(
    /// A variable, with its type if it has one, such as `NAME$`.
    Name,
    kinds::NAME
);

view!(
    /// A minus sign and the value after it.
    UnaryExpr,
    kinds::UNARY_EXPR
);

impl UnaryExpr {
    /// The value after the sign.
    #[must_use]
    pub fn operand(&self) -> Option<Expression> {
        children(self.syntax()).next()
    }
}

view!(
    /// Two values with an operator between them.
    BinaryExpr,
    kinds::BINARY_EXPR
);

impl BinaryExpr {
    /// The value before the operator.
    #[must_use]
    pub fn left(&self) -> Option<Expression> {
        children(self.syntax()).next()
    }

    /// The operator.
    #[must_use]
    pub fn operator(&self) -> Option<SyntaxToken> {
        tokens(self.syntax()).next()
    }

    /// The value after the operator.
    #[must_use]
    pub fn right(&self) -> Option<Expression> {
        children(self.syntax()).nth(1)
    }
}
