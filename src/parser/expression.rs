//! Reading expressions, as AMOS's `New_Evalue` and `Ver_Evalue` do.
//!
//! Every operator has its own priority, so `7*3/2` is `7*(3/2)`. An operator
//! that comes twice is worked out from left to right.

use super::values::Given;
use super::{Parser, Skip, Type};
use crate::Span;
use crate::commands::Command;
use crate::kinds;
use crate::lexer::Kind;

impl Parser<'_> {
    /// Reads an expression, and says what type of value it gives.
    pub(crate) fn expression(&mut self) -> Result<Type, Skip> {
        self.above(0)
    }

    /// Reads a value, and every operator after it with a priority above
    /// `lowest`.
    fn above(&mut self, lowest: u16) -> Result<Type, Skip> {
        self.deeper(|parser| {
            let start = parser.checkpoint();
            let (mut left, mut left_span) = parser.measured(Self::operand)?;
            while let Some(Kind::Command(command)) = parser.peek()
                && let Some(priority) = command.priority()
                && priority > lowest
            {
                parser.tree.start_node_at(start, kinds::BINARY_EXPR);
                parser.bump();
                let right = parser.measured(|parser| parser.above(priority));
                parser.finish();
                let (right, right_span) = right?;
                left = parser.combine(command, (left, &left_span), (right, &right_span));
                left_span.end = right_span.end;
            }
            Ok(left)
        })
    }

    /// The type that an operator gives. Both values must be of one type, and
    /// only `+`, `-` and comparisons work on strings.
    fn combine(
        &mut self,
        operator: Command,
        (left, left_span): (Type, &Span),
        (right, right_span): (Type, &Span),
    ) -> Type {
        if operator.is_comparison() || operator == Command::PLUS || operator == Command::MINUS {
            self.demand(right, left, right_span);
            let compares = operator.is_comparison();
            return if compares { Type::Number } else { left };
        }
        let left = self.demand(left, Type::Number, left_span);
        let right = self.demand(right, Type::Number, right_span);
        // One report is enough, so what was wrong here fits anywhere.
        if left && right {
            Type::Number
        } else {
            Type::Unknown
        }
    }

    fn operand(&mut self) -> Result<Type, Skip> {
        match self.peek() {
            Some(Kind::Command(Command::MINUS)) => {
                self.start(kinds::UNARY_EXPR);
                self.bump();
                let value = if self.at(Command::MINUS) {
                    Err(self.unexpected("a value can have only one minus sign"))
                } else if self.is_left_out() {
                    Err(self.unexpected("a value is missing"))
                } else {
                    self.value()
                };
                self.finish();
                value
            }
            _ => self.value(),
        }
    }

    /// Reads a value without a sign. One that is left out counts as a number.
    fn value(&mut self) -> Result<Type, Skip> {
        if self.is_left_out() {
            return Ok(Type::Number);
        }
        match self.peek() {
            Some(
                kind @ (Kind::Integer
                | Kind::Decimal
                | Kind::Text
                | Kind::TooLarge
                | Kind::OpenText),
            ) => {
                self.start(kinds::LITERAL);
                self.bump();
                self.finish();
                Ok(match kind {
                    Kind::Text | Kind::OpenText => Type::Text,
                    _ => Type::Number,
                })
            }
            Some(Kind::Name) => self.named(kinds::NAME, kinds::ARRAY_ITEM),
            Some(Kind::Command(Command::LEFT_BRACKET)) => {
                self.start(kinds::PAREN_EXPR);
                self.bump();
                let inside = self.expression();
                let inside = inside.and_then(|found| self.close().map(|()| found));
                self.finish();
                inside
            }
            Some(Kind::Command(Command::NOT)) => {
                self.start(kinds::UNARY_EXPR);
                self.bump();
                let mut value = self.number();
                // `Not` takes all that is left, and AMOS cannot then close the
                // bracket. All three editions refuse `(Not A)`.
                if value.is_ok() && self.at(Command::RIGHT_BRACKET) {
                    value = Err(self.unexpected("AMOS cannot close a bracket after Not"));
                }
                self.finish();
                value.map(|()| Type::Number)
            }
            Some(Kind::Command(Command::FN)) => {
                self.start(kinds::FN_CALL);
                self.bump();
                let call = if self.peek() == Some(Kind::Name) {
                    let found = self.type_of_name();
                    self.bump();
                    self.arguments_if_any(false).map(|_| found)
                } else {
                    Err(self.unexpected("the name of a function is missing"))
                };
                self.finish();
                call
            }
            Some(Kind::Command(command)) if self.commands.gives_value(command) => self.function(),
            Some(Kind::Command(command)) if command.is_word() => {
                let message = format!("{} does not give a value", self.next_name());
                Err(self.unexpected(&message))
            }
            _ => Err(self.unexpected("a value is missing")),
        }
    }

    /// Reads a name, as `item` if it has arguments and `plain` if not.
    pub(crate) fn named(
        &mut self,
        plain: lang198x_syntax::SyntaxKind,
        item: lang198x_syntax::SyntaxKind,
    ) -> Result<Type, Skip> {
        let start = self.checkpoint();
        let found = self.type_of_name();
        self.bump();
        let has_arguments = self.at(Command::LEFT_BRACKET);
        let kind = if has_arguments { item } else { plain };
        self.tree.start_node_at(start, kind);
        let places = self.places();
        self.finish();
        places.map(|()| found)
    }

    /// Reads the numbers in brackets that say which item, if they come next.
    pub(crate) fn places(&mut self) -> Result<(), Skip> {
        if let Some(given) = self.arguments_if_any(false)? {
            for (found, span) in &given.values {
                self.demand(*found, Type::Number, span);
            }
        }
        Ok(())
    }

    /// Reads a function or a reserved variable, with any arguments.
    pub(crate) fn function(&mut self) -> Result<Type, Skip> {
        let name = self.here();
        let command = self.peek();
        self.start(kinds::FUNCTION);
        self.bump();
        self.check_variable(command)?;
        let given = if matches!(
            command,
            Some(Kind::Command(
                Command::MENU_TEXT | Command::X_MENU | Command::Y_MENU
            ))
        ) {
            self.places().map(|()| None)
        } else {
            self.arguments_if_any(true).map(Some)
        };
        self.finish();
        let (Some(Kind::Command(command)), Some(given)) = (command, given?) else {
            return Ok(Type::Unknown);
        };
        Ok(self.result(command, &given.unwrap_or_default(), &name))
    }

    /// Checks that a function that works on a variable has one next, in its
    /// bracket.
    fn check_variable(&mut self, command: Option<Kind>) -> Result<(), Skip> {
        let Some(Kind::Command(command @ (Command::VARPTR | Command::MATCH | Command::ARRAY))) =
            command
        else {
            return Ok(());
        };
        let is_item = self.third() == Some(Kind::Command(Command::LEFT_BRACKET));
        let message = if self.second() != Some(Kind::Name) {
            "this needs a variable in brackets"
        } else if command != Command::VARPTR && !is_item {
            "this needs an item of an array in brackets"
        } else {
            return Ok(());
        };
        let skip = self.unexpected(message);
        self.finish();
        Err(skip)
    }

    /// Checks the arguments of a function, and says what type it gives.
    fn result(&mut self, command: Command, given: &Given, name: &Span) -> Type {
        match command {
            Command::VARPTR => return Type::Number,
            // The Creator only takes numbers here.
            Command::MIN | Command::MAX if self.commands.compare_text() => {
                if let [(first, _), (second, span)] = &given.values[..] {
                    self.demand(*second, *first, span);
                    return *first;
                }
            }
            _ => {}
        }
        let forms = self.commands.forms(command);
        let start = forms.iter().position(|form| !form.is_instruction());
        let forms = &forms[start.unwrap_or_default()..];
        self.check_values(forms, given, name);
        match forms.first().and_then(|form| form.gives()) {
            Some(b'2') => Type::Text,
            Some(b'3') | None => Type::Unknown,
            Some(_) => Type::Number,
        }
    }

    /// Reads arguments if a bracket comes next. AMOS lets a function have an
    /// empty pair, and `To` between its arguments.
    fn arguments_if_any(&mut self, function: bool) -> Result<Option<Given>, Skip> {
        if !self.at(Command::LEFT_BRACKET) {
            return Ok(None);
        }
        self.start(kinds::ARGUMENTS);
        self.bump();
        let arguments = if function && self.at(Command::RIGHT_BRACKET) {
            Ok(Given::default())
        } else {
            self.values(function)
        };
        let arguments = arguments.and_then(|given| self.close().map(|()| given));
        self.finish();
        arguments.map(Some)
    }

    pub(crate) fn close(&mut self) -> Result<(), Skip> {
        if self.eat(Command::RIGHT_BRACKET) {
            Ok(())
        } else {
            Err(self.unexpected("a closing bracket is missing"))
        }
    }
}
