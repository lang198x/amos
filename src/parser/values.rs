//! What kind of value an expression gives, and which values a command takes.
//!
//! AMOS keeps the forms of a command in order. It takes the first that has the
//! same number of values, with the same commas and `To` between them. It stops
//! at the first value of the wrong type, even if a later form would fit.

use super::{Parser, Skip};
use crate::Span;
use crate::commands::{Command, Form};
use crate::kinds;

/// The type of a value. AMOS converts between the kinds of number itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Type {
    Number,
    Text,
    /// It cannot be known, so it fits anywhere.
    Unknown,
}

impl Type {
    /// The type of a variable, or of a function that the program defines.
    pub(crate) fn of_name(name: &str) -> Self {
        if name.ends_with('$') {
            Self::Text
        } else {
            Self::Number
        }
    }

    pub(crate) fn fits(self, wanted: Self) -> bool {
        self == wanted || self == Self::Unknown || wanted == Self::Unknown
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Text => "a string",
            _ => "a number",
        }
    }
}

/// The values that a program gives a command.
#[derive(Debug, Default)]
pub(crate) struct Given {
    pub(crate) values: Vec<(Type, Span)>,
    /// `,` or `t`, for `To`, after each value but the last.
    pub(crate) separators: Vec<u8>,
}

/// How values compare with one form.
enum Fit {
    Yes,
    No,
    /// The value at this place should be of this type.
    Wrong(usize, Type),
}

impl Given {
    fn fit(&self, form: &Form) -> Fit {
        let mut wanted = form.values().bytes();
        for (index, (found, _)) in self.values.iter().enumerate() {
            let kind = match wanted.next() {
                None => return Fit::No,
                Some(b'2') => Type::Text,
                Some(b'3') => Type::Unknown,
                Some(_) => Type::Number,
            };
            if !found.fits(kind) {
                return Fit::Wrong(index, kind);
            }
            if wanted.next() != self.separators.get(index).copied() {
                return Fit::No;
            }
        }
        if self.values.is_empty() && !form.values().is_empty() {
            Fit::No
        } else {
            Fit::Yes
        }
    }
}

impl Parser<'_> {
    /// Reads an expression that must be a number.
    pub(crate) fn number(&mut self) -> Result<(), Skip> {
        self.of_type(Type::Number)
    }

    /// Reads an expression that must be a string.
    pub(crate) fn text(&mut self) -> Result<(), Skip> {
        self.of_type(Type::Text)
    }

    /// Reads an expression of one type. The wrong type is reported, but the
    /// statement can go on.
    pub(crate) fn of_type(&mut self, wanted: Type) -> Result<(), Skip> {
        let (found, span) = self.measured(Self::expression)?;
        self.demand(found, wanted, &span);
        Ok(())
    }

    /// Reports a value of the wrong type. Returns whether it was right.
    pub(crate) fn demand(&mut self, found: Type, wanted: Type, span: &Span) -> bool {
        let fits = found.fits(wanted);
        if !fits {
            self.invalid(span, &format!("this must be {}", wanted.name()));
        }
        fits
    }

    /// Reads something, and gives its span too.
    pub(crate) fn measured<T>(
        &mut self,
        read: impl FnOnce(&mut Self) -> Result<T, Skip>,
    ) -> Result<(T, Span), Skip> {
        let start = self.here().start;
        let found = read(self)?;
        Ok((found, start..self.last_end().max(start)))
    }

    /// Whether a value is left out here. AMOS allows that before a comma, and
    /// straight after one.
    pub(crate) fn is_left_out(&self) -> bool {
        self.at(Command::COMMA)
            || self.before() == Some(crate::lexer::Kind::Command(Command::COMMA))
                && (self.at_statement_end()
                    || self.at(Command::TO)
                    || self.at(Command::RIGHT_BRACKET))
    }

    /// Reads values with commas between them, or `To` if that is allowed.
    pub(crate) fn values(&mut self, to: bool) -> Result<Given, Skip> {
        let mut given = Given::default();
        loop {
            given.values.push(self.measured(Self::expression)?);
            if self.eat(Command::COMMA) {
                given.separators.push(b',');
            } else if to && self.eat(Command::TO) {
                given.separators.push(b't');
            } else {
                return Ok(given);
            }
        }
    }

    /// Reads a variable or an item of an array.
    pub(crate) fn variable(&mut self) -> Result<(Type, Span), Skip> {
        if self.peek() != Some(crate::lexer::Kind::Name) {
            return Err(self.unexpected("a variable is missing"));
        }
        self.measured(|parser| parser.named(kinds::NAME, kinds::ARRAY_ITEM))
    }

    /// Reads a variable of one type.
    pub(crate) fn variable_of(&mut self, wanted: Type) -> Result<(), Skip> {
        let (found, span) = self.variable()?;
        self.demand(found, wanted, &span);
        Ok(())
    }

    /// Reads the comma that must come next.
    pub(crate) fn comma(&mut self) -> Result<(), Skip> {
        if self.eat(Command::COMMA) {
            Ok(())
        } else {
            Err(self.unexpected("a comma is missing"))
        }
    }

    /// Reads the `To` that must come next.
    pub(crate) fn to(&mut self) -> Result<(), Skip> {
        if self.eat(Command::TO) {
            Ok(())
        } else {
            Err(self.unexpected("To is missing"))
        }
    }

    /// Checks values against the forms of a command, which is at `span`.
    pub(crate) fn check_values(&mut self, forms: &[Form], given: &Given, span: &Span) {
        for form in forms {
            match given.fit(form) {
                Fit::Yes => return,
                Fit::No => {}
                Fit::Wrong(index, wanted) => {
                    let (found, value) = &given.values[index];
                    // A value that is left out has no text of its own.
                    let place = if value.is_empty() { span } else { value };
                    self.demand(*found, wanted, &place.clone());
                    return;
                }
            }
        }
        let name = self.source[span.clone()].trim_end().to_owned();
        let message = match given.values.len() {
            0 => format!("{name} needs a value"),
            _ if forms.iter().all(|form| form.values().is_empty()) => {
                format!("{name} takes no values")
            }
            1 => format!("{name} does not take one value"),
            _ => format!("{name} does not take these values"),
        };
        self.invalid(span, &message);
    }
}
