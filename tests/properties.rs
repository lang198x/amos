#[path = "support/invariants.rs"]
mod invariants;

use invariants::statements;
use lang198x_amos::ast::{Statement, View as _};
use lang198x_amos::{Edition, parse};
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn arbitrary_unicode_keeps_source_and_ranges(
        chars in proptest::collection::vec(any::<char>(), 0..1024)
    ) {
        let source: String = chars.into_iter().collect();
        invariants::source_contract(&source);
    }

    #[test]
    fn spelling_and_layout_keep_supported_shapes(
        lower in any::<bool>(),
        gap in "[ \\t]{1,8}",
        one in "[ \\t]?",
        newline in prop::sample::select(vec!["\n", "\r", "\r\n"]),
        colour in 0_u32..256,
    ) {
        let words = if lower { ["cls", "print", "wait", "key", "end"] }
                    else { ["CLS", "PRINT", "WAIT", "KEY", "END"] };
        let source = format!("{gap}{}{gap}{colour}{newline}{}{gap}\"Hello: café\"{newline}{}{one}{}{newline}{}{gap}",
                             words[0], words[1], words[2], words[3], words[4]);
        let parsed = parse(&source, Edition::AmosPro)?;
        let found = statements(&parsed);
        prop_assert!(parsed.diagnostics().is_empty());
        prop_assert_eq!(found.len(), 4);
        prop_assert!(matches!(found[0], Statement::Cls(_)), "expected Cls");
        prop_assert!(matches!(found[1], Statement::Print(_)), "expected Print");
        prop_assert!(matches!(found[2], Statement::WaitKey(_)));
        prop_assert!(matches!(found[3], Statement::End(_)));
        invariants::source_contract(&source);
    }

    #[test]
    fn generated_blocks_keep_their_body_and_later_end(
        name in "BR_[A-Z]{1,12}",
        value in 0_u32..100_000,
        message in "[a-zA-Z :]{0,64}",
        newline in prop::sample::select(vec!["\n", "\r", "\r\n"]),
    ) {
        let source = format!("If {name}=CAP{newline}{name}=-{value}{newline}MSG$=\"{message}\"{newline}End If{newline}End");
        let parsed = parse(&source, Edition::AmosPro)?;
        let found = statements(&parsed);
        prop_assert!(parsed.diagnostics().is_empty());
        prop_assert_eq!(found.len(), 2);
        let Statement::IfBlock(block) = &found[0] else {
            return Err(TestCaseError::fail("expected typed If"));
        };
        prop_assert_eq!(block.body().count(), 2);
        prop_assert!(matches!(found[1], Statement::End(_)));
        invariants::source_contract(&source);
    }

    #[test]
    fn a_bad_statement_cannot_consume_the_next_line(
        tail in "[a-zA-Z0-9 :]{0,64}",
        newline in prop::sample::select(vec!["\n", "\r", "\r\n"]),
        broken_string in any::<bool>(),
    ) {
        // An `If` would take the next line into its block.
        prop_assume!(!tail.to_ascii_lowercase().contains("if"));
        let prefix = if broken_string { "Print \"" } else { "UnknownCall " };
        let source = format!("{prefix}{tail}{newline}End");
        let parsed = parse(&source, Edition::AmosPro)?;
        let found = statements(&parsed);
        prop_assert!(!parsed.diagnostics().is_empty());
        prop_assert!(matches!(found.last(), Some(Statement::End(_))));
        prop_assert_eq!(found.last().map(|s| s.syntax().text_range().start().to_usize()), Some(source.len() - 3));
        invariants::source_contract(&source);
    }
}

#[test]
fn contract_rejects_a_tree_for_other_text() -> Result<(), lang198x_amos::ParseError> {
    let parsed = parse("Cls\nEnd", Edition::AmosPro)?;
    assert!(std::panic::catch_unwind(|| invariants::parsed_contract("Cls\rEnd", &parsed)).is_err());
    Ok(())
}
