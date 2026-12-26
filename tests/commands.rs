//! Ordinary commands, the commands with rules of their own, and which types of
//! value they take. Where a case was tried in the editors,
//! `corpus/editions/commands` records what each one said.

#[path = "support/invariants.rs"]
mod invariants;

use lang198x_amos::{DiagnosticKind, Edition, ParseError, parse};

fn reports(source: &str) -> Result<Vec<(DiagnosticKind, String)>, ParseError> {
    invariants::source_contract(source);
    let parsed = parse(source, Edition::AmosPro)?;
    let reports = parsed.diagnostics().iter();
    Ok(reports
        .map(|report| (report.kind(), report.message().to_owned()))
        .collect())
}

fn accepts(sources: &[&str]) -> Result<(), ParseError> {
    for source in sources {
        assert_eq!(reports(source)?, [], "{source}");
    }
    Ok(())
}

/// Checks that each source has one report, and what that says.
fn refuses(cases: &[(&str, &str)]) -> Result<(), ParseError> {
    for (source, message) in cases {
        let wanted = [(DiagnosticKind::Invalid, (*message).to_owned())];
        assert_eq!(reports(source)?, wanted, "{source}");
    }
    Ok(())
}

const NUMBER: &str = "this must be a number";
const TEXT: &str = "this must be a string";

#[test]
fn a_command_takes_any_form_in_the_table() -> Result<(), ParseError> {
    accepts(&[
        "Ink 1",
        "Ink 1,2",
        "Ink 1,2,3",
        "Cls",
        "Cls 1",
        "Cls 1,2,3 To 4,5",
        "Load \"a\"",
        "Load \"a\",5",
        "Screen Open 0,320,200,16,Lowres",
        "Screen Copy 1 To 2",
        "Screen Copy 1,2,3,4,5 To 6,7,8",
        "Colour 1,$FFF",
    ])?;
    refuses(&[
        ("Ink", "Ink needs a value"),
        ("Ink 1,2,3,4", "Ink does not take these values"),
        ("Plot 1 To 2", "Plot does not take these values"),
        ("Colour 1", "Colour does not take one value"),
        ("Wait Key 1", "Wait Key takes no values"),
        ("Screen", "Screen needs a value"),
    ])
}

#[test]
fn a_value_can_be_left_out_beside_a_comma() -> Result<(), ParseError> {
    accepts(&[
        "Ink ,2",
        "Ink 1,",
        "Screen Display 1,,40,,",
        "Print At(,5)",
        "Call 1,,2",
        "Palette 1,,3",
        "Print A+,1",
    ])?;
    refuses(&[
        // It counts as a number.
        ("Load ,5", TEXT),
        ("Print -,1", "a value is missing"),
        ("A=1+", "a value is missing"),
    ])
}

#[test]
fn types_must_agree() -> Result<(), ParseError> {
    accepts(&[
        "A=B$=C$",
        "A$=B$-C$",
        "A#=1+2.5",
        "A$=Max(\"a\",\"b\")",
        "A$=Left$(B$,2)",
        "Repeat\nUntil A$",
        "Goto A$",
    ])?;
    refuses(&[
        ("Ink \"a\"", NUMBER),
        ("Load 5", TEXT),
        ("A=\"x\"", NUMBER),
        ("A$=5", TEXT),
        ("If A$=5 Then End", TEXT),
        ("A$=B$*2", NUMBER),
        ("A=Len(5)", TEXT),
        ("A=Not B$", NUMBER),
        ("A(\"x\")=1", NUMBER),
        ("A=Max(1,\"a\")", NUMBER),
        ("X Mouse=\"a\"", NUMBER),
        ("For A=1 To \"x\"\nNext", NUMBER),
        ("On A$ Goto L1\nL1:", NUMBER),
        ("Print Using 5;6", TEXT),
        ("Def Fn F(A)=\"a\"", NUMBER),
        ("FOO[\"a\"]\nProcedure FOO[A]\nEnd Proc", NUMBER),
        ("FOO[1]\nProcedure FOO[A$]\nEnd Proc", TEXT),
    ])
}

#[test]
fn a_function_takes_its_own_arguments() -> Result<(), ParseError> {
    accepts(&["A=Colour(1)", "A=Rnd(5)", "A=Varptr(A$)", "Print Param$"])?;
    refuses(&[
        ("A=Rnd", "Rnd needs a value"),
        ("A=Rnd()", "Rnd needs a value"),
        ("A=Rnd(1,2)", "Rnd does not take these values"),
        ("Rnd(5)", "Rnd cannot start a statement"),
        ("A=Varptr(5)", "this needs a variable in brackets"),
        ("A=Match(K,1)", "this needs an item of an array in brackets"),
        ("A=Array(K)", "this needs an item of an array in brackets"),
        ("Vdialog$(1,0)=Array(K$(0))", TEXT),
    ])?;
    accepts(&["A=Match(K$(0),\"x\")", "Vdialog(1,0)=Array(K$(0))"])
}

