//! How expressions and `If` are put together. The rules come from AMOS
//! Professional's own evaluator and checker, in the publisher's source.

#[path = "support/invariants.rs"]
mod invariants;

use invariants::{statements, text};
use lang198x_amos::ast::{Arguments, Expression, Statement};
use lang198x_amos::{DiagnosticKind, Edition, ParseError, parse};

/// The expression with brackets around everything that has an operator.
fn shape(expression: &Expression) -> String {
    let part = |part: Option<Expression>| part.map_or("?".into(), |part| shape(&part));
    let word = |word: Option<lang198x_amos::syntax::SyntaxToken>| {
        word.map_or("?".into(), |word| word.text().to_lowercase())
    };
    let list = |arguments: Option<Arguments>| {
        let values = arguments.map(|arguments| arguments.values());
        let shapes = values.map(|values| {
            let shapes = values.into_iter().map(|value| match value {
                Some(value) => shape(&value),
                None => "_".into(),
            });
            format!("<{}>", shapes.collect::<Vec<_>>().join("|"))
        });
        shapes.unwrap_or_default()
    };
    match expression {
        Expression::Paren(inner) => part(inner.inner()),
        Expression::Unary(unary) => {
            format!("({} {})", word(unary.operator()), part(unary.operand()))
        }
        Expression::Binary(binary) => format!(
            "({} {} {})",
            part(binary.left()),
            word(binary.operator()),
            part(binary.right())
        ),
        Expression::ArrayItem(item) => format!("{}{}", word(item.name()), list(item.arguments())),
        Expression::Function(call) => format!("{}{}", word(call.name()), list(call.arguments())),
        Expression::FnCall(call) => format!("fn {}{}", word(call.name()), list(call.arguments())),
        other => text(other).to_lowercase(),
    }
}

fn shape_of(source: &str) -> Result<String, ParseError> {
    let text = source.starts_with("At(") || source.starts_with("Bin$(");
    let name = if text { "A$" } else { "A" };
    let parsed = parse(&format!("{name}={source}"), Edition::AmosPro)?;
    assert_eq!(parsed.diagnostics(), [], "{source}");
    let [Statement::Assignment(assignment)] = &statements(&parsed)[..] else {
        panic!("{source} is one assignment")
    };
    let Some(value) = assignment.value() else {
        panic!("{source} has a value")
    };
    Ok(shape(&value))
}

fn messages(source: &str) -> Result<Vec<String>, ParseError> {
    invariants::source_contract(source);
    let parsed = parse(source, Edition::AmosPro)?;
    let found = parsed.diagnostics().iter();
    Ok(found.map(|found| found.message().to_owned()).collect())
}

#[test]
fn every_operator_has_its_own_priority() -> Result<(), ParseError> {
    for (source, expected) in [
        ("7*3/2", "(7 * (3 / 2))"),
        ("7/3*2", "((7 / 3) * 2)"),
        ("1-2+3", "((1 - 2) + 3)"),
        ("1+2-3", "(1 + (2 - 3))"),
        ("8-4-2", "((8 - 4) - 2)"),
        ("9 mod 4*2", "(9 mod (4 * 2))"),
        ("2^3^2", "((2 ^ 3) ^ 2)"),
        ("-2^2", "((- 2) ^ 2)"),
        ("2*-3", "(2 * (- 3))"),
        ("(1+2)*3", "((1 + 2) * 3)"),
        ("B=1 and C<>2 or D", "(((b = 1) and (c <> 2)) or d)"),
        ("B or C xor D", "((b or c) xor d)"),
        ("B<C=D", "((b < c) = d)"),
    ] {
        assert_eq!(shape_of(source)?, expected, "{source}");
    }
    Ok(())
}

#[test]
fn not_takes_the_rest_of_the_expression() -> Result<(), ParseError> {
    assert_eq!(shape_of("Not B=1 and C=2")?, "(not ((b = 1) and (c = 2)))");
    assert_eq!(shape_of("1+Not B+2")?, "(1 + (not (b + 2)))");
    assert_eq!(shape_of("Bin$(Not B,8)")?, "bin$<(not b)|8>");
    assert_eq!(shape_of("Not(B)+1")?, "(not (b + 1))");
    for source in ["A=(Not B)", "A=Abs(Not B)", "A=B(1,Not C)"] {
        assert_eq!(
            messages(source)?,
            ["AMOS cannot close a bracket after Not"],
            "{source}"
        );
    }
    Ok(())
}

#[test]
fn calls_keep_their_arguments_and_gaps() -> Result<(), ParseError> {
    for (source, expected) in [
        ("X Mouse+1", "(x mouse + 1)"),
        ("Rnd(6)", "rnd<6>"),
        ("B(1,C+1)", "b<1|(c + 1)>"),
        ("At(,5)", "at<_|5>"),
        ("At(5,)", "at<5|_>"),
        ("Fn AREA(2,3)", "fn area<2|3>"),
        ("$FF+%1010", "($ff + %1010)"),
        ("1.5e-3*.5", "(1.5e-3 * .5)"),
    ] {
        assert_eq!(shape_of(source)?, expected, "{source}");
    }
    Ok(())
}

