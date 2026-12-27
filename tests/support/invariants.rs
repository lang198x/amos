// Each test file uses some of this.
#![allow(dead_code)]

use lang198x_amos::ast::{SourceFile, Statement, View};
use lang198x_amos::syntax::{Parse, SyntaxElement, SyntaxKind, SyntaxToken};
use lang198x_amos::{Edition, Profile, Word, WordKind, check, kinds, parse, parse_saved, value_at};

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

/// The words of a program as it was split.
pub fn words(parse: &Parse) -> Vec<Word> {
    let tokens = parse.tree().root().descendants();
    let tokens = tokens.filter_map(SyntaxElement::into_token);
    let words = tokens
        .filter(|token| !matches!(token.kind(), SyntaxKind::WHITESPACE | SyntaxKind::NEWLINE));
    let word = |token: SyntaxToken| {
        let range = token.text_range();
        Word {
            span: range.start().to_usize()..range.end().to_usize(),
            kind: match token.kind() {
                kinds::IDENT => WordKind::Name,
                kinds::LABEL => WordKind::Label,
                kinds::DECIMAL => WordKind::Decimal,
                _ => WordKind::Other,
            },
        }
    };
    words.map(word).collect()
}

/// The place that `value_at` gives must be in the source, and must fit its command.
fn value_contract(source: &str, offset: usize) {
    let Some(found) = value_at(source, Edition::AmosPro, offset) else {
        return;
    };
    assert!(offset <= source.len(), "nothing is after the source");
    assert!(found.name().end <= offset, "a value comes after the name");
    assert!(
        source
            .get(found.name())
            .is_some_and(|name| !name.is_empty())
    );
    if let Some(signature) = found.signature() {
        let values = found.signatures()[signature].values().len();
        assert!(
            found.index() < values.max(1),
            "the signature has this value"
        );
    }
}

pub fn source_contract(source: &str) {
    let Ok(first) = parse(source, Edition::AmosPro) else {
        panic!("the source is short")
    };
    parsed_contract(source, &first);
    for offset in [0, source.len() / 2, source.len(), source.len() + 1] {
        value_contract(source, offset);
    }
    assert_eq!(
        Ok(&first),
        parse(source, Edition::AmosPro).as_ref(),
        "same every time"
    );
    for edition in [Edition::EasyAmos, Edition::Amos] {
        let Ok(other) = parse(source, edition) else {
            panic!("the source is short")
        };
        parsed_contract(source, &other);
    }
    let again = parse_saved(source, Edition::AmosPro, &words(&first));
    assert_eq!(Ok(&first), again.as_ref(), "its own words change nothing");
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
