//! Reading expressions, as AMOS's `New_Evalue` and `Ver_Evalue` do.
//!
//! Every operator has its own priority, so `7*3/2` is `7*(3/2)`. An operator
//! that comes twice is worked out from left to right.

use super::{Parser, Skip};
use crate::commands::Command;
use crate::kinds;
use crate::lexer::Kind;

impl Parser<'_> {
    pub(crate) fn expression(&mut self) -> Result<(), Skip> {
        self.above(0)
    }

    /// Reads a value, and every operator after it with a priority above
    /// `lowest`.
    fn above(&mut self, lowest: u16) -> Result<(), Skip> {
        self.deeper(|parser| {
            let start = parser.checkpoint();
            parser.operand()?;
            while let Some(Kind::Command(command)) = parser.peek()
                && let Some(priority) = command.priority()
                && priority > lowest
            {
                parser.tree.start_node_at(start, kinds::BINARY_EXPR);
                parser.bump();
                let right = parser.above(priority);
                parser.finish();
                right?;
            }
            Ok(())
        })
    }

    fn operand(&mut self) -> Result<(), Skip> {
        match self.peek() {
            Some(Kind::Command(Command::MINUS)) => {
                self.start(kinds::UNARY_EXPR);
                self.bump();
                let value = if self.at(Command::MINUS) {
                    Err(self.unexpected("a value can have only one minus sign"))
                } else {
                    self.value()
                };
                self.finish();
                value
            }
            _ => self.value(),
        }
    }

    /// Reads a value without a sign.
    fn value(&mut self) -> Result<(), Skip> {
        match self.peek() {
            Some(Kind::Integer | Kind::Decimal | Kind::Text | Kind::TooLarge | Kind::OpenText) => {
                self.start(kinds::LITERAL);
                self.bump();
                self.finish();
                Ok(())
            }
            Some(Kind::Name) => self.named(kinds::NAME, kinds::ARRAY_ITEM),
            Some(Kind::Command(Command::LEFT_BRACKET)) => {
                self.start(kinds::PAREN_EXPR);
                self.bump();
                let inside = self.expression().and_then(|()| self.close());
                self.finish();
                inside
            }
            Some(Kind::Command(Command::NOT)) => {
                self.start(kinds::UNARY_EXPR);
                self.bump();
                let mut value = self.expression();
                // `Not` takes all that is left, and AMOS cannot then close the
                // bracket. All three editions refuse `(Not A)`.
                if value.is_ok() && self.at(Command::RIGHT_BRACKET) {
                    value = Err(self.unexpected("AMOS cannot close a bracket after Not"));
                }
                self.finish();
                value
            }
            Some(Kind::Command(Command::FN)) => {
                self.start(kinds::FN_CALL);
                self.bump();
                let call = if self.peek() == Some(Kind::Name) {
                    self.bump();
                    self.arguments_if_any(false)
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
    ) -> Result<(), Skip> {
        let start = self.checkpoint();
        self.bump();
        let has_arguments = self.at(Command::LEFT_BRACKET);
        let kind = if has_arguments { item } else { plain };
        self.tree.start_node_at(start, kind);
        let arguments = self.arguments_if_any(false);
        self.finish();
        arguments
    }

    /// Reads a function or a reserved variable, with any arguments.
    pub(crate) fn function(&mut self) -> Result<(), Skip> {
        self.start(kinds::FUNCTION);
        self.bump();
        let arguments = self.arguments_if_any(true);
        self.finish();
        arguments
    }

    /// Reads arguments if a bracket comes next. AMOS lets a function have an
    /// empty pair, and `To` between its arguments.
    fn arguments_if_any(&mut self, function: bool) -> Result<(), Skip> {
        if !self.at(Command::LEFT_BRACKET) {
            return Ok(());
        }
        self.start(kinds::ARGUMENTS);
        self.bump();
        let arguments = if function && self.at(Command::RIGHT_BRACKET) {
            Ok(())
        } else {
            self.arguments(function)
        };
        let arguments = arguments.and_then(|()| self.close());
        self.finish();
        arguments
    }

    fn arguments(&mut self, to: bool) -> Result<(), Skip> {
        let mut after_comma = false;
        loop {
            // An argument can be left out before a comma, or straight after one.
            let left_out = self.at(Command::COMMA)
                || after_comma && (self.at(Command::RIGHT_BRACKET) || self.at(Command::TO));
            if !left_out {
                self.expression()?;
            }
            after_comma = self.eat(Command::COMMA);
            if !(after_comma || to && self.eat(Command::TO)) {
                return Ok(());
            }
        }
    }

    pub(crate) fn close(&mut self) -> Result<(), Skip> {
        if self.eat(Command::RIGHT_BRACKET) {
            Ok(())
        } else {
            Err(self.unexpected("a closing bracket is missing"))
        }
    }
}
