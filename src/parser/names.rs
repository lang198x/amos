//! Labels and procedures: where each is defined, and what refers to it.

use std::collections::HashMap;

use super::{Parser, Skip, Type};
use crate::Span;
use crate::commands::Command;
use crate::kinds;
use crate::lexer::Kind;

/// The labels of the main program or of one procedure.
#[derive(Debug, Default)]
pub(super) struct Labels {
    defined: HashMap<String, Span>,
    used: Vec<Span>,
}

/// The procedures of a program, and the calls to them.
#[derive(Debug, Default)]
pub(super) struct Procedures {
    /// The types of each one's parameters, or `None` if they could not be read.
    defined: HashMap<String, Option<Vec<Type>>>,
    /// Each call, with its arguments.
    calls: Vec<(Span, Vec<(Type, Span)>)>,
}

impl Parser<'_> {
    /// How AMOS compares names: capitals make no difference.
    fn key(&self, span: &Span) -> String {
        let name = self.source[span.clone()].trim_end_matches(':');
        name.to_ascii_lowercase()
    }

    pub(crate) fn same_name(&self, one: &Span, other: &Span) -> bool {
        self.key(one) == self.key(other)
    }

    /// The value of the whole number that comes next, or the largest there is
    /// if it does not fit.
    pub(crate) fn whole_number(&self) -> usize {
        let text = &self.source[self.here()];
        let digits: String = text.chars().filter(char::is_ascii_hexdigit).collect();
        let base = match text.as_bytes().first() {
            Some(b'$') => 16,
            Some(b'%') => 2,
            _ => 10,
        };
        usize::from_str_radix(&digits, base).unwrap_or(usize::MAX)
    }

    /// The type of the name that comes next.
    pub(crate) fn type_of_name(&self) -> Type {
        Type::of_name(&self.source[self.here()])
    }

    /// Reads the name of a parameter.
    pub(crate) fn parameter(&mut self) -> Result<Type, Skip> {
        if self.peek() != Some(Kind::Name) {
            return Err(self.unexpected("the name of a parameter is missing"));
        }
        let found = self.type_of_name();
        self.start(kinds::NAME);
        self.bump();
        self.finish();
        Ok(found)
    }

    /// Reads a label where it is defined.
    pub(super) fn label(&mut self) {
        let span = self.here();
        let key = self.key(&span);
        if self.labels.defined.insert(key, span.clone()).is_some() {
            self.invalid(&span, "this label is defined twice");
        }
        self.start(kinds::LABEL_DEF);
        self.bump();
        self.finish();
    }

    /// Reads a line number after `Then` or `Else`, which goes to that line.
    pub(crate) fn line_number(&mut self) {
        self.start(kinds::GOTO);
        self.label_use();
        self.finish();
    }

    fn label_use(&mut self) {
        let span = self.here();
        self.labels.used.push(span);
        self.start(kinds::LABEL_USE);
        self.bump();
        self.finish();
    }

    /// Reads where to go: a label, or an expression that gives its name.
    ///
    /// A name on its own is a label. With anything after it, it is a variable.
    pub(crate) fn target(&mut self) -> Result<(), Skip> {
        let is_label = self.peek() == Some(Kind::Name)
            && !self.source[self.here()].ends_with(['$', '#'])
            && matches!(
                self.second(),
                None | Some(
                    Kind::Newline
                        | Kind::Command(
                            Command::COLON
                                | Command::COMMA
                                | Command::THEN
                                | Command::ELSE
                                | Command::ELSE_IF
                        )
                )
            );
        if is_label {
            self.label_use();
            return Ok(());
        }
        self.expression().map(|_| ())
    }

    pub(crate) fn targets(&mut self) -> Result<(), Skip> {
        self.list(Self::target)
    }

    /// Reads one or more parts with commas between them.
    pub(crate) fn list(
        &mut self,
        mut part: impl FnMut(&mut Self) -> Result<(), Skip>,
    ) -> Result<(), Skip> {
        part(self)?;
        while self.eat(Command::COMMA) {
            part(self)?;
        }
        Ok(())
    }

    /// Reads a call to a procedure: its name, and any arguments in square
    /// brackets. `Proc` can come first.
    pub(crate) fn call(&mut self) -> Result<(), Skip> {
        self.start(kinds::CALL);
        self.eat(Command::PROC);
        let result = self.called();
        self.finish();
        result
    }

    fn called(&mut self) -> Result<(), Skip> {
        if self.peek() != Some(Kind::Name) {
            return Err(self.unexpected("the name of a procedure is missing"));
        }
        let name = self.here();
        self.bump();
        let mut given = Vec::new();
        if self.at(Command::LEFT_SQUARE) {
            self.start(kinds::ARGUMENTS);
            self.bump();
            let read = self
                .list(|parser| {
                    given.push(parser.measured(Self::expression)?);
                    Ok(())
                })
                .and_then(|()| self.close_square());
            self.finish();
            read?;
        }
        self.procedures.calls.push((name, given));
        Ok(())
    }

    pub(crate) fn close_square(&mut self) -> Result<(), Skip> {
        if self.eat(Command::RIGHT_SQUARE) {
            Ok(())
        } else {
            Err(self.unexpected("a closing square bracket is missing"))
        }
    }

    /// Records a procedure, and the types of its parameters if they are known.
    pub(crate) fn define_procedure(&mut self, name: &Span, parameters: Option<Vec<Type>>) {
        let key = self.key(name);
        if self.procedures.defined.insert(key, parameters).is_some() {
            self.invalid(name, "this procedure is defined twice");
        }
    }

    /// Runs `inside` with labels of its own, as each procedure has.
    pub(crate) fn with_own_labels(&mut self, inside: impl FnOnce(&mut Self)) {
        let labels = std::mem::take(&mut self.labels);
        let escaped = std::mem::take(&mut self.escaped);
        inside(self);
        self.find_labels();
        self.labels = labels;
        self.escaped = escaped;
    }

    /// Reports each label that is used but not defined.
    pub(super) fn find_labels(&mut self) {
        for span in std::mem::take(&mut self.labels.used) {
            if !self.includes && !self.labels.defined.contains_key(&self.key(&span)) {
                let message = format!("there is no label called {}", &self.source[span.clone()]);
                self.invalid(&span, &message);
            }
        }
    }

    /// Reports each call that does not fit a procedure of the program.
    pub(super) fn find_procedures(&mut self) {
        let defined = std::mem::take(&mut self.procedures.defined);
        for (span, given) in std::mem::take(&mut self.procedures.calls) {
            let name = &self.source[span.clone()];
            let message = match defined.get(&self.key(&span)) {
                None if !self.includes => format!("there is no procedure called {name}"),
                Some(Some(wanted)) if wanted.len() != given.len() => format!(
                    "{name} has {} parameters, but this gives it {}",
                    wanted.len(),
                    given.len()
                ),
                Some(Some(wanted)) => {
                    for ((found, value), wanted) in given.iter().zip(wanted) {
                        self.demand(*found, *wanted, value);
                    }
                    continue;
                }
                _ => continue,
            };
            self.invalid(&span, &message);
        }
    }
}
