//! Loops, labels, jumps, procedures and data. Where a case was tried in the
//! editors, `corpus/editions/structure` records what each one said.

#[path = "support/invariants.rs"]
mod invariants;

use invariants::{statements, text};
use lang198x_amos::ast::{Statement, Target};
use lang198x_amos::{DiagnosticKind, Edition, ParseError, parse};

fn reports(source: &str) -> Result<Vec<(DiagnosticKind, String)>, ParseError> {
    invariants::source_contract(source);
    let parsed = parse(source, Edition::AmosPro)?;
    let reports = parsed.diagnostics().iter();
    Ok(reports
        .map(|report| (report.kind(), report.message().to_owned()))
        .collect())
}

fn accepts(source: &str) -> Result<(), ParseError> {
    assert_eq!(reports(source)?, [], "{source}");
    Ok(())
}

fn refuses(source: &str, message: &str) -> Result<(), ParseError> {
    let wanted = [(DiagnosticKind::Invalid, message.to_owned())];
    assert_eq!(reports(source)?, wanted, "{source}");
    Ok(())
}

fn cannot_read(source: &str, message: &str) -> Result<(), ParseError> {
    let wanted = [(DiagnosticKind::Unsupported, message.to_owned())];
    assert_eq!(reports(source)?, wanted, "{source}");
    Ok(())
}

#[test]
fn loops_hold_their_statements() -> Result<(), ParseError> {
    for source in [
        "For I=1 To 10 Step 2\nPrint I\nNext I",
        "For I=1 To 2 : Next",
        "For A(1)=1 To 2\nNext A(1)",
        "For I=1 To 2\nNext i",
        "Repeat\nA=A+1\nUntil A>3",
        "While A<3 : A=A+1 : Wend",
        "Do\nExit\nLoop",
        "If A Then For I=1 To 3 : Print I : Next I : Print 4",
        "For I=1 To 2\nIf A\nRepeat\nUntil A\nEnd If\nNext I",
    ] {
        accepts(source)?;
        assert_eq!(statements(&parse(source, Edition::AmosPro)?).len(), 1);
    }
    let parsed = parse("For I=1 To 9 Step 2\nPrint I\nNext I", Edition::AmosPro)?;
    let [Statement::ForLoop(found)] = &statements(&parsed)[..] else {
        panic!("this is one loop")
    };
    let parts = [found.variable(), found.from(), found.to(), found.step()];
    let parts = parts.map(|part| part.map(|part| text(&part)));
    assert_eq!(
        parts,
        ["I", "1", "9", "2"].map(|part| Some(part.to_owned()))
    );
    assert_eq!(found.body().count(), 1);
    let next = found.next().and_then(|next| next.value());
    assert_eq!(next.map(|name| text(&name)), Some("I".to_owned()));
    Ok(())
}

#[test]
fn a_loop_needs_its_own_end() -> Result<(), ParseError> {
    refuses(
        "For I=1 To 2\nNext J",
        "this is not the variable of its For",
    )?;
    refuses("Repeat\nPrint 1", "Repeat without Until")?;
    refuses("Next I", "Next without For")?;
    refuses("Wend : Print 1", "Wend without While")?;
    refuses("For I=1 To 2\nRepeat\nNext I", "Repeat without Until")?;
    assert_eq!(
        reports("Do\nNext I")?
            .iter()
            .map(|(_, message)| &message[..])
            .collect::<Vec<_>>(),
        ["Do without Loop", "Next without For"]
    );
    refuses("For 1=1 To 2\nNext", "a variable is missing")?;
    refuses("For I=1\nNext I", "To is missing")
}

#[test]
fn a_loop_that_crosses_an_if_is_not_called_wrong() -> Result<(), ParseError> {
    cannot_read(
        "For I=1 To 2\nIf I=1\nNext I\nEnd If",
        "this loop ends inside an If that starts in it",
    )?;
    cannot_read(
        "If A\nFor I=1 To 2\nEnd If\nNext I",
        "this If has a loop in it that ends after it",
    )?;
    let reports = reports("If A Then Do\nExit 3\nLoop\nPrint 1")?;
    assert!(
        reports
            .iter()
            .all(|(kind, _)| *kind == DiagnosticKind::Unsupported),
        "{reports:?}"
    );
    Ok(())
}

#[test]
fn exit_counts_the_loops_around_it() -> Result<(), ParseError> {
    accepts("Do\nDo\nExit 2\nExit If A,2\nExit If A=1\nExit $2\nLoop\nLoop")?;
    refuses("Do\nExit 2\nLoop", "there are not enough loops to leave")?;
    refuses("Exit", "there are not enough loops to leave")?;
    refuses(
        "Do\nExit If A,2\nLoop",
        "there are not enough loops to leave",
    )?;
    refuses(
        "Do\nExit 1+1\nLoop",
        "a colon or a new line is missing before this",
    )?;
    refuses(
        "Do\nExit If A,B\nLoop",
        "the number of loops to leave is missing",
    )?;
    refuses(
        "Do\nLoop\nProcedure P\nExit\nEnd Proc",
        "there are not enough loops to leave",
    )
}

