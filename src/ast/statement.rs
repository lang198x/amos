//! Views of statements.

use super::{Expression, Name, View, children, kinds, view, view_enum};

view!(
    /// A whole program.
    SourceFile,
    kinds::SOURCE_FILE
);

impl SourceFile {
    /// Its statements. Those inside a block belong to the block.
    pub fn statements(&self) -> impl Iterator<Item = Statement> + use<> {
        children(self.syntax())
    }
}

view_enum! {
    /// A statement.
    Statement {
        /// A value given to a name.
        Assignment(Assignment),
        /// An `If` block.
        If(IfBlock),
        /// `Cls`.
        Cls(Cls),
        /// `Print`.
        Print(Print),
        /// `Wait Key`.
        WaitKey(WaitKey),
        /// `End`.
        End(End),
        /// A statement that may call a procedure or an extension.
        Call(Call),
        /// A statement that this parser does not support yet.
        Unsupported(Unsupported),
    }
}

view!(
    /// A value given to a name, such as `A=1`.
    Assignment,
    kinds::ASSIGNMENT
);

impl Assignment {
    /// The name that takes the value.
    #[must_use]
    pub fn target(&self) -> Option<Name> {
        children(self.syntax()).next()
    }

    /// The value.
    #[must_use]
    pub fn value(&self) -> Option<Expression> {
        children(self.syntax()).nth(1)
    }
}

view!(
    /// An `If` block, up to and including its `End If`.
    IfBlock,
    kinds::IF_BLOCK
);

impl IfBlock {
    /// The condition.
    #[must_use]
    pub fn condition(&self) -> Option<Expression> {
        children(self.syntax()).next()
    }

    /// The statements inside.
    pub fn body(&self) -> impl Iterator<Item = Statement> + use<> {
        children(self.syntax())
    }
}

view!(
    /// `Cls`, with or without a colour.
    Cls,
    kinds::CLS
);

impl Cls {
    /// The colour, if there is one.
    #[must_use]
    pub fn colour(&self) -> Option<Expression> {
        children(self.syntax()).next()
    }
}

view!(
    /// `Print` and its value.
    Print,
    kinds::PRINT
);

impl Print {
    /// The value.
    #[must_use]
    pub fn value(&self) -> Option<Expression> {
        children(self.syntax()).next()
    }
}

view!(
    /// `Wait Key`.
    WaitKey,
    kinds::WAIT_KEY
);
view!(
    /// `End`.
    End,
    kinds::END
);
view!(
    /// A statement that may call a procedure or an extension.
    Call,
    kinds::CALL
);
view!(
    /// A statement that this parser does not support yet.
    Unsupported,
    kinds::UNSUPPORTED
);
