//! What the typed views of loops, jumps, procedures, data and commands give back.

#[path = "support/invariants.rs"]
mod invariants;

use invariants::{statements, text};
use lang198x_amos::ast::{Call, Expression, Statement, Target, View};
use lang198x_amos::syntax::SyntaxToken;
use lang198x_amos::{Edition, ParseError, parse};

/// The first statement of a program that has nothing wrong with it.
fn first(source: &str) -> Result<Statement, ParseError> {
    let parsed = parse(source, Edition::AmosPro)?;
    assert!(parsed.diagnostics().is_empty(), "{source}");
    let Some(first) = statements(&parsed).into_iter().next() else {
        panic!("{source} has a statement")
    };
    Ok(first)
}

fn shown(view: Option<impl View>) -> String {
    view.map_or_else(|| "none".to_owned(), |view| text(&view))
}

fn word(token: Option<SyntaxToken>) -> String {
    token.map_or_else(|| "none".to_owned(), |token| token.text().to_owned())
}

fn all(views: impl Iterator<Item = impl View>) -> Vec<String> {
    views.map(|view| text(&view)).collect()
}

fn names(calls: impl Iterator<Item = Call>) -> Vec<String> {
    calls.map(|call| word(call.name())).collect()
}

/// Checks that the first statement is of one kind, and gives its view.
macro_rules! view {
    ($kind:ident, $source:expr) => {{
        let found = first($source)?;
        let Statement::$kind(view) = found else {
            panic!("{} gave {found:?}", $source)
        };
        view
    }};
}

const END: &str = "\nL1:\nL2:\nProcedure FOO\nEnd Proc";

#[test]
fn loops_give_their_condition_and_body() -> Result<(), ParseError> {
    let repeat = view!(RepeatLoop, "Repeat\nPrint 1\nPrint 2\nUntil A>3");
    assert_eq!(shown(repeat.until()), "A>3");
    assert_eq!(all(repeat.body()), ["Print 1", "Print 2"]);

    let while_loop = view!(WhileLoop, "While A<3\nPrint 1\nWend");
    assert_eq!(shown(while_loop.condition()), "A<3");
    assert_eq!(all(while_loop.body()), ["Print 1"]);

    let forever = view!(DoLoop, "Do\nPrint 1\nExit If A=1,1\nExit\nExit 1\nLoop");
    let body: Vec<_> = forever.body().collect();
    let [
        _,
        Statement::Exit(condition),
        Statement::Exit(plain),
        Statement::Exit(count),
    ] = &body[..]
    else {
        panic!("unexpected body: {body:?}")
    };
    assert_eq!(shown(condition.condition()), "A=1");
    assert_eq!(shown(condition.loops()), "1");
    assert_eq!(shown(plain.condition()), "none");
    assert_eq!(shown(plain.loops()), "none");
    assert_eq!(shown(count.condition()), "none");
    assert_eq!(shown(count.loops()), "1");

    let counted = view!(ForLoop, "For A(1)=1 To 2\nNext");
    assert_eq!(shown(counted.variable()), "A(1)");
    assert_eq!(shown(counted.step()), "none");
    assert_eq!(shown(counted.next().and_then(|next| next.value())), "none");
    Ok(())
}

#[test]
fn jumps_give_where_they_go() -> Result<(), ParseError> {
    let label = view!(LabelDef, "L1:\nGosub L1");
    assert_eq!(word(label.token()), "L1:");
    let gosub = view!(Gosub, "Gosub L1\nL1:");
    let Some(Target::Label(label)) = gosub.target() else {
        panic!("this goes to a label")
    };
    assert_eq!(word(label.token()), "L1");
    assert!(matches!(
        view!(Goto, "Goto 100+A").target(),
        Some(Target::Computed(Expression::Binary(_)))
    ));
    assert!(view!(Restore, "Restore").target().is_none());
    assert_eq!(shown(view!(Restore, "Restore L1\nL1:").target()), "L1");
    assert_eq!(shown(view!(Resume, "Resume Label L1\nL1:").target()), "L1");
    assert!(view!(Resume, "Resume Next").target().is_none());
    Ok(())
}

