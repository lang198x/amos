//! How a line is split into words. The rules come from the tokeniser in AMOS
//! Professional's editor, in the publisher's source.

#[path = "support/invariants.rs"]
mod invariants;

use std::ops::Range;

use lang198x_amos::syntax::{Parse, SyntaxElement, SyntaxKind};
use lang198x_amos::{Edition, ParseError, Word, WordKind, kinds, parse, parse_saved};

/// Each word and its kind.
fn split(parsed: &Parse) -> Vec<(String, &'static str)> {
    let tokens = parsed.tree().root().descendants();
    tokens
        .filter_map(SyntaxElement::into_token)
        .filter(|token| token.kind() != SyntaxKind::WHITESPACE)
        .map(|token| {
            let name = kinds::name(token.kind()).unwrap_or("unnamed");
            (token.text().to_owned(), name)
        })
        .collect()
}

/// Checks the words of `source`, and that they are read as `kinds`.
fn words(source: &str, edition: Edition, expected: &[(&str, &str)]) -> Result<(), ParseError> {
    let found = split(&parse(source, edition)?);
    let found: Vec<_> = found
        .iter()
        .map(|(text, kind)| (&text[..], *kind))
        .collect();
    assert_eq!(found, expected, "{source}");
    invariants::source_contract(source);
    Ok(())
}

#[test]
fn a_command_needs_no_space_around_it() -> Result<(), ParseError> {
    let pro = Edition::AmosPro;
    words("PRINTER", pro, &[("PRINT", "COMMAND"), ("ER", "IDENT")])?;
    words("SCREENOPEN", pro, &[("SCREENOPEN", "COMMAND")])?;
    words("Wait\tKey", pro, &[("Wait\tKey", "COMMAND")])?;
    // A name takes only one space where it has one.
    words("Wait  Key", pro, &[("Wait", "COMMAND"), ("Key", "IDENT")])?;
    words(
        "A=BandC",
        pro,
        &[("A", "IDENT"), ("=", "OPERATOR"), ("BandC", "IDENT")],
    )?;
    words(
        "A=1and2",
        pro,
        &[
            ("A", "IDENT"),
            ("=", "OPERATOR"),
            ("1", "INTEGER"),
            ("and", "OPERATOR"),
            ("2", "INTEGER"),
        ],
    )
}

#[test]
fn the_longest_command_wins() -> Result<(), ParseError> {
    let pro = Edition::AmosPro;
    words("Screen Open", pro, &[("Screen Open", "COMMAND")])?;
    words("Screen 1", pro, &[("Screen", "COMMAND"), ("1", "INTEGER")])?;
    words("?#1", pro, &[("?#", "COMMAND"), ("1", "INTEGER")])
}

#[test]
fn each_edition_has_its_own_commands() -> Result<(), ParseError> {
    words("Multi Wait", Edition::AmosPro, &[("Multi Wait", "COMMAND")])?;
    words(
        "Multi=1",
        Edition::Amos,
        &[("Multi", "IDENT"), ("=", "OPERATOR"), ("1", "INTEGER")],
    )
}

#[test]
fn numbers_follow_the_editor() -> Result<(), ParseError> {
    for (number, kind) in [
        ("1 2 3", "INTEGER"),
        ("1.5", "DECIMAL"),
        (".5", "DECIMAL"),
        ("1e5", "DECIMAL"),
        ("1 E - 5", "DECIMAL"),
        ("$ff", "INTEGER"),
        ("%1010", "INTEGER"),
    ] {
        let source = format!("?{number}");
        words(
            &source,
            Edition::AmosPro,
            &[("?", "COMMAND"), (number, kind)],
        )?;
    }
    // The `E` of `Else` is not an exponent.
    let line = parse("If A Then ?1 Else ?2", Edition::AmosPro)?;
    assert_eq!(line.diagnostics(), []);
    for number in ["2147483648", "$123456789"] {
        let parsed = parse(&format!("A={number}"), Edition::AmosPro)?;
        assert_eq!(parsed.diagnostics().len(), 1, "{number}");
    }
    Ok(())
}

#[test]
fn a_label_comes_first_on_its_line() -> Result<(), ParseError> {
    let pro = Edition::AmosPro;
    words(
        "AGAIN: End",
        pro,
        &[("AGAIN:", "LABEL"), ("End", "COMMAND")],
    )?;
    words("10 End", pro, &[("10", "LABEL"), ("End", "COMMAND")])?;
    words(
        "If A Then 100",
        pro,
        &[
            ("If", "COMMAND"),
            ("A", "IDENT"),
            ("Then", "COMMAND"),
            ("100", "LABEL_REF"),
        ],
    )
}

#[test]
fn a_saved_program_keeps_its_own_words() -> Result<(), ParseError> {
    // AMOS The Creator has no `Monitor`, so it saves this as a variable.
    let source = "MONITOR=1\nElse If";
    let word = |span, kind| Word { span, kind };
    let saved = [
        word(0..7, WordKind::Name),
        word(7..8, WordKind::Other),
        word(8..9, WordKind::Other),
        word(10..14, WordKind::Other),
        word(15..17, WordKind::Other),
    ];
    let pro = Edition::AmosPro;
    let kinds = |parsed: &Parse| {
        split(parsed)
            .into_iter()
            .map(|(text, _)| text)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        kinds(&parse_saved(source, pro, &saved)?),
        ["MONITOR", "=", "1", "\n", "Else", "If"]
    );
    assert_eq!(
        kinds(&parse(source, pro)?),
        ["MONITOR", "=", "1", "\n", "Else If"]
    );
    let named = split(&parse_saved(source, pro, &saved)?);
    assert_eq!(named[0].1, "IDENT");
    assert_eq!(split(&parse(source, pro)?)[0].1, "COMMAND");
    Ok(())
}

#[test]
fn words_that_do_not_fit_the_text_lose_nothing() -> Result<(), ParseError> {
    let source = "A$=\"é\" : End\n";
    for span in [0..0, 0..99, 4..5, Range { start: 5, end: 4 }, 2..9, 1..2] {
        for kind in [
            WordKind::Name,
            WordKind::Label,
            WordKind::Decimal,
            WordKind::Other,
        ] {
            let word = Word {
                span: span.clone(),
                kind,
            };
            let parsed = parse_saved(source, Edition::AmosPro, &[word.clone(), word])?;
            assert_eq!(parsed.tree().text(), source);
            invariants::parsed_contract(source, &parsed);
        }
    }
    Ok(())
}
