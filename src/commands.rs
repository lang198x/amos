//! AMOS's command names, and how it finds them in a line.
//!
//! Source: `Tokenise` in AMOS Professional's editor, `+Edit.s`, in the
//! publisher's released source.

use format198x_commodore_amiga_amos::{
    Command as Entry, EXTENSIONS, Edition, Extension, OTHER_EXTENSIONS, parameters,
};

/// One of the ways to use a command, in the notation of AMOS's table.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Form(&'static str);

impl Form {
    pub(crate) fn is_instruction(self) -> bool {
        self.0.starts_with('I')
    }

    fn is_reserved_variable(self) -> bool {
        self.0.starts_with('V')
    }

    /// The letter for the type of value that it gives.
    pub(crate) fn gives(self) -> Option<u8> {
        let letters = self.0.strip_prefix('V').unwrap_or(self.0);
        letters.bytes().next()
    }

    /// The values that it takes, and what goes between them.
    pub(crate) fn values(self) -> &'static str {
        let after = if self.0.starts_with('V') { 2 } else { 1 };
        self.0.get(after..).unwrap_or_default()
    }
}

/// Which command a word is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Command {
    /// The slot of the extension that has it. AMOS itself is 0.
    slot: u8,
    code: u16,
}

macro_rules! built_in {
    ($($name:ident = $code:literal,)*) => {
        $(pub(crate) const $name: Self = Self { slot: 0, code: $code };)*
    };
}

impl Command {
    built_in! {
        COLON = 0x0054,
        COMMA = 0x005C,
        SEMICOLON = 0x0064,
        HASH = 0x006C,
        LEFT_BRACKET = 0x0074,
        RIGHT_BRACKET = 0x007C,
        LEFT_SQUARE = 0x0084,
        RIGHT_SQUARE = 0x008C,
        TO = 0x0094,
        NOT = 0x009C,
        DEF_FN = 0x00B0,
        FN = 0x00BC,
        RESUME_NEXT = 0x00E0,
        ON_MENU_DEL = 0x0168,
        ON_MENU_ON = 0x017A,
        ON_MENU_OFF = 0x018A,
        EVERY_ON = 0x019C,
        EVERY_OFF = 0x01AA,
        FOR = 0x023C,
        NEXT = 0x0246,
        REPEAT = 0x0250,
        UNTIL = 0x025C,
        WHILE = 0x0268,
        WEND = 0x0274,
        DO = 0x027E,
        LOOP = 0x0286,
        EXIT_IF = 0x0290,
        EXIT = 0x029E,
        GOTO = 0x02A8,
        GOSUB = 0x02B2,
        IF = 0x02BE,
        THEN = 0x02C6,
        ELSE = 0x02D0,
        END_IF = 0x02DA,
        ON_ERROR = 0x02E6,
        ON_BREAK_PROC = 0x02F4,
        ON_MENU = 0x0308,
        ON = 0x0316,
        RESUME_LABEL = 0x031E,
        RESUME = 0x0330,
        POP_PROC = 0x033C,
        EVERY = 0x034A,
        STEP = 0x0356,
        RETURN = 0x0360,
        POP = 0x036C,
        PROCEDURE = 0x0376,
        PROC = 0x0386,
        END_PROC = 0x0390,
        SHARED = 0x039E,
        GLOBAL = 0x03AA,
        END = 0x03B6,
        ERROR = 0x03EE,
        DATA = 0x0404,
        READ = 0x040E,
        RESTORE = 0x0418,
        PRINT_TO_FILE = 0x046A,
        PRINT = 0x0476,
        USING = 0x04A6,
        DIM = 0x0640,
        REM = 0x064A,
        AS = 0x01E6,
        CALL = 0x01EE,
        MENU_TEXT = 0x0964,
        VARPTR = 0x0614,
        MATCH = 0x0662,
        MIN = 0x06EA,
        MAX = 0x06F6,
        X_MENU = 0x0832,
        Y_MENU = 0x0840,
        ADD = 0x0458,
        CHANNEL = 0x1F94,
        DEC = 0x044E,
        DEFAULT_PALETTE = 0x0CD8,
        FADE = 0x0DFE,
        FIELD = 0x1948,
        FOLLOW = 0x00D4,
        INC = 0x0444,
        INPUT = 0x04D0,
        INPUT_FROM_FILE = 0x04B2,
        LEFT_TEXT = 0x0528,
        LINE_INPUT = 0x04DC,
        LINE_INPUT_FROM_FILE = 0x04BE,
        LPRINT = 0x0482,
        MENU_ACTIVE = 0x08EA,
        MENU_BAR = 0x0862,
        MENU_CALLED = 0x0934,
        MENU_DEL = 0x0956,
        MENU_INACTIVE = 0x08FC,
        MENU_ITEM_MOVABLE = 0x08BA,
        MENU_ITEM_STATIC = 0x08D2,
        MENU_KEY = 0x084E,
        MENU_LINE = 0x0872,
        MENU_LINK = 0x0924,
        MENU_MOVABLE = 0x0894,
        MENU_ONCE = 0x0946,
        MENU_SEPARATE = 0x0910,
        MENU_STATIC = 0x08A8,
        MENU_TLINE = 0x0882,
        MID_TEXT = 0x050E,
        PALETTE = 0x0CFC,
        POLYGON = 0x0EBA,
        POLYLINE = 0x0EAC,
        RIGHT_TEXT = 0x0536,
        SET_BUFFER = 0x04FE,
        SET_MENU = 0x081E,
        SET_STACK = 0x2B9E,
        SORT = 0x0658,
        SWAP = 0x00A6,
        SPRITE = 0x1A94,
        BOB = 0x1B9E,
        RAINBOW = 0x0DDC,
        SCREEN_DISPLAY = 0x0A18,
        SCREEN_OFFSET = 0x0A36,
        SCREEN_SIZE = 0x0A4E,
        TRAP = 0x259A,
        ELSE_IF = 0x25A4,
        INCLUDE = 0x25B2,
        ARRAY = 0x25C0,
        EQUALS = 0xFFA2,
        PLUS = 0xFFC0,
        MINUS = 0xFFCA,
    }

