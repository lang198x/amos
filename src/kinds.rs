//! The kinds of tokens and nodes in an AMOS syntax tree.
//!
//! Whitespace, newlines and comments use the kinds that every Lang198x language
//! shares, from [`SyntaxKind`]. Everything else is numbered here.

use lang198x_syntax::SyntaxKind;

const fn kind(offset: u16) -> SyntaxKind {
    match SyntaxKind::language(SyntaxKind::FIRST_LANGUAGE + offset) {
        Some(kind) => kind,
        None => panic!("language kinds start at SyntaxKind::FIRST_LANGUAGE"),
    }
}

/// Declares each kind as a constant, numbered in order, and the table of their
/// names, so that a kind and its name cannot drift apart.
macro_rules! kinds {
    ($($(#[$doc:meta])* $name:ident,)*) => {
        kinds!(@number 0u16; $($(#[$doc])* $name,)*);

        const NAMES: &[&str] = &[$(stringify!($name),)*];
    };
    (@number $n:expr; $(#[$doc:meta])* $name:ident, $($rest:tt)*) => {
        $(#[$doc])*
        pub const $name: SyntaxKind = kind($n);
        kinds!(@number $n + 1; $($rest)*);
    };
    (@number $n:expr;) => {};
}

kinds! {
    // Tokens.

    /// The name of a variable, an array or a procedure, with its type, such as
    /// `NAME$`.
    IDENT,
    /// A label where it is defined, with its colon, or a line number.
    LABEL,
    /// A line number after `Then` or `Else`.
    LABEL_REF,
    /// One of AMOS's commands or functions, such as `Print` or `X Mouse`.
    COMMAND,
    /// An operator, such as `+`, `<>` or `and`.
    OPERATOR,
    /// A whole number, such as `42`, `$2A` or `%101010`.
    INTEGER,
    /// A number with a decimal point or an exponent.
    DECIMAL,
    /// A string with its quotes.
    STRING,
    /// A string that its line ends before its closing quote.
    UNTERMINATED_STRING,
    /// `:`, between statements.
    COLON,
    /// `,`
    COMMA,
    /// `;`
    SEMICOLON,
    /// `#`, before a file's number.
    HASH,
    /// `(`
    L_PAREN,
    /// `)`
    R_PAREN,
    /// `[`
    L_BRACK,
    /// `]`
    R_BRACK,
    /// A control character, which a text listing cannot hold.
    CONTROL,

    // Nodes.

    /// The root, which covers the whole text.
    SOURCE_FILE,
    /// A value given to a variable, an array item or a reserved variable.
    ASSIGNMENT,
    /// An `If` that goes on until its `End If`.
    IF_BLOCK,
    /// An `If` with a `Then`, which ends with its line.
    IF_LINE,
    /// `Else If`, its condition and its statements.
    ELSE_IF,
    /// `Else` and its statements.
    ELSE,
    /// `Print` or `Print #`, and what it prints.
    PRINT,
    /// `Menu$` and the strings it takes.
    MENU_TEXT,
    /// An ordinary command and its values, such as `Ink 1,2`.
    COMMAND_STATEMENT,
    /// `End`.
    END,
    /// A call to a procedure, with or without `Proc`.
    CALL,
    /// A statement that this parser does not support yet.
    UNSUPPORTED,
    /// A number or a string.
    LITERAL,
    /// A variable.
    NAME,
    /// An item of an array.
    ARRAY_ITEM,
    /// A function or a reserved variable, with any arguments.
    FUNCTION,
    /// `Fn`, the name of a function that the program defines, and any arguments.
    FN_CALL,
    /// Arguments in their brackets, which are square for a procedure.
    ARGUMENTS,
    /// An expression in brackets.
    PAREN_EXPR,
    /// A minus sign or `Not`, and what it applies to.
    UNARY_EXPR,
    /// Two values with an operator between them.
    BINARY_EXPR,
    /// `For`, its statements and its `Next`.
    FOR_LOOP,
    /// `Next`, with or without the variable of its `For`.
    NEXT,
    /// `Repeat`, its statements and its `Until`.
    REPEAT_LOOP,
    /// `Until` and its condition.
    UNTIL,
    /// `While`, its condition, its statements and its `Wend`.
    WHILE_LOOP,
    /// `Do`, its statements and its `Loop`.
    DO_LOOP,
    /// `Exit` or `Exit If`.
    EXIT,
    /// A label where it is defined.
    LABEL_DEF,
    /// A label that something goes to.
    LABEL_USE,
    /// `Goto`, or a line number after `Then` or `Else`.
    GOTO,
    /// `Gosub`.
    GOSUB,
    /// `Return`.
    RETURN,
    /// `Pop`.
    POP,
    /// `On`, a value, and what to do for each.
    ON,
    /// `On Error`.
    ON_ERROR,
    /// `On Break Proc`.
    ON_BREAK,
    /// `On Menu`, and `On Menu On`, `On Menu Off` and `On Menu Del`.
    ON_MENU,
    /// `Every`, `Every On` or `Every Off`.
    EVERY,
    /// `Resume`, `Resume Next` or `Resume Label`.
    RESUME,
    /// `Error` and a number.
    RAISE_ERROR,
    /// `Trap` and the statement after it.
    TRAP,
    /// `Procedure`, its statements and its `End Proc`.
    PROCEDURE,
    /// The parameters of a procedure or a function, in their brackets.
    PARAMETERS,
    /// `End Proc`, with or without a value.
    END_PROC,
    /// `Pop Proc`, with or without a value.
    POP_PROC,
    /// `Shared` and its variables.
    SHARED,
    /// `Global` and its variables.
    GLOBAL,
    /// `Dim` and its arrays.
    DIM,
    /// `Data` and its values.
    DATA,
    /// `Read` and its variables.
    READ,
    /// `Restore`, with or without a label.
    RESTORE,
    /// `Def Fn` and what it works out.
    DEF_FN,
}

/// Returns the name of a kind, such as `"IF_BLOCK"`, or `None` for a number
/// that is not an AMOS kind.
#[must_use]
pub fn name(kind: SyntaxKind) -> Option<&'static str> {
    if let Some(name) = kind.shared_name() {
        return Some(name);
    }
    let index = kind.get().checked_sub(SyntaxKind::FIRST_LANGUAGE)?;
    NAMES.get(usize::from(index)).copied()
}
