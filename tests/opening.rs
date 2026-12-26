#[path = "support/invariants.rs"]
mod invariants;

use invariants::{statements, text};
use lang198x_amos::ast::{Expression, Statement};
use lang198x_amos::{CheckStatus, ParseError, Profile, check, parse};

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
        Statement::Cls(cls),
        Statement::Print(print),
        _,
        Statement::WaitKey(_),
        Statement::End(_),
    ] = &nodes[..]
    else {
        panic!("unexpected statements: {nodes:?}")
    };
    assert!(matches!(cls.colour(), Some(Expression::Literal(_))));
    let Some(Expression::Literal(value)) = print.value() else {
        panic!("expected literal Print")
    };
    assert_eq!(text(&value), "\"BANK OR RISK\"");
    Ok(())
}

#[test]
fn instruction_forms_are_general_not_fixture_recognition() -> Result<(), ParseError> {
    for colour in ["0", "12", "9999999999999999999999999999999999"] {
        for text in ["", "different words", "a: Rem ' \\", "café"] {
            let source = format!("cLs {colour}:pRiNt\"{text}\":wAiT\tKeY:eNd\n");
            let checked = check(&source, &PROFILE)?;
            assert_eq!(checked.status, CheckStatus::SupportedStructure, "{source}");
            assert_eq!(statements(&checked.parse).len(), 4);
        }
    }
    assert!(parse("Cls")?.diagnostics().is_empty());
    Ok(())
}

#[test]
fn recovery_keeps_unsupported_and_later_supported_nodes() -> Result<(), ParseError> {
    let parsed = parse("Do\nPrint 2\nPrit \"title\"\nEnd\n")?;
    assert_eq!(parsed.diagnostics().len(), 3);
    assert!(matches!(
        &statements(&parsed)[..],
        [
            Statement::Unsupported(_),
            Statement::Unsupported(_),
            Statement::Call(_),
            Statement::End(_)
        ]
    ));
    Ok(())
}

#[test]
fn larger_valid_forms_do_not_pass_the_bounded_checker() -> Result<(), ParseError> {
    for source in [
        "Print",
        "Print 2",
        "Print \"a\";",
        "Cls 0,1,2 To 3,4",
        "Wait 1",
        "End If",
        "End 1",
        "Wait Key 1",
    ] {
        let checked = check(source, &PROFILE)?;
        assert_eq!(checked.status, CheckStatus::Unsupported, "{source}");
    }
    Ok(())
}