    /// The code of the first operator, `xor`. Every operator comes after it.
    const FIRST_OPERATOR: u16 = 0xFF3E;

    /// The code of the first comparison, `<>`.
    const FIRST_COMPARISON: u16 = 0xFF66;

    /// An operator's priority. AMOS works out the higher of two first, and no
    /// two operators are the same.
    pub(crate) const fn priority(self) -> Option<u16> {
        if self.slot == 0 && self.code >= Self::FIRST_OPERATOR {
            Some(self.code)
        } else {
            None
        }
    }

    /// The usual slot of the extension that has it, if one does.
    pub(crate) const fn extension(self) -> Option<u8> {
        match self.slot {
            0 => None,
            slot => Some(slot),
        }
    }

    fn parameters(self) -> &'static str {
        parameters(self.slot, self.code).unwrap_or_default()
    }

    /// Whether it can stand on its own. Punctuation cannot, and nor can a word
    /// that only joins the parts of another command.
    pub(crate) const fn is_word(self) -> bool {
        self.priority().is_none()
            && !matches!(
                self,
                Self::COLON
                    | Self::COMMA
                    | Self::SEMICOLON
                    | Self::HASH
                    | Self::LEFT_BRACKET
                    | Self::RIGHT_BRACKET
                    | Self::LEFT_SQUARE
                    | Self::RIGHT_SQUARE
                    | Self::TO
                    | Self::AS
                    | Self::USING
                    | Self::STEP
                    | Self::THEN
                    | Self::ELSE
                    | Self::ELSE_IF
            )
    }

    /// Whether it is an operator that compares two values. These come between
    /// `and` and `+` in AMOS's table.
    pub(crate) fn is_comparison(self) -> bool {
        self.priority()
            .is_some_and(|code| (Self::FIRST_COMPARISON..Self::PLUS.code).contains(&code))
    }

    /// Whether it ends a block, or a part of one.
    pub(crate) const fn ends_block(self) -> bool {
        matches!(
            self,
            Self::ELSE
                | Self::ELSE_IF
                | Self::END_IF
                | Self::END_PROC
                | Self::LOOP
                | Self::NEXT
                | Self::UNTIL
                | Self::WEND
        )
    }

    /// Whether it is a reserved variable, which a program can set.
    pub(crate) fn is_reserved_variable(self) -> bool {
        self.parameters().starts_with('V')
    }
}

