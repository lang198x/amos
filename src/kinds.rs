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

    /// A word: a variable's name with its type, or part of a command.
    WORD,
    /// Decimal digits.
    INTEGER,
    /// A string with its quotes.
    STRING,
    /// A string that its line ends before its closing quote.
    UNTERMINATED_STRING,
    /// `:`, between statements.
    COLON,
    /// Any other character.
    SYMBOL,
    /// A control character, which a text listing cannot hold.
    CONTROL,

    // Nodes.

    /// The root, which covers the whole text.
    SOURCE_FILE,
    /// A value given to a name.
    ASSIGNMENT,
    /// An `If` block, up to and including its `End If`.
    IF_BLOCK,
    /// `Cls`, with or without a colour.
    CLS,
    /// `Print` and its value.
    PRINT,
    /// `Wait Key`.
    WAIT_KEY,
    /// `End`.
    END,
    /// A statement that may call a procedure or an extension.
    CALL,
    /// A statement that this parser does not support yet.
    UNSUPPORTED,
    /// A number or a string.
    LITERAL,
    /// A variable.
    NAME,
    /// A minus sign and the value after it.
    UNARY_EXPR,
    /// Two values with an operator between them.
    BINARY_EXPR,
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
