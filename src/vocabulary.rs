//! What a host needs to describe commands: their names, and their values.
//!
//! Source: AMOS's own table, through `format198x-commodore-amiga-amos`. The
//! table gives a type to each value, but no name.

use crate::Edition;
use crate::commands::{Command, Commands, Form};
use crate::instructions;

/// The type of a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ValueType {
    /// A whole number or a decimal. AMOS converts between them itself.
    Number,
    /// A string.
    Text,
    /// Either of them.
    Any,
}

impl ValueType {
    const fn of(letter: u8) -> Option<Self> {
        match letter {
            b'2' => Some(Self::Text),
            b'3' => Some(Self::Any),
            b'0'..=b'9' => Some(Self::Number),
            _ => None,
        }
    }
}

/// What goes between two values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Separator {
    /// `,`
    Comma,
    /// `To`
    To,
}

/// One way to use a command.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Signature {
    gives: Option<ValueType>,
    values: Vec<ValueType>,
    separators: Vec<Separator>,
}

impl Signature {
    /// Reads a form from AMOS's table. A few entries there can never fit what a
    /// program gives, and those have no signature.
    fn new(form: Form) -> Option<Self> {
        let mut signature = Self {
            gives: form.gives().and_then(ValueType::of),
            values: Vec::new(),
            separators: Vec::new(),
        };
        for (index, letter) in form.values().bytes().enumerate() {
            match letter {
                b',' if index % 2 == 1 => signature.separators.push(Separator::Comma),
                b't' if index % 2 == 1 => signature.separators.push(Separator::To),
                _ if index % 2 == 0 => signature.values.push(ValueType::of(letter)?),
                _ => return None,
            }
        }
        Some(signature)
    }

    /// The type of value that it gives, or `None` for a statement.
    #[must_use]
    pub const fn gives(&self) -> Option<ValueType> {
        self.gives
    }

    /// The type of each value that it takes, in order.
    #[must_use]
    pub fn values(&self) -> &[ValueType] {
        &self.values
    }

    /// What goes after each value but the last.
    #[must_use]
    pub fn separators(&self) -> &[Separator] {
        &self.separators
    }
}

/// Whether a command can be used in one place, and what it takes there.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Usage {
    /// It cannot be used there.
    No,
    /// It takes the values of one of these, in AMOS's order.
    Signatures(Vec<Signature>),
    /// It can be used there, but AMOS's table does not say what it takes.
    /// `Input` and `Varptr` are examples.
    OwnRules,
}

impl Usage {
    /// Its signatures. There are none if it has rules of its own.
    #[must_use]
    pub fn signatures(&self) -> &[Signature] {
        match self {
            Self::Signatures(signatures) => signatures,
            Self::No | Self::OwnRules => &[],
        }
    }
}

/// A command, function, reserved variable or other word of AMOS.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CommandInfo {
    name: String,
    extension: Option<u8>,
    statement: Usage,
    value: Usage,
    settable: bool,
}

impl CommandInfo {
    pub(crate) fn new(commands: &Commands, command: Command) -> Self {
        Self {
            name: commands.name(command),
            extension: command.extension(),
            statement: statement(commands, command),
            value: value(commands, command),
            settable: command.is_reserved_variable(),
        }
    }

    /// Its name as AMOS shows it, such as `Screen Open`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The usual slot of the extension that it is from, or `None` if it is part
    /// of AMOS itself.
    #[must_use]
    pub const fn extension(&self) -> Option<u8> {
        self.extension
    }

    /// How it is used at the start of a statement.
    #[must_use]
    pub const fn statement(&self) -> &Usage {
        &self.statement
    }

    /// How it is used in an expression.
    #[must_use]
    pub const fn value(&self) -> &Usage {
        &self.value
    }

    /// Whether a program can set it with `=`, as it can `X Mouse`.
    #[must_use]
    pub const fn is_settable(&self) -> bool {
        self.settable
    }
}

/// Lists the commands of an edition, in order of their names.
///
/// They are the ones that [`parse`](crate::parse) knows in plain text: those of
/// AMOS itself, and of the extensions supplied with AMOS Professional. Words
/// that only join the parts of another command, such as `Then` and `Mod`, are
/// here too, with [`Usage::No`] in both places. Punctuation is not.
///
/// Building the list takes a moment, so keep it if you need it often.
///
/// ```
/// use lang198x_amos::{Edition, commands};
///
/// let all = commands(Edition::AmosPro);
/// let ink = all.iter().find(|command| command.name() == "Ink").expect("Pro has Ink");
/// let most = ink.statement().signatures().iter().map(|form| form.values().len()).max();
/// assert_eq!(most, Some(3));
/// ```
#[must_use]
pub fn commands(edition: Edition) -> Vec<CommandInfo> {
    let commands = Commands::new(edition);
    let mut found: Vec<_> = commands
        .iter()
        .filter(|(name, _)| {
            name.trim_start()
                .starts_with(|c: char| c.is_ascii_alphabetic())
        })
        .map(|(_, command)| CommandInfo::new(&commands, command))
        .collect();
    // One name can have several codes. The sort keeps AMOS's own commands
    // before those of an extension, as AMOS does.
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found.dedup_by(|later, first| later.name == first.name);
    found
}

/// How a command is used at the start of a statement.
pub(crate) fn statement(commands: &Commands, command: Command) -> Usage {
    if instructions::special(command).is_some()
        || command.ends_block()
        || matches!(command, Command::INCLUDE | Command::REM)
    {
        Usage::OwnRules
    } else if command.is_word()
        && !command.is_reserved_variable()
        && commands.is_instruction(command)
    {
        signatures(commands, command, true)
    } else {
        Usage::No
    }
}

/// How a command is used in an expression.
pub(crate) fn value(commands: &Commands, command: Command) -> Usage {
    match command {
        Command::VARPTR
        | Command::MATCH
        | Command::ARRAY
        | Command::MENU_TEXT
        | Command::X_MENU
        | Command::Y_MENU
        | Command::FN => Usage::OwnRules,
        // AMOS's table says that these take numbers, but its checker accepts
        // two strings.
        Command::MIN | Command::MAX if commands.compare_text() => {
            Usage::Signatures(vec![Signature {
                gives: Some(ValueType::Any),
                values: vec![ValueType::Any; 2],
                separators: vec![Separator::Comma],
            }])
        }
        _ if command.is_word() && commands.gives_value(command) => {
            signatures(commands, command, false)
        }
        _ => Usage::No,
    }
}

fn signatures(commands: &Commands, command: Command, statement: bool) -> Usage {
    let forms = commands.forms(command).into_iter();
    let forms = forms.filter(|form| form.is_instruction() == statement);
    Usage::Signatures(forms.filter_map(Signature::new).collect())
}