/// The commands of one edition, with the extensions that AMOS Professional
/// supplies, in their usual slots.
pub(crate) struct Commands {
    edition: Edition,
    operators: Vec<(&'static str, Command)>,
    /// The rest by their first letter, in the order AMOS looks for them.
    /// Punctuation comes last.
    words: [Vec<(&'static str, Command)>; 27],
}

impl Commands {
    pub(crate) fn new(edition: Edition) -> Self {
        Self::build(edition, edition.commands(), &[])
    }

    /// Every edition's commands, by the names that this one gives them.
    ///
    /// A saved program can hold a command that `edition` does not have. It is
    /// one command all the same. It can also hold commands from extensions that
    /// were sold separately. In plain text, their names could be the program's
    /// own, so `new` leaves them out.
    pub(crate) fn all(edition: Edition) -> Self {
        let later = Edition::AmosPro.commands();
        let later = later.filter(|command| !edition.has_command(command.code));
        Self::build(edition, edition.commands().chain(later), OTHER_EXTENSIONS)
    }

    /// Every name and its command, with AMOS's own before those of extensions
    /// that start with the same letter.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&'static str, Command)> {
        self.operators
            .iter()
            .chain(self.words.iter().flatten())
            .copied()
    }

    /// Whether `Min` and `Max` can compare strings.
    pub(crate) fn compare_text(&self) -> bool {
        self.edition != Edition::Amos
    }

    /// Whether these are the commands of AMOS Professional.
    pub(crate) fn are_professional(&self) -> bool {
        self.edition == Edition::AmosPro
    }

    fn build(
        edition: Edition,
        built_in: impl Iterator<Item = &'static Entry<'static>>,
        others: &'static [Extension<'static>],
    ) -> Self {
        let built_in = built_in.map(|command| (command.name, command.code, 0));
        let extensions = EXTENSIONS.iter().chain(others).flat_map(|extension| {
            let commands = extension.commands.iter();
            commands.map(|command| (command.name, command.code, extension.slot))
        });
        let mut commands = Self {
            edition,
            operators: Vec::new(),
            words: std::array::from_fn(|_| Vec::new()),
        };
        for (name, code, slot) in built_in.chain(extensions) {
            let command = Command { slot, code };
            let list = if command.priority().is_some() {
                &mut commands.operators
            } else {
                &mut commands.words[place(name.trim_start().bytes().next())]
            };
            list.push((name, command));
        }
        commands
    }

    /// Finds the command that `text` starts with, and how long it is there.
    ///
    /// AMOS tries the operators first, and takes the first that fits. Then it
    /// takes the longest command that fits. It does not look for the end of a
    /// word, so `Printer` is `Print` and a variable called `ER`.
    pub(crate) fn find(&self, text: &str) -> Option<(Command, usize)> {
        let text = text.as_bytes();
        if let Some(after) = text.strip_prefix(b"?") {
            let spaces = after.iter().take_while(|&&byte| is_space(byte)).count();
            return Some(match after.get(spaces) {
                Some(b'#') => (Command::PRINT_TO_FILE, spaces + 2),
                _ => (Command::PRINT, 1),
            });
        }
        let found = |&(name, command): &(&str, Command)| {
            matched(name.trim_start().as_bytes(), text).map(|len| (command, len))
        };
        if let Some(operator) = self.operators.iter().find_map(found) {
            return Some(operator);
        }
        let mut best: Option<(&str, (Command, usize))> = None;
        for entry in &self.words[place(text.first().copied())] {
            if let Some(this) = found(entry)
                && best.is_none_or(|(name, _)| entry.0.len() > name.len())
            {
                best = Some((entry.0, this));
            }
        }
        best.map(|(_, found)| found)
    }

    /// The command's name as AMOS shows it, such as `Screen Open`.
    pub(crate) fn name(&self, command: Command) -> String {
        let all = self.operators.iter().chain(self.words.iter().flatten());
        let name = all
            .filter(|(_, other)| *other == command)
            .map(|(name, _)| *name)
            .next()
            .unwrap_or_default();
        let words = name.split_whitespace().map(|word| {
            let mut letters = word.chars();
            let first = letters.next().map(|letter| letter.to_ascii_uppercase());
            first.into_iter().chain(letters).collect::<String>()
        });
        words.collect::<Vec<_>>().join(" ")
    }

    /// Every way to use a command, in AMOS's order. One name can have several
    /// codes, and AMOS takes whichever fits.
    pub(crate) fn forms(&self, command: Command) -> Vec<Form> {
        let all = || self.words.iter().flatten();
        let Some((name, _)) = all().find(|(_, other)| *other == command) else {
            return Vec::new();
        };
        let same = all().filter(|(other, found)| other == name && found.slot == command.slot);
        let forms = same.filter_map(|(_, found)| parameters(found.slot, found.code));
        forms.map(Form).collect()
    }

    /// Whether the command can start a statement, by AMOS's table.
    pub(crate) fn is_instruction(&self, command: Command) -> bool {
        self.forms(command).iter().any(|form| form.is_instruction())
    }

    /// Whether the command gives a value.
    pub(crate) fn gives_value(&self, command: Command) -> bool {
        let forms = self.forms(command);
        forms
            .iter()
            .any(|form| matches!(form.gives(), Some(b'0'..=b'9')) || form.is_reserved_variable())
    }
}

/// Which list of words holds the names that start with this character.
fn place(first: Option<u8>) -> usize {
    match first.map(|first| first.to_ascii_lowercase()) {
        Some(letter @ b'a'..=b'z') => usize::from(letter - b'a'),
        _ => 26,
    }
}

/// Whether AMOS reads this as a space. When it loads a text listing, it turns
/// each tab into one.
pub(crate) const fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t')
}

/// How much of `text` the command `name` takes, if `text` starts with it.
///
/// A space inside a name can be left out, but there cannot be two. A space at
/// its end is only for show.
fn matched(name: &[u8], text: &[u8]) -> Option<usize> {
    let (last, start) = name.split_last()?;
    let mut at = 0;
    for &wanted in start {
        let next = text.get(at).map(u8::to_ascii_lowercase);
        if next == Some(wanted) || wanted == b' ' && next == Some(b'\t') {
            at += 1;
        } else if wanted != b' ' {
            return None;
        }
    }
    if *last == b' ' {
        return Some(at);
    }
    (text.get(at).map(u8::to_ascii_lowercase) == Some(*last)).then_some(at + 1)
}
