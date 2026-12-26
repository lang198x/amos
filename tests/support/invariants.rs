// Each test file uses some of this.
#![allow(dead_code)]

use lang198x_amos::ast::{SourceFile, Statement, View};
use lang198x_amos::syntax::{Parse, SyntaxElement};
use lang198x_amos::{Profile, check, kinds, parse};

/// The program's statements. Those inside a block belong to the block.
pub fn statements(parse: &Parse) -> Vec<Statement> {
    let Some(file) = SourceFile::cast(parse.tree().root()) else {
        panic!("the root is a source file")
    };
    file.statements().collect()
}

/// The text that a view covers.
pub fn text(view: &impl View) -> String {
    view.syntax().text().to_owned()
}

pub fn parsed_contract(source: &str, parse: &Parse) {
    assert_eq!(parse.tree().text(), source, "source must be retained");
    let mut next = 0;
    let mut reconstructed = String::new();
    for element in parse.tree().root().descendants() {
        assert!(
            kinds::name(element.kind()).is_some(),
            "every kind has a name"
        );
        let range = element.text_range();
        if element.kind() != kinds::SOURCE_FILE {
            assert!(!range.is_empty(), "empty {:?}", kinds::name(element.kind()));
        }
        if let SyntaxElement::Token(token) = element {
            assert_eq!(range.start().to_usize(), next, "gap between tokens");
            reconstructed.push_str(token.text());
            next = range.end().to_usize();
        }
    }
    assert_eq!(reconstructed, source);
    for diagnostic in parse.diagnostics() {
        assert!(diagnostic.range().slice(source).is_some());
        assert!(!diagnostic.message().is_empty());
    }
}

pub fn source_contract(source: &str) {
    let Ok(first) = parse(source) else {
        panic!("the source is short")
    };
    parsed_contract(source, &first);
    assert_eq!(Ok(&first), parse(source).as_ref(), "same every time");
    for id in ["amos-pro-2.00-observed", "unknown-edition"] {
        let profile = Profile {
            id,
            extensions: &[],
        };
        let Ok(checked) = check(source, &profile) else {
            panic!("the source is short")
        };
        assert_eq!(checked.parse, first, "a check does not change the parse");
    }
}