#[test]
fn events_give_their_value_and_what_they_do() -> Result<(), ParseError> {
    let on = view!(On, &format!("On A+1 Goto L1,L2{END}"));
    assert_eq!(shown(on.value()), "A+1");
    assert_eq!(all(on.targets()), ["L1", "L2"]);
    assert_eq!(on.calls().count(), 0);
    let on = view!(On, &format!("On A Proc FOO,FOO{END}"));
    assert_eq!(names(on.calls()), ["FOO", "FOO"]);
    assert_eq!(on.targets().count(), 0);

    let error = view!(OnError, &format!("On Error Goto L1{END}"));
    assert_eq!(all(error.targets()), ["L1"]);
    let error = view!(OnError, &format!("On Error Proc FOO{END}"));
    assert_eq!(names(error.calls()), ["FOO"]);

    let menu = view!(OnMenu, &format!("On Menu Gosub L1,L2{END}"));
    assert_eq!(all(menu.targets()), ["L1", "L2"]);
    let menu = view!(OnMenu, &format!("On Menu Proc FOO{END}"));
    assert_eq!(names(menu.calls()), ["FOO"]);

    let on_break = view!(OnBreak, &format!("On Break Proc FOO{END}"));
    assert_eq!(names(on_break.call().into_iter()), ["FOO"]);

    let every = view!(Every, &format!("Every 50 Gosub L1{END}"));
    assert_eq!(shown(every.value()), "50");
    assert_eq!(shown(every.target()), "L1");
    assert!(every.call().is_none());
    let every = view!(Every, &format!("Every 50 Proc FOO{END}"));
    assert_eq!(names(every.call().into_iter()), ["FOO"]);
    assert!(every.target().is_none());
    assert!(view!(Every, "Every Off").value().is_none());

    assert_eq!(shown(view!(RaiseError, "Error 20").value()), "20");
    let trap = view!(Trap, "Trap Print 1");
    assert!(matches!(trap.statement(), Some(Statement::Print(_))));
    Ok(())
}

#[test]
fn procedures_and_functions_give_their_parts() -> Result<(), ParseError> {
    let procedure = view!(Procedure, "Procedure P[A]\nPop Proc[2]\nEnd Proc");
    assert_eq!(word(procedure.name()), "P");
    assert_eq!(all(procedure.parameters().into_iter()), ["A"]);
    assert!(procedure.end().is_some_and(|end| end.value().is_none()));
    let Some(Statement::PopProc(pop)) = procedure.body().next() else {
        panic!("the body is Pop Proc")
    };
    assert_eq!(shown(pop.value()), "2");
    assert!(
        view!(Procedure, "Procedure P\nEnd Proc")
            .parameters()
            .is_empty()
    );

    let function = view!(DefFn, "Def Fn AREA(W,H)=W*H");
    assert_eq!(word(function.name()), "AREA");
    assert_eq!(all(function.parameters().into_iter()), ["W", "H"]);
    assert_eq!(shown(function.value()), "W*H");
    Ok(())
}

#[test]
fn lists_of_names_give_each_name() -> Result<(), ParseError> {
    assert_eq!(
        all(view!(Dim, "Dim A(1),B$(2,2)").variables()),
        ["A(1)", "B$(2,2)"]
    );
    assert_eq!(all(view!(Read, "Read A,B$(1)").variables()), ["A", "B$(1)"]);
    assert_eq!(
        all(view!(Shared, "Shared A,B$()").variables()),
        ["A", "B$()"]
    );
    assert_eq!(all(view!(Global, "Global A#").variables()), ["A#"]);
    let values = view!(Data, "Data 1,,\"a\"").values();
    let values: Vec<_> = values.into_iter().map(shown).collect();
    assert_eq!(values, ["1", "none", "\"a\""]);
    Ok(())
}

#[test]
fn a_command_gives_its_name_and_values() -> Result<(), ParseError> {
    for (source, name, wanted) in [
        ("Cls", "Cls", vec![]),
        ("Ink 1,2", "Ink", vec!["1", "2"]),
        ("Ink ,2", "Ink", vec!["none", "2"]),
        ("Ink 1,", "Ink", vec!["1", "none"]),
        ("Bar 1,2 To 3,4", "Bar", vec!["1", "2", "3", "4"]),
        ("Polygon To 3,4", "Polygon", vec!["3", "4"]),
        ("Channel 1 To Sprite 2", "Channel", vec!["1", "2"]),
        ("Field 1,2 As A$", "Field", vec!["1", "2", "A$"]),
        ("Input \"n\";A,B$", "Input", vec!["\"n\"", "A", "B$"]),
        ("Input A;", "Input", vec!["A"]),
    ] {
        let command = view!(Command, source);
        let values = command.values().into_iter().map(shown).collect::<Vec<_>>();
        assert_eq!(
            (command.name().as_str(), values),
            (name, wanted.iter().map(ToString::to_string).collect()),
            "{source}"
        );
        assert!(command.item().is_none(), "{source}");
    }
    let command = view!(Command, "Set Menu(1,2) To 3,4");
    assert_eq!(command.name(), "Set Menu");
    assert_eq!(shown(command.item()), "(1,2)");
    let values: Vec<_> = command.values().into_iter().map(shown).collect();
    assert_eq!(values, ["3", "4"]);
    Ok(())
}
