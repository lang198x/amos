//! Typed views over the syntax tree.
//!
//! Each view wraps one kind of node and names its parts, so code can ask an
//! assignment for its value instead of walking nodes. A view holds no data of
//! its own. Every part is optional, because a broken program may lack it.
//!
//! ```
//! use lang198x_amos::Edition;
//! use lang198x_amos::ast::{SourceFile, Statement, View};
//!
//! let parse = lang198x_amos::parse("SCORE=10\n", Edition::AmosPro)?;
//! let file = SourceFile::cast(parse.tree().root()).expect("the root is a source file");
//! let Some(Statement::Assignment(assignment)) = file.statements().next() else { panic!() };
//! assert_eq!(assignment.target().map(|name| name.syntax().text().to_owned()), Some("SCORE".to_owned()));
//! assert_eq!(assignment.value().map(|value| value.syntax().text().to_owned()), Some("10".to_owned()));
//! # Ok::<(), lang198x_amos::ParseError>(())
//! ```

use lang198x_syntax::{SyntaxNode, SyntaxToken};

use crate::kinds;

mod expression;
mod statement;
mod structure;

pub use expression::{
    Arguments, ArrayItem, BinaryExpr, Expression, FnCall, Function, Literal, Name, ParenExpr,
    UnaryExpr,
};
pub use statement::{
    Assignment, Cls, Else, ElseIf, End, IfBlock, IfLine, MenuText, Print, SourceFile, Statement,
    Unsupported, WaitKey,
};
pub use structure::{
    Call, Data, DefFn, Dim, DoLoop, EndProc, Every, Exit, ForLoop, Global, Gosub, Goto, LabelDef,
    LabelUse, Next, On, OnBreak, OnError, OnMenu, Parameters, Pop, PopProc, Procedure, RaiseError,
    Read, RepeatLoop, Restore, Resume, Return, Shared, Target, Trap, Until, WhileLoop,
};

/// A typed view of a node.
pub trait View: Sized {
    /// Returns the view of `node`, if `node` is of the view's kind.
    fn cast(node: SyntaxNode) -> Option<Self>;

    /// Returns the node that the view wraps.
    fn syntax(&self) -> &SyntaxNode;
}

/// Declares a view over one node kind.
macro_rules! view {
    ($(#[$doc:meta])* $name:ident, $kind:path) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        pub struct $name(lang198x_syntax::SyntaxNode);

        impl $crate::ast::View for $name {
            fn cast(node: lang198x_syntax::SyntaxNode) -> Option<Self> {
                (node.kind() == $kind).then_some(Self(node))
            }

            fn syntax(&self) -> &lang198x_syntax::SyntaxNode {
                &self.0
            }
        }
    };
}
use view;

/// Declares an enum of views, where a node's kind picks the view.
macro_rules! view_enum {
    ($(#[$doc:meta])* $name:ident { $($(#[$variant_doc:meta])* $variant:ident($view:ty),)* }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum $name {
            $($(#[$variant_doc])* $variant($view),)*
        }

        impl $crate::ast::View for $name {
            fn cast(node: lang198x_syntax::SyntaxNode) -> Option<Self> {
                None$(.or_else(|| <$view>::cast(node.clone()).map(Self::$variant)))*
            }

            fn syntax(&self) -> &lang198x_syntax::SyntaxNode {
                match self {
                    $(Self::$variant(view) => view.syntax(),)*
                }
            }
        }
    };
}
use view_enum;

/// Every child of the node that `T` views, in order.
fn children<T: View>(node: &SyntaxNode) -> impl Iterator<Item = T> + use<T> {
    node.children()
        .filter_map(|child| child.into_node())
        .filter_map(T::cast)
}

/// The expressions between the node's own commas and commands, or `None` for
/// one that is left out. `To` comes between arguments.
fn listed(node: &SyntaxNode) -> Vec<Option<Expression>> {
    let mut values = Vec::new();
    let mut value = None;
    let mut separated = false;
    for element in node.children() {
        if let Some(token) = element.clone().into_token() {
            if matches!(token.kind(), kinds::COMMA | kinds::COMMAND) {
                values.push(value.take());
                separated = true;
            }
        } else if let Some(found) = element.into_node().and_then(Expression::cast) {
            value = Some(found);
        }
    }
    if separated || value.is_some() {
        values.push(value);
    }
    values
}

/// The node's own tokens, in order, without whitespace.
fn tokens(node: &SyntaxNode) -> impl Iterator<Item = SyntaxToken> + use<> {
    node.children()
        .filter_map(|child| child.into_token())
        .filter(|token| token.kind() != lang198x_syntax::SyntaxKind::WHITESPACE)
}
