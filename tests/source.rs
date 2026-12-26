#[path = "support/invariants.rs"]
mod invariants;

use invariants::{parsed_contract, statements};
use lang198x_amos::syntax::{Parse, SyntaxElement};
use lang198x_amos::{DiagnosticKind, Edition, ParseError, kinds, location, parse};

/// The text of each token of one kind.
fn tokens(parse: &Parse, kind: lang198x_amos::syntax::SyntaxKind) -> Vec<String> {
    let tokens = parse.tree().root().descendants();
    tokens
        .filter_map(SyntaxElement::into_token)
        .filter(|token| token.kind() == kind)
        .map(|token| token.text().to_owned())
        .collect()
}

#[test]
fn tokens_partition_the_original_bytes_including_trivia() -> Result<(), ParseError> {
    for source in [
        "",
        "\tCls 12\r\nPrint \"café: Rem '\" : Rem note\rEnd\n",
        "' comment\nPrint \"broken\nEnd\n",
        "Print \"a\\\"\n",
    ] {
        parsed_contract(source, &parse(source, Edition::AmosPro)?);
    }
    Ok(())
}

#[test]
fn comments_cannot_hide_strings_or_inline_errors() -> Result<(), ParseError> {
    let parsed = parse(
        " 'comment\nPrint \"Rem ' :\": Rem Print \"not code\"\nEnd",
        Edition::AmosPro,
    )?;
    assert!(parsed.diagnostics().is_empty());
    assert_eq!(statements(&parsed).len(), 2);
    // After a colon, an apostrophe opens a string, and this one never closes.
    let invalid = parse(
        "Print \"ok\": 'illegal inline comment\nEnd",
        Edition::AmosPro,
    )?;
    let mut found = invalid.diagnostics().iter();
    assert!(found.any(|d| d.kind() == DiagnosticKind::Invalid));
    // No statement starts with a string, so only `Print` and `End` are left.
    assert_eq!(statements(&invalid).len(), 2);
    Ok(())
}

#[test]
fn either_quote_can_hold_the_other() -> Result<(), ParseError> {
    let parsed = parse(
        "A$='\"'\nB$=\"'\"\nPrint ': Rem \"'\nEnd\n",
        Edition::AmosPro,
    )?;
    assert_eq!(parsed.diagnostics(), []);
    assert_eq!(statements(&parsed).len(), 4);
    assert_eq!(
        tokens(&parsed, kinds::STRING),
        ["'\"'", "\"'\"", "': Rem \"'"]
    );
    Ok(())
}

#[test]
fn string_closes_after_backslash_and_recovers_at_newline() -> Result<(), ParseError> {
    assert_eq!(
        parse("Print \"a\\\"\nEnd\n", Edition::AmosPro)?.diagnostics(),
        []
    );
    let broken = parse("Print \"unfinished\nEnd\n", Edition::AmosPro)?;
    let [found] = broken.diagnostics() else {
        panic!("one diagnostic")
    };
    let range = found.range();
    assert_eq!((range.start().get(), range.end().get()), (6, 17));
    assert_eq!(
        tokens(&broken, kinds::UNTERMINATED_STRING),
        ["\"unfinished"]
    );
    assert_eq!(statements(&broken).len(), 2);
    Ok(())
}

#[test]
fn coordinates_are_byte_safe_and_explicit_about_tabs() -> Result<(), Box<dyn std::error::Error>> {
    let source = "\tPrint \"é\"\r\nEnd\rCls\n";
    assert_eq!(
        location(source, source.find('é').ok_or("missing character")?),
        Some((1, 9))
    );
    assert_eq!(
        location(source, source.find('é').ok_or("missing character")? + 1),
        None
    );
    assert_eq!(
        location(source, source.find("End").ok_or("missing End")?),
        Some((2, 1))
    );
    assert_eq!(
        location(source, source.find("Cls").ok_or("missing Cls")?),
        Some((3, 1))
    );
    assert_eq!(location(source, source.len()), Some((4, 1)));
    assert_eq!(location(source, source.len() + 1), None);
    Ok(())
}
