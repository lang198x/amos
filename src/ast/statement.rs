//! Views of statements.

use super::{
    Expression, View, children, kinds, listed,
    structure::{
        Call, Data, DefFn, Dim, DoLoop, Every, Exit, ForLoop, Global, Gosub, Goto, LabelDef, On,
        OnBreak, OnError, OnMenu, Pop, PopProc, Procedure, RaiseError, Read, RepeatLoop, Restore,
        Resume, Return, Shared, Trap, WhileLoop,
    },
    view, view_enum,
};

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
        /// A value given to a variable.
        Assignment(Assignment),
        /// An `If` that goes on until its `End If`.
        IfBlock(IfBlock),
        /// An `If` with a `Then`.
        IfLine(IfLine),
        /// `Cls`.
        Cls(Cls),
        /// `Menu$` and the strings it takes.
        MenuText(MenuText),
        /// `Print`.
        Print(Print),
        /// `Wait Key`.
        WaitKey(WaitKey),
        /// `End`.
        End(End),
        /// A call to a procedure.
        Call(Call),
        /// `For` and its statements.
        ForLoop(ForLoop),
        /// `Repeat` and its statements.
        RepeatLoop(RepeatLoop),
        /// `While` and its statements.
        WhileLoop(WhileLoop),
        /// `Do` and its statements.
        DoLoop(DoLoop),
        /// `Exit` or `Exit If`.
        Exit(Exit),
        /// A label where it is defined.
        LabelDef(LabelDef),
        /// `Goto`, or a line number after `Then` or `Else`.
        Goto(Goto),
        /// `Gosub`.
        Gosub(Gosub),
        /// `Return`.
        Return(Return),
        /// `Pop`.
        Pop(Pop),
        /// `On` and a list.
        On(On),
        /// `On Error`.
        OnError(OnError),
        /// `On Break Proc`.
        OnBreak(OnBreak),
        /// `On Menu`.
        OnMenu(OnMenu),
        /// `Every`.
        Every(Every),
        /// `Resume`.
        Resume(Resume),
        /// `Error`.
        RaiseError(RaiseError),
        /// `Trap` and the statement after it.
        Trap(Trap),
        /// `Procedure` and its statements.
        Procedure(Procedure),
        /// `Pop Proc`.
        PopProc(PopProc),
        /// `Shared`.
        Shared(Shared),
        /// `Global`.
        Global(Global),
        /// `Dim`.
        Dim(Dim),
        /// `Data`.
        Data(Data),
        /// `Read`.
        Read(Read),
        /// `Restore`.
        Restore(Restore),
        /// `Def Fn`.
        DefFn(DefFn),
        /// A statement that this parser does not support yet.
        Unsupported(Unsupported),
    }
}

view!(
    /// A value given to a variable, such as `A=1` or `A(2)=1`, or to a reserved
    /// variable, such as `X Mouse=1`.
    Assignment,
    kinds::ASSIGNMENT
);

impl Assignment {
    /// What takes the value: a name, an array item or a reserved variable.
    #[must_use]
    pub fn target(&self) -> Option<Expression> {
        children(self.syntax()).next()
    }

    /// The value.
    #[must_use]
    pub fn value(&self) -> Option<Expression> {
        children(self.syntax()).nth(1)
    }
}

/// Gives a view a condition and the statements that depend on it.
macro_rules! conditional {
    ($name:ident) => {
        impl $name {
            /// The condition.
            #[must_use]
            pub fn condition(&self) -> Option<Expression> {
                children(self.syntax()).next()
            }

            /// The statements to run if the condition holds.
            pub fn body(&self) -> impl Iterator<Item = Statement> + use<> {
                children(self.syntax())
            }
        }
    };
}

view!(
    /// An `If` that goes on until its `End If`.
    IfBlock,
    kinds::IF_BLOCK
);
conditional!(IfBlock);

impl IfBlock {
    /// Each `Else If`, in order.
    pub fn else_ifs(&self) -> impl Iterator<Item = ElseIf> + use<> {
        children(self.syntax())
    }

    /// The `Else`, if there is one.
    #[must_use]
    pub fn otherwise(&self) -> Option<Else> {
        children(self.syntax()).next()
    }
}

view!(
    /// An `If` with a `Then`, which ends with its line.
    IfLine,
    kinds::IF_LINE
);
conditional!(IfLine);

impl IfLine {
    /// The `Else`, if there is one.
    #[must_use]
    pub fn otherwise(&self) -> Option<Else> {
        children(self.syntax()).next()
    }
}

view!(
    /// `Else If`, its condition and its statements.
    ElseIf,
    kinds::ELSE_IF
);
conditional!(ElseIf);

view!(
    /// `Else` and its statements.
    Else,
    kinds::ELSE
);

impl Else {
    /// The statements to run if no condition before it holds.
    pub fn body(&self) -> impl Iterator<Item = Statement> + use<> {
        children(self.syntax())
    }
}

view!(
    /// `Menu$` and the strings it takes, such as `Menu$(1,2)="Load"`.
    MenuText,
    kinds::MENU_TEXT
);

impl MenuText {
    /// `Menu$` with its item's numbers.
    #[must_use]
    pub fn target(&self) -> Option<Expression> {
        children(self.syntax()).next()
    }

    /// Each string in order, or `None` for one that is left out.
    #[must_use]
    pub fn strings(&self) -> Vec<Option<Expression>> {
        let mut strings = listed(self.syntax());
        // If the first string is left out, the target is in its place.
        if let Some(first) = strings.first_mut()
            && *first == self.target()
        {
            *first = None;
        }
        strings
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
    /// `Print` or `Print #`, and what it prints.
    Print,
    kinds::PRINT
);

impl Print {
    /// Its values, in order. The number of a file and any formats after `Using`
    /// are among them.
    pub fn values(&self) -> impl Iterator<Item = Expression> + use<> {
        children(self.syntax())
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
    /// A statement that this parser does not support yet.
    Unsupported,
    kinds::UNSUPPORTED
);