#[test]
fn a_jump_goes_to_a_label_of_its_own_part() -> Result<(), ParseError> {
    accepts("BEGIN:\nGoto begin\nGosub BEGIN\nReturn")?;
    accepts("10 Print\nGoto 10\nRestore 20\n20 Data 5")?;
    accepts("If A Then 10 Else 20\n10 Print\n20 Print")?;
    // AMOS works out anything but a name on its own when the program runs.
    accepts("Goto 100+1\nGoto A$\nGoto 99\nRestore 99")?;
    refuses("Goto NOWHERE", "there is no label called NOWHERE")?;
    refuses("If A Then 99", "there is no label called 99")?;
    refuses("L:\nPrint 1\nL:", "this label is defined twice")?;
    accepts("L:\nProcedure P\nL:\nGoto L\nEnd Proc")?;
    refuses(
        "Goto L\nProcedure P\nL:\nEnd Proc",
        "there is no label called L",
    )?;
    refuses(
        "L:\nProcedure P\nGoto L\nEnd Proc",
        "there is no label called L",
    )?;
    let parsed = parse("Goto L\nGoto A+1\nL:", Edition::AmosPro)?;
    let [
        Statement::Goto(label),
        Statement::Goto(computed),
        Statement::LabelDef(_),
    ] = &statements(&parsed)[..]
    else {
        panic!("two jumps and a label")
    };
    assert!(matches!(label.target(), Some(Target::Label(_))));
    assert!(matches!(computed.target(), Some(Target::Computed(_))));
    Ok(())
}

#[test]
fn events_and_errors_name_labels_and_procedures() -> Result<(), ParseError> {
    let rest = "\nL1:\nL2:\nProcedure FOO\nEnd Proc";
    for source in [
        "On A Goto L1,L2",
        "On A+1 Gosub L1,L2",
        "On A Proc FOO,FOO",
        "On Error Goto L1",
        "On Error Proc FOO",
        "On Error",
        "On Break Proc FOO",
        "On Menu Proc FOO,FOO",
        "On Menu Goto L1,L2",
        "On Menu On : On Menu Off : On Menu Del",
        "Every 50 Gosub L1",
        "Every 50 Proc FOO",
        "Every On : Every Off",
        "Resume : Resume Next : Resume Label : Resume Label L1 : Resume L1",
        "Trap A=1",
        "Error 20",
        "Pop : Return",
    ] {
        accepts(&format!("{source}{rest}"))?;
    }
    refuses("On A Goto L1", "there is no label called L1")?;
    refuses("On Menu Proc P", "there is no procedure called P")?;
    refuses("On A Print", "Goto, Gosub or Proc is missing")?;
    refuses("Every 50 Goto L1\nL1:", "Gosub or Proc is missing")?;
    refuses("Trap", "the statement after Trap is missing")
}

#[test]
fn a_call_fits_a_procedure() -> Result<(), ParseError> {
    let foo = "\nProcedure FOO[A,B$]\nPrint A;B$\nEnd Proc[A+1]";
    accepts(&format!("FOO[1,\"a\"]\nfoo[2,A$] : Proc FOO[3,B$]{foo}"))?;
    refuses(
        &format!("FOO[1]{foo}"),
        "FOO has 2 parameters, but this gives it 1",
    )?;
    refuses(
        &format!("FOO{foo}"),
        "FOO has 2 parameters, but this gives it 0",
    )?;
    refuses("Prit", "there is no procedure called Prit")?;
    refuses("FOO[]\nProcedure FOO\nEnd Proc", "a value is missing")?;
    accepts("FOO:\nFOO\nProcedure FOO\nEnd Proc")?;
    let parsed = parse(&format!("FOO[1,\"a\"]{foo}"), Edition::AmosPro)?;
    let [Statement::Call(call), Statement::Procedure(procedure)] = &statements(&parsed)[..] else {
        panic!("a call and a procedure")
    };
    let values = call.arguments().map(|arguments| arguments.values().len());
    assert_eq!(values, Some(2));
    let names = procedure.parameters();
    let names: Vec<_> = names.iter().map(text).collect();
    assert_eq!(names, ["A", "B$"]);
    assert_eq!(procedure.body().count(), 1);
    let value = procedure.end().and_then(|end| end.value());
    assert_eq!(value.map(|value| text(&value)), Some("A+1".to_owned()));
    Ok(())
}

