#[path = "support/invariants.rs"]
mod invariants;

use invariants::{statements, text};
use lang198x_amos::ast::{Expression, Statement};
use lang198x_amos::{CheckStatus, Edition, ParseError, Profile, check, parse};

const PROFILE: Profile<'_> = Profile {
    id: "amos-pro-2.00-observed",
    extensions: &[],
};

#[test]
fn maintained_message_builds_typed_nodes() -> Result<(), ParseError> {
    let source = include_str!("../corpus/opening/sources/message.amos.txt");
    let checked = check(source, &PROFILE)?;
    assert_eq!(checked.status, CheckStatus::SupportedStructure);
    let nodes = statements(&checked.parse);
    let [
        Statement::Command(cls),
        Statement::Print(print),
        _,
        Statement::Command(wait_key),
        Statement::End(_),
    ] = &nodes[..]
    else {
        panic!("unexpected statements: {nodes:?}")
    };
    assert_eq!(cls.name(), "Cls");
    assert!(matches!(&cls.values()[..], [Some(Expression::Literal(_))]));
    assert_eq!(wait_key.name(), "Wait Key");
    assert!(wait_key.values().is_empty());
    let values: Vec<_> = print.values().collect();
    let [Expression::Literal(value)] = &values[..] else {
        panic!("expected literal Print")
    };
    assert_eq!(text(value), "\"BANK OR RISK\"");
    Ok(())
}

#[test]
fn instruction_forms_are_general_not_fixture_recognition() -> Result<(), ParseError> {
    for colour in ["0", "12", "2147483647"] {
        for text in ["", "different words", "a: Rem ' \\", "café"] {
            let source = format!("cLs {colour}:pRiNt\"{text}\":wAiT\tKeY:eNd\n");
            let checked = check(&source, &PROFILE)?;
            assert_eq!(checked.status, CheckStatus::SupportedStructure, "{source}");
            assert_eq!(statements(&checked.parse).len(), 4);
        }
    }
    assert!(parse("Cls", Edition::AmosPro)?.diagnostics().is_empty());
    Ok(())
}

#[test]
fn recovery_keeps_unsupported_and_later_supported_nodes() -> Result<(), ParseError> {
    let parsed = parse(
        "Include \"a\"\nPrint 2\nPrit \"title\"\nEnd\n",
        Edition::AmosPro,
    )?;
    // `Include` is not supported, and the argument of `Prit` has no brackets. A
    // procedure called `Prit` could be in the other program.
    assert_eq!(parsed.diagnostics().len(), 2);
    assert!(matches!(
        &statements(&parsed)[..],
        [
            Statement::Unsupported(_),
            Statement::Print(_),
            Statement::Call(_),
            Statement::End(_)
        ]
    ));
    Ok(())
}

#[test]
fn a_form_outside_the_parser_does_not_pass() -> Result<(), ParseError> {
    let checked = check("Include \"a\"", &PROFILE)?;
    assert_eq!(checked.status, CheckStatus::Unsupported);
    for source in [
        "A[1]",
        "End If",
        "End 1",
        "Wait Key 1",
        "Cls 0,1,2 To 3",
        "Print 1 A",
        "Print Using \"#\"",
    ] {
        let checked = check(source, &PROFILE)?;
        assert_eq!(checked.status, CheckStatus::Invalid, "{source}");
    }
    Ok(())
}

#[test]
fn print_takes_a_list_a_format_or_a_file() -> Result<(), ParseError> {
    for (source, count) in [
        ("Print", 0),
        ("Print 2", 1),
        ("Print \"a\";", 1),
        ("? 1,2;A$", 3),
        ("Print Using \"##\";5;", 2),
        ("Print #1,A;B", 3),
        ("? # 1", 1),
    ] {
        let checked = check(source, &PROFILE)?;
        assert_eq!(checked.status, CheckStatus::SupportedStructure, "{source}");
        let [Statement::Print(print)] = &statements(&checked.parse)[..] else {
            panic!("{source} is one Print")
        };
        assert_eq!(print.values().count(), count, "{source}");
    }
    Ok(())
}
