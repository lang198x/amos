#[path = "support/invariants.rs"]
mod invariants;

use invariants::{statements, text};
use lang198x_amos::ast::{Expression, Statement};
use lang198x_amos::{CheckStatus, DiagnosticKind, ParseError, Profile, check, parse};

const PROFILE: Profile<'_> = Profile {
    id: "amos-pro-2.00-observed",
    extensions: &[],
};

#[test]
fn maintained_perfect_ten_block_is_supported_and_typed() -> Result<(), ParseError> {
    let game = include_str!("../corpus/highlighting/bank-or-risk.amos.txt");
    let source = game
        .lines()
        .skip(127)
        .take(5)
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        source.trim_end(),
        include_str!("../corpus/parser/perfect-ten.amos.txt").trim_end()
    );
    let result = check(&source, &PROFILE)?;
    assert_eq!(result.status, CheckStatus::SupportedStructure);
    let nodes = statements(&result.parse);
    let [Statement::If(block)] = &nodes[..] else {
        panic!("one If")
    };
    let Some(Expression::Binary(condition)) = block.condition() else {
        panic!("typed If equality")
    };
    let (Some(Expression::Name(left)), Some(Expression::Name(right))) =
        (condition.left(), condition.right())
    else {
        panic!("comparison names")
    };
    assert_eq!(
        (text(&left), text(&right)),
        ("BR_TOTAL".into(), "BR_CAP".into())
    );
    assert_eq!(
        condition.operator().map(|op| op.text().to_owned()),
        Some("=".into())
    );

    let body: Vec<_> = block
        .body()
        .map(|statement| {
            let Statement::Assignment(assignment) = statement else {
                panic!("an assignment")
            };
            let (Some(target), Some(value)) = (assignment.target(), assignment.value()) else {
                panic!("a target and a value")
            };
            (text(&target), value)
        })
        .collect();
    let [(award, total), (_, minus), (message, words)] = &body[..] else {
        panic!("three assignments")
    };
    assert_eq!((&award[..], &text(total)[..]), ("BR_AWARD", "BR_TOTAL"));
    assert!(matches!(total, Expression::Name(_)));
    let Expression::Unary(negative) = minus else {
        panic!("negative integer")
    };
    assert_eq!(text(minus), "-1");
    assert!(matches!(negative.operand(), Some(Expression::Literal(_))));
    assert_eq!(message, "BR_MSG$");
    assert!(matches!(words, Expression::Literal(_)));
    assert_eq!(text(words), "\"Perfect 10. Secured automatically.\"");
    invariants::source_contract(&source);
    Ok(())
}

#[test]
fn unsupported_neighbours_do_not_pass_or_hide_later_end() -> Result<(), ParseError> {
    for source in [
        "A=1+2\nEnd",
        "A(1)=2\nEnd",
        "If A=B Then A=1\nEnd",
        "If A=B\nA=1\nElse\nA=2\nEnd If\nEnd",
        "If A=B\nIf B=C\nA=1\nEnd If\nEnd If\nEnd",
        "If A>B\nA=1\nEnd If\nEnd",
        "If A=B\nIf C=D Then A=1\nEnd If\nEnd",
        "If A=B=C\nEnd If\nEnd",
    ] {
        let result = check(source, &PROFILE)?;
        assert_eq!(result.status, CheckStatus::Unsupported, "{source}");
        assert!(matches!(
            statements(&result.parse).last(),
            Some(Statement::End(_))
        ));
        invariants::source_contract(source);
    }
    Ok(())
}

#[test]
fn missing_values_and_terminators_are_located_and_recover() -> Result<(), ParseError> {
    for (source, offset) in [
        ("A=\nEnd", 2),
        ("A=-\nEnd", 3),
        ("If A=\nEnd If\nEnd", 5),
        ("If =B\nEnd If\nEnd", 3),
        ("If A=B\nA=1\nEnd", 0),
    ] {
        let result = check(source, &PROFILE)?;
        assert_eq!(result.status, CheckStatus::Invalid, "{source}");
        assert!(
            result
                .parse
                .diagnostics()
                .iter()
                .any(|d| d.kind() == DiagnosticKind::Invalid
                    && d.range().start().to_usize() == offset),
            "{source}"
        );
        assert!(matches!(
            statements(&result.parse).last(),
            Some(Statement::End(_))
        ));
        invariants::source_contract(source);
    }
    Ok(())
}

#[test]
fn unsupported_block_retains_the_whole_source_range() -> Result<(), Box<dyn std::error::Error>> {
    let source = "If A=B\nIf B=C\nA=1\nEnd If\nEnd If\nEnd";
    let nodes = statements(&parse(source)?);
    assert_eq!(nodes.len(), 2);
    let block = source.strip_suffix("\nEnd").ok_or("test suffix")?;
    assert_eq!(text(&nodes[0]), block);
    assert!(matches!(nodes[0], Statement::Unsupported(_)));
    Ok(())
}
