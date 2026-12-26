//! Views of expressions.

use lang198x_syntax::SyntaxToken;

use super::{View, children, kinds, listed, tokens, view, view_enum};

view_enum! {
    /// Anything that has a value.
    Expression {
        /// A number or a string.
        Literal(Literal),
        /// A variable.
        Name(Name),
        /// An item of an array.
        ArrayItem(ArrayItem),
        /// A function or a reserved variable.
        Function(Function),
        /// A function that the program defines.
        FnCall(FnCall),
        /// An expression in brackets.
        Paren(ParenExpr),
        /// A minus sign or `Not`, and what it applies to.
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

/// Gives a view a name and arguments.
macro_rules! called {
    ($name:ident, $kind:path) => {
        impl $name {
            /// Its name as written.
            #[must_use]
            pub fn name(&self) -> Option<SyntaxToken> {
                tokens(self.syntax()).find(|token| token.kind() == $kind)
            }

            /// Its arguments, if it has brackets.
            #[must_use]
            pub fn arguments(&self) -> Option<Arguments> {
                children(self.syntax()).next()
            }
        }
    };
}

view!(
    /// An item of an array, such as `A(1,2)`.
    ArrayItem,
    kinds::ARRAY_ITEM
);
called!(ArrayItem, kinds::IDENT);

view!(
    /// A function or a reserved variable, such as `Rnd(6)` or `X Mouse`.
    Function,
    kinds::FUNCTION
);
called!(Function, kinds::COMMAND);

view!(
    /// A call to a function that the program defines, such as `Fn AREA(2,3)`.
    FnCall,
    kinds::FN_CALL
);
called!(FnCall, kinds::IDENT);

view!(
    /// Arguments in their brackets.
    Arguments,
    kinds::ARGUMENTS
);

impl Arguments {
    /// Each argument in order, or `None` for one that is left out, as the first
    /// one is in `At(,5)`.
    #[must_use]
    pub fn values(&self) -> Vec<Option<Expression>> {
        listed(self.syntax())
    }
}

view!(
    /// An expression in brackets.
    ParenExpr,
    kinds::PAREN_EXPR
);

impl ParenExpr {
    /// The expression inside.
    #[must_use]
    pub fn inner(&self) -> Option<Expression> {
        children(self.syntax()).next()
    }
}

view!(
    /// A minus sign or `Not`, and what it applies to.
    ///
    /// A minus sign applies to one value, and `Not` to all of the expression
    /// after it.
    UnaryExpr,
    kinds::UNARY_EXPR
);

impl UnaryExpr {
    /// The minus sign, or `Not`.
    #[must_use]
    pub fn operator(&self) -> Option<SyntaxToken> {
        tokens(self.syntax()).next()
    }

    /// What it applies to.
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