#[test]
fn a_mistake_is_reported_where_it_is() -> Result<(), ParseError> {
    for (source, offset, message) in [
        ("A=--1", 3, "a value can have only one minus sign"),
        ("A=1+", 4, "a value is missing"),
        ("A=(1+2", 6, "a closing bracket is missing"),
        ("A=B(1", 5, "a closing bracket is missing"),
        ("A(1)", 4, "an equals sign is missing"),
        ("A=Cls", 2, "Cls does not give a value"),
        ("A=1 B=2", 4, "a colon or a new line is missing before this"),
        ("=1", 0, "a statement cannot start here"),
        ("If A B\nEnd If", 5, "this is not part of the condition"),
        ("If Then End", 3, "a value is missing"),
    ] {
        let parsed = parse(source, Edition::AmosPro)?;
        let [found] = parsed.diagnostics() else {
            panic!("{source}: {:?}", parsed.diagnostics())
        };
        assert_eq!(found.kind(), DiagnosticKind::Invalid, "{source}");
        assert_eq!(found.range().start().to_usize(), offset, "{source}");
        assert_eq!(found.message(), message, "{source}");
        invariants::source_contract(source);
    }
    Ok(())
}

#[test]
fn a_block_holds_every_branch() -> Result<(), ParseError> {
    let source =
        "If A=1\nB=1\nElse If A=2\nB=2 : C=2\nElse If A=3\nElse\nIf C\nB=4\nEnd If\nEnd If\nEnd";
    assert_eq!(messages(source)?, [""; 0]);
    let parsed = parse(source, Edition::AmosPro)?;
    let [Statement::IfBlock(block), Statement::End(_)] = &statements(&parsed)[..] else {
        panic!("an If block and End")
    };
    assert_eq!(block.body().count(), 1);
    let bodies = block.else_ifs().map(|other| other.body().count());
    assert_eq!(bodies.collect::<Vec<_>>(), [2, 0]);
    let Some(otherwise) = block.otherwise() else {
        panic!("an Else")
    };
    assert!(matches!(
        &otherwise.body().collect::<Vec<_>>()[..],
        [Statement::IfBlock(_)]
    ));
    Ok(())
}

#[test]
fn then_ends_with_its_line() -> Result<(), ParseError> {
    let source = "If A Then B=1 : C=1 Else B=2 : C=2 : D=2\nEnd";
    assert_eq!(messages(source)?, [""; 0]);
    let parsed = parse(source, Edition::AmosPro)?;
    let [Statement::IfLine(line), Statement::End(_)] = &statements(&parsed)[..] else {
        panic!("an If line and End")
    };
    assert_eq!(line.body().count(), 2);
    assert_eq!(line.otherwise().map(|other| other.body().count()), Some(3));
    // An `Else` belongs to the nearest `If` on its line.
    let nested = parse("If A Then If B Then C=1 Else C=2", Edition::AmosPro)?;
    let [Statement::IfLine(outer)] = &statements(&nested)[..] else {
        panic!("one If line")
    };
    assert!(outer.otherwise().is_none());
    for source in [
        "If A : B=1 : Else B=2 : End If",
        "If A : If B Then C=1 : End If",
        "If A Then If B : C=1 : End If",
    ] {
        assert_eq!(messages(source)?, [""; 0], "{source}");
    }
    Ok(())
}

#[test]
fn a_block_without_its_end_is_reported() -> Result<(), ParseError> {
    assert_eq!(messages("If A\nB=1")?, ["If without End If"]);
    assert_eq!(messages("B=1\nEnd If")?, ["End If without If"]);
    assert_eq!(messages("Else")?, ["Else without If"]);
    assert_eq!(
        messages("If A\nElse\nElse\nEnd If")?,
        ["Else cannot come after Else"]
    );
    assert_eq!(
        messages("If A Then 100 Else 200")?,
        [
            "there is no label called 100",
            "there is no label called 200"
        ]
    );
    Ok(())
}

#[test]
fn deep_nesting_is_refused_and_does_not_crash() -> Result<(), ParseError> {
    for source in [
        format!("A={}1{}", "(".repeat(5000), ")".repeat(5000)),
        format!("A={}1", "Not ".repeat(5000)),
        "If A\n".repeat(5000),
        "If A Then ".repeat(5000),
        format!("A={}1", "B(".repeat(5000)),
    ] {
        let found = parse(&source, Edition::AmosPro)?;
        let mut found = found.diagnostics().iter();
        assert!(found.any(|found| found.message() == "this is nested too deeply"));
    }
    Ok(())
}

#[test]
fn a_menu_item_takes_up_to_four_strings() -> Result<(), ParseError> {
    for (source, expected) in [
        ("Menu$(1)=\"a\"", &[true][..]),
        ("Menu$(1,2)=\"a\",\"b\"", &[true, true]),
        ("Menu$(1)=,B$", &[false, true]),
        ("Menu$(1)=A$,,,D$", &[true, false, false, true]),
    ] {
        assert_eq!(messages(source)?, [""; 0], "{source}");
        let parsed = parse(source, Edition::AmosPro)?;
        let [Statement::MenuText(menu)] = &statements(&parsed)[..] else {
            panic!("{source} is one Menu$")
        };
        let given = menu
            .strings()
            .iter()
            .map(Option::is_some)
            .collect::<Vec<_>>();
        assert_eq!(given, expected, "{source}");
    }
    assert_eq!(
        messages("Menu$(1)=A$,B$,C$,D$,E$")?,
        ["a colon or a new line is missing before this"]
    );
    Ok(())
}