#[test]
fn a_procedure_has_lines_of_its_own() -> Result<(), ParseError> {
    accepts("Procedure P\nIf A Then Pop Proc[2]\nPop Proc\nEnd Proc")?;
    refuses("Procedure P\nPrint 1", "Procedure without End Proc")?;
    refuses("End Proc", "End Proc without Procedure")?;
    refuses("Pop Proc", "Pop Proc must be in a procedure")?;
    refuses(
        "Procedure P : A=1\nEnd Proc",
        "Procedure must be alone on its line",
    )?;
    refuses("L: Procedure P\n", "Procedure must come first on its line")?;
    refuses(
        "Procedure P\nEnd Proc\nProcedure p\nEnd Proc",
        "this procedure is defined twice",
    )?;
    refuses("Procedure P\nDo\nEnd Proc", "Do without Loop")?;
    // Professional does not read the rest of this line. The Creator refuses it.
    cannot_read(
        "Procedure P\nEnd Proc : Next : Print 1",
        "End Proc is not alone on its line",
    )
}

#[test]
fn names_and_data_are_read() -> Result<(), ParseError> {
    for source in [
        "Dim A(10),B$(2,2)",
        "Shared A,B$()",
        "Global A#,Q()",
        "Read A,B$(1)",
        "Data 1,\"two\",3+4",
        "Data 1,,2",
        "Restore",
        "L: Data 1\nRestore L",
        "Def Fn AREA(W,H)=W*H",
        "Def Fn UNIT=1",
    ] {
        accepts(source)?;
    }
    refuses("Dim A", "an array and its size are missing")?;
    refuses("Read 1", "a variable is missing")?;
    refuses("A=1 : Data 1", "Data must come first on its line")?;
    refuses("Shared A : Rem hi", "Shared must be alone on its line")?;
    refuses("A=1 : Global A", "Global must be alone on its line")?;
    refuses("Shared A(1)", "an array here has empty brackets")?;
    refuses("A=1 : Def Fn F=1", "Def Fn must be alone on its line")?;
    let parsed = parse("Data 1,,2", Edition::AmosPro)?;
    let [Statement::Data(data)] = &statements(&parsed)[..] else {
        panic!("this is one Data")
    };
    let values: Vec<_> = data.values().iter().map(Option::is_some).collect();
    assert_eq!(values, [true, false, true]);
    Ok(())
}

#[test]
fn a_program_that_includes_another_can_use_its_names() -> Result<(), ParseError> {
    cannot_read(
        "Include \"more\"\nGoto L\nFOO[1]",
        "Include is not supported yet",
    )
}

#[test]
fn deep_and_broken_structure_does_not_crash() -> Result<(), ParseError> {
    for source in [
        "Do\n".repeat(3000),
        "Do\nIf A\n".repeat(200) + &"Loop\nEnd If\n".repeat(200),
        "Trap ".repeat(3000),
        "Procedure P\n".repeat(300),
        "If A Then Do\n".repeat(300) + &"Loop\n".repeat(300),
        "Exit 99999999999999999999".to_owned(),
        "End Proc[".to_owned(),
    ] {
        assert!(!reports(&source)?.is_empty());
        let parsed = parse(&source, Edition::AmosPro)?;
        assert_eq!(parsed.tree().root().text(), source);
    }
    Ok(())
}

#[test]
fn some_forms_need_professional() -> Result<(), ParseError> {
    for (source, message) in [
        (
            "On Break Proc P\nProcedure P\nEnd Proc",
            "only AMOS Professional accepts On Break Proc",
        ),
        (
            "Procedure P\nPop Proc[2]\nEnd Proc[3]",
            "only AMOS Professional accepts a value after Pop Proc",
        ),
    ] {
        accepts(source)?;
        for edition in [Edition::EasyAmos, Edition::Amos] {
            let parsed = parse(source, edition)?;
            let found: Vec<_> = parsed.diagnostics().iter().collect();
            assert_eq!(found.len(), 1, "{source}");
            assert_eq!(found[0].message(), message);
            assert_eq!(found[0].kind(), DiagnosticKind::Invalid);
        }
    }
    let parsed = parse("Procedure P\nEnd Proc : Print 1", Edition::Amos)?;
    let found: Vec<_> = parsed.diagnostics().iter().collect();
    assert_eq!(found[0].kind(), DiagnosticKind::Invalid);
    accepts("Do\nProcedure P\nEnd Proc\nLoop")
}

#[test]
fn a_reserved_variable_can_be_given_a_value() -> Result<(), ParseError> {
    let source = "X Mouse=3";
    accepts(source)?;
    let parsed = parse(source, Edition::AmosPro)?;
    let [Statement::Assignment(assignment)] = &statements(&parsed)[..] else {
        panic!("this is one assignment")
    };
    let value = assignment.value().map(|value| text(&value));
    assert_eq!(value, Some("3".to_owned()));
    refuses("X Mouse 3", "an equals sign is missing")
}

#[test]
fn a_loop_with_a_broken_part_still_ends() -> Result<(), ParseError> {
    refuses("While\nPrint 1\nWend", "a value is missing")?;
    refuses("Repeat\nPrint 1\nUntil", "a value is missing")?;
    refuses("For I=1 To 2\nNext 1", "a variable is missing")?;
    refuses("Def Fn (A)=1", "the name of the function is missing")?;
    refuses("Def Fn F(A)", "an equals sign is missing")
}
