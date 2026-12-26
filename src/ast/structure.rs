//! Views of loops, jumps, labels, procedures and data.

use lang198x_syntax::SyntaxToken;

use super::{
    Arguments, Expression, Name, Statement, View, children, kinds, listed, tokens, view, view_enum,
};

/// Gives a view the statements that it holds.
macro_rules! body {
    ($name:ident) => {
        impl $name {
            /// The statements inside.
            pub fn body(&self) -> impl Iterator<Item = Statement> + use<> {
                children(self.syntax())
            }
        }
    };
}

/// Gives a view an optional value.
macro_rules! value {
    ($name:ident, $doc:literal) => {
        impl $name {
            #[doc = $doc]
            #[must_use]
            pub fn value(&self) -> Option<Expression> {
                children(self.syntax()).next()
            }
        }
    };
}

/// Gives a view the places that it can go to.
macro_rules! targets {
    ($name:ident) => {
        impl $name {
            /// Where it goes.
            pub fn targets(&self) -> impl Iterator<Item = Target> + use<> {
                children(self.syntax())
            }

            /// The procedures that it calls.
            pub fn calls(&self) -> impl Iterator<Item = Call> + use<> {
                children(self.syntax())
            }
        }
    };
}

view!(
    /// `For`, its statements and its `Next`.
    ForLoop,
    kinds::FOR_LOOP
);
body!(ForLoop);

impl ForLoop {
    /// The variable that counts, which can be an item of an array.
    #[must_use]
    pub fn variable(&self) -> Option<Expression> {
        children(self.syntax()).next()
    }

    /// The first value.
    #[must_use]
    pub fn from(&self) -> Option<Expression> {
        children(self.syntax()).nth(1)
    }

    /// The last value.
    #[must_use]
    pub fn to(&self) -> Option<Expression> {
        children(self.syntax()).nth(2)
    }

    /// How much to add each time, if it says.
    #[must_use]
    pub fn step(&self) -> Option<Expression> {
        children(self.syntax()).nth(3)
    }

    /// Its `Next`, unless that is missing.
    #[must_use]
    pub fn next(&self) -> Option<Next> {
        children(self.syntax()).next()
    }
}

view!(
    /// `Next`, with or without the variable of its `For`.
    Next,
    kinds::NEXT
);
value!(Next, "The variable, if it is there.");

view!(
    /// `Repeat`, its statements and its `Until`.
    RepeatLoop,
    kinds::REPEAT_LOOP
);
body!(RepeatLoop);

impl RepeatLoop {
    /// The condition that ends it.
    #[must_use]
    pub fn until(&self) -> Option<Expression> {
        let until = children::<Until>(self.syntax()).next()?;
        children(until.syntax()).next()
    }
}

view!(
    /// `Until` and its condition.
    Until,
    kinds::UNTIL
);
value!(Until, "The condition.");

view!(
    /// `While`, its condition, its statements and its `Wend`.
    WhileLoop,
    kinds::WHILE_LOOP
);
body!(WhileLoop);

impl WhileLoop {
    /// The condition that keeps it going.
    #[must_use]
    pub fn condition(&self) -> Option<Expression> {
        children(self.syntax()).next()
    }
}

view!(
    /// `Do`, its statements and its `Loop`.
    DoLoop,
    kinds::DO_LOOP
);
body!(DoLoop);

view!(
    /// `Exit` or `Exit If`.
    Exit,
    kinds::EXIT
);

impl Exit {
    fn has_condition(&self) -> bool {
        let first = tokens(self.syntax()).next();
        first.is_some_and(|token| token.text().to_ascii_lowercase().ends_with("if"))
    }

    /// The condition, if this is `Exit If`.
    #[must_use]
    pub fn condition(&self) -> Option<Expression> {
        children(self.syntax())
            .next()
            .filter(|_| self.has_condition())
    }

    /// How many loops to leave, if it says.
    #[must_use]
    pub fn loops(&self) -> Option<Expression> {
        children(self.syntax()).nth(usize::from(self.has_condition()))
    }
}

view!(
    /// A label where it is defined.
    LabelDef,
    kinds::LABEL_DEF
);

impl LabelDef {
    /// The label, with its colon if it has one.
    #[must_use]
    pub fn token(&self) -> Option<SyntaxToken> {
        tokens(self.syntax()).next()
    }
}

view!(
    /// A label that something goes to.
    LabelUse,
    kinds::LABEL_USE
);

impl LabelUse {
    /// The label.
    #[must_use]
    pub fn token(&self) -> Option<SyntaxToken> {
        tokens(self.syntax()).next()
    }
}

view_enum! {
    /// Where a jump goes.
    Target {
        /// A label.
        Label(LabelUse),
        /// An expression that gives the name of a label.
        Computed(Expression),
    }
}

view!(
    /// `Goto`, or a line number after `Then` or `Else`.
    Goto,
    kinds::GOTO
);

view!(
    /// `Gosub`.
    Gosub,
    kinds::GOSUB
);

/// Gives a view one place that it goes to.
macro_rules! target {
    ($name:ident) => {
        impl $name {
            /// Where it goes.
            #[must_use]
            pub fn target(&self) -> Option<Target> {
                children(self.syntax()).next()
            }
        }
    };
}
target!(Goto);
target!(Gosub);

view!(
    /// `Return`.
    Return,
    kinds::RETURN
);

view!(
    /// `Pop`.
    Pop,
    kinds::POP
);

view!(
    /// `On`, a value, and where to go or what to call for each.
    On,
    kinds::ON
);
value!(On, "The value that picks from the list.");