#[test]
fn only_professional_wants_a_number_in_a_condition() -> Result<(), ParseError> {
    // Only Professional has `Else If`.
    refuses(&[("If 1\nElse If A$\nEnd If", NUMBER)])?;
    for source in ["If A$ Then End", "Do\nExit If A$\nLoop"] {
        refuses(&[(source, NUMBER)])?;
        for edition in [Edition::EasyAmos, Edition::Amos] {
            let parsed = parse(source, edition)?;
            assert_eq!(parsed.diagnostics(), [], "{source}");
        }
    }
    Ok(())
}

#[test]
fn the_creator_compares_only_numbers() -> Result<(), ParseError> {
    let source = "A$=Max(B$,C$)";
    accepts(&[source])?;
    assert_eq!(parse(source, Edition::EasyAmos)?.diagnostics(), []);
    assert!(!parse(source, Edition::Amos)?.diagnostics().is_empty());
    Ok(())
}

#[test]
fn a_form_that_amos_misreads_is_not_called_right_or_wrong() -> Result<(), ParseError> {
    let message = "Add with a third value but no To is not supported";
    let wanted = [(DiagnosticKind::Unsupported, message.to_owned())];
    assert_eq!(reports("Add A,1,2")?, wanted);
    Ok(())
}

#[test]
fn commands_that_change_variables() -> Result<(), ParseError> {
    accepts(&[
        "Inc A",
        "Dec A(1)",
        "Add A,1",
        "Add A,1,2 To 5",
        "Swap A,B#",
        "Swap A$,B$(1)",
        "Sort A(0)",
        "Mid$(A$,1,2)=\"x\"",
        "Left$(A$,2)=\"y\"",
    ])?;
    refuses(&[
        ("Inc A$", NUMBER),
        ("Inc 5", "a variable is missing"),
        ("Add A", "a comma is missing"),
        ("Swap A,A$", NUMBER),
        ("Sort A", "this must be an item of an array"),
        ("Mid$(\"a\",1)=\"b\"", "this can only change a variable"),
        ("Mid$(A$,1)=5", TEXT),
    ])
}

#[test]
fn commands_that_read_and_send() -> Result<(), ParseError> {
    accepts(&[
        "Input A",
        "Input \"n\";A,B$",
        "Input \"n\";A;",
        "Line Input A$",
        "Input #1,A,B$",
        "Line Input #1,A$",
        "Lprint 1;2",
        "Field 1,10 As A$,5 As B$",
        "Call 1,\"a\",A",
        "Follow",
        "Follow A,B$",
        "Set Buffer 20",
    ])?;
    refuses(&[
        ("Input \"n\",A", "a semicolon is missing after this prompt"),
        ("Input 5;A", TEXT),
        ("Input #1", "a comma is missing"),
        ("Field 1,10", "As is missing"),
        ("Field 1,10 As A", TEXT),
        ("Set Buffer A", "a whole number is missing"),
    ])
}

#[test]
fn commands_for_colours_shapes_and_channels() -> Result<(), ParseError> {
    accepts(&[
        "Default Palette 1,2",
        "Fade 1",
        "Fade 1,2,,3",
        "Fade 1 To 2",
        "Fade 1 To 2,3",
        "Polyline 1,2 To 3,4 To 5,6",
        "Polygon To 3,4",
        "Channel 1 To Sprite 2",
        "Channel 1 To Screen Display 2",
        "Channel 1 To 5",
    ])?;
    refuses(&[
        ("Polyline 1 To 2", "a comma is missing"),
        ("Channel 1", "To is missing"),
        ("Channel 1 To Plot 2", "Plot does not give a value"),
    ])
}

#[test]
fn commands_for_menus() -> Result<(), ParseError> {
    accepts(&[
        "Menu Del",
        "Menu Del(1)",
        "Set Menu(1,2) To 3,4",
        "Menu Key(1,1) To \"a\"",
        "Menu Key(1,1) To 3,4",
        "Menu Key(1)",
        "Menu Line 1",
        "Menu Active(1,2)",
        "Menu Calc",
    ])?;
    refuses(&[
        ("Set Menu 1 To 3,4", "the item of the menu is missing"),
        ("Set Menu(1) To 3", "a comma is missing"),
        ("Menu Line A$", NUMBER),
        ("Menu Active(A$)", NUMBER),
    ])
}