impl On {
    /// Where it goes, if it has `Goto` or `Gosub`.
    pub fn targets(&self) -> impl Iterator<Item = Target> + use<> {
        children(self.syntax()).skip(1)
    }

    /// The procedures that it calls, if it has `Proc`.
    pub fn calls(&self) -> impl Iterator<Item = Call> + use<> {
        children(self.syntax())
    }
}

view!(
    /// `On Error`.
    OnError,
    kinds::ON_ERROR
);
targets!(OnError);

view!(
    /// `On Break Proc`.
    OnBreak,
    kinds::ON_BREAK
);

impl OnBreak {
    /// The procedure that it calls.
    #[must_use]
    pub fn call(&self) -> Option<Call> {
        children(self.syntax()).next()
    }
}

view!(
    /// `On Menu`, and `On Menu On`, `On Menu Off` and `On Menu Del`.
    OnMenu,
    kinds::ON_MENU
);
targets!(OnMenu);

view!(
    /// `Every`, `Every On` or `Every Off`.
    Every,
    kinds::EVERY
);
value!(
    Every,
    "How often it happens, unless this is `Every On` or `Every Off`."
);

impl Every {
    /// Where it goes, if it has `Gosub`.
    #[must_use]
    pub fn target(&self) -> Option<Target> {
        children(self.syntax()).nth(1)
    }

    /// The procedure that it calls, if it has `Proc`.
    #[must_use]
    pub fn call(&self) -> Option<Call> {
        children(self.syntax()).next()
    }
}

view!(
    /// `Resume`, `Resume Next` or `Resume Label`.
    Resume,
    kinds::RESUME
);
target!(Resume);

view!(
    /// `Error` and a number.
    RaiseError,
    kinds::RAISE_ERROR
);
value!(RaiseError, "The number of the error.");

view!(
    /// `Trap` and the statement after it.
    Trap,
    kinds::TRAP
);

impl Trap {
    /// The statement whose error it catches.
    #[must_use]
    pub fn statement(&self) -> Option<Statement> {
        children(self.syntax()).next()
    }
}

view!(
    /// A call to a procedure, with or without `Proc`.
    Call,
    kinds::CALL
);

impl Call {
    /// The procedure's name.
    #[must_use]
    pub fn name(&self) -> Option<SyntaxToken> {
        tokens(self.syntax()).find(|token| token.kind() == kinds::IDENT)
    }

    /// Its arguments, if it has brackets.
    #[must_use]
    pub fn arguments(&self) -> Option<Arguments> {
        children(self.syntax()).next()
    }
}

view!(
    /// `Procedure`, its statements and its `End Proc`.
    Procedure,
    kinds::PROCEDURE
);
body!(Procedure);

impl Procedure {
    /// Its name.
    #[must_use]
    pub fn name(&self) -> Option<SyntaxToken> {
        tokens(self.syntax()).find(|token| token.kind() == kinds::IDENT)
    }

    /// Its parameters, in order.
    #[must_use]
    pub fn parameters(&self) -> Vec<Name> {
        parameters(self)
    }

    /// Its `End Proc`, unless that is missing.
    #[must_use]
    pub fn end(&self) -> Option<EndProc> {
        children(self.syntax()).next()
    }
}

fn parameters(view: &impl View) -> Vec<Name> {
    let brackets = children::<Parameters>(view.syntax()).next();
    brackets.map_or_else(Vec::new, |brackets| children(brackets.syntax()).collect())
}

view!(
    /// The parameters of a procedure or a function, in their brackets.
    Parameters,
    kinds::PARAMETERS
);

view!(
    /// `End Proc`, with or without a value.
    EndProc,
    kinds::END_PROC
);
value!(EndProc, "The value that it gives back, if any.");

view!(
    /// `Pop Proc`, with or without a value.
    PopProc,
    kinds::POP_PROC
);
value!(PopProc, "The value that it gives back, if any.");

/// Gives a view its variables.
macro_rules! variables {
    ($name:ident) => {
        impl $name {
            /// Its variables and arrays, in order.
            pub fn variables(&self) -> impl Iterator<Item = Expression> + use<> {
                children(self.syntax())
            }
        }
    };
}

view!(
    /// `Shared` and its variables.
    Shared,
    kinds::SHARED
);
variables!(Shared);

view!(
    /// `Global` and its variables.
    Global,
    kinds::GLOBAL
);
variables!(Global);

view!(
    /// `Dim` and its arrays.
    Dim,
    kinds::DIM
);
variables!(Dim);

view!(
    /// `Read` and its variables.
    Read,
    kinds::READ
);
variables!(Read);

view!(
    /// `Data` and its values.
    Data,
    kinds::DATA
);

impl Data {
    /// Each value in order, or `None` for one that is left out.
    #[must_use]
    pub fn values(&self) -> Vec<Option<Expression>> {
        // The word `Data` counts as the end of a value that is not there.
        listed(self.syntax()).split_off(1)
    }
}

view!(
    /// `Restore`, with or without a label.
    Restore,
    kinds::RESTORE
);
target!(Restore);

view!(
    /// `Def Fn` and what it works out.
    DefFn,
    kinds::DEF_FN
);
value!(DefFn, "What it works out.");

impl DefFn {
    /// Its name.
    #[must_use]
    pub fn name(&self) -> Option<SyntaxToken> {
        tokens(self.syntax()).find(|token| token.kind() == kinds::IDENT)
    }

    /// Its parameters, in order.
    #[must_use]
    pub fn parameters(&self) -> Vec<Name> {
        parameters(self)
    }
}
