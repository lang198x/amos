//! The list of commands, and finding the value that a place is in.

use lang198x_amos::{
    CommandInfo, Edition, Separator, Signature, Usage, ValueAt, ValueType, commands, value_at,
};

fn named(edition: Edition, name: &str) -> CommandInfo {
    let found = commands(edition)
        .into_iter()
        .find(|command| command.name() == name);
    let Some(found) = found else {
        panic!("{name} is a command")
    };
    found
}

/// Shows a signature as `n,n To n`, with `$` for a string.
fn shown(signature: &Signature) -> String {
    let mut text = String::new();
    for (index, value) in signature.values().iter().enumerate() {
        if let Some(before) = index.checked_sub(1) {
            text += match signature.separators()[before] {
                Separator::To => " To ",
                _ => ",",
            };
        }
        text += match value {
            ValueType::Text => "$",
            ValueType::Any => "?",
            _ => "n",
        };
    }
    text
}

fn all(usage: &Usage) -> Vec<String> {
    usage.signatures().iter().map(shown).collect()
}

/// Finds the value at the `|` in `text`, which is not part of the program.
fn at_mark(text: &str) -> Option<ValueAt> {
    let Some(offset) = text.find('|') else {
        panic!("{text} has a mark")
    };
    value_at(&text.replacen('|', "", 1), Edition::AmosPro, offset)
}

/// The name, the value and the signature that fits, such as `Ink 1 n,n`.
fn place(text: &str) -> String {
    at_mark(text).map_or_else(
        || "nothing".to_owned(),
        |found| {
            let fits = found.signature().map(|index| &found.signatures()[index]);
            let fits = fits.map_or_else(|| "?".to_owned(), shown);
            format!("{} {} {fits}", found.command().name(), found.index())
        },
    )
}

#[test]
fn a_command_lists_its_signatures() {
    let ink = named(Edition::AmosPro, "Ink");
    assert_eq!(all(ink.statement()), ["n", "n,n", "n,n,n"]);
    assert_eq!(ink.value(), &Usage::No);
    assert_eq!(ink.extension(), None);
    assert!(!ink.is_settable());

    let bar = named(Edition::AmosPro, "Bar");
    assert_eq!(all(bar.statement()), ["n,n To n,n"]);
}

#[test]
fn a_name_can_be_a_statement_and_a_function() {
    let colour = named(Edition::AmosPro, "Colour");
    assert_eq!(all(colour.statement()), ["n,n"]);
    assert_eq!(all(colour.value()), ["n"]);
    let gives = |usage: &Usage| usage.signatures()[0].gives();
    assert_eq!(gives(colour.statement()), None);
    assert_eq!(gives(colour.value()), Some(ValueType::Number));
    let upper = named(Edition::AmosPro, "Upper$");
    assert_eq!(gives(upper.value()), Some(ValueType::Text));
}

#[test]
fn a_reserved_variable_can_be_set() {
    let x_mouse = named(Edition::AmosPro, "X Mouse");
    assert!(x_mouse.is_settable());
    assert_eq!(x_mouse.statement(), &Usage::No);
    assert_eq!(all(x_mouse.value()), [""]);
}

#[test]
fn rules_that_the_table_lacks_are_marked() {
    for name in [
        "If", "Input", "Palette", "End If", "Next", "Rem", "Include", "Mid$",
    ] {
        let command = named(Edition::AmosPro, name);
        assert_eq!(command.statement(), &Usage::OwnRules, "{name}");
    }
    for name in ["Varptr", "Match", "Fn", "X Menu"] {
        let command = named(Edition::AmosPro, name);
        assert_eq!(command.value(), &Usage::OwnRules, "{name}");
    }
    for name in ["Then", "To", "Mod", "Not"] {
        let command = named(Edition::AmosPro, name);
        assert_eq!(command.statement(), &Usage::No, "{name}");
        assert_eq!(command.value(), &Usage::No, "{name}");
    }
}

#[test]
fn editions_have_their_own_commands() {
    let has = |edition, name: &str| {
        commands(edition)
            .iter()
            .any(|command| command.name() == name)
    };
    assert!(has(Edition::AmosPro, "Multi Wait"));
    assert!(!has(Edition::Amos, "Multi Wait"));
    assert!(has(Edition::EasyAmos, "Tutor"));
    assert!(!has(Edition::AmosPro, "Tutor"));

    // The Creator compares numbers only.
    let min = |edition| named(edition, "Min").value().signatures()[0].clone();
    assert_eq!(shown(&min(Edition::Amos)), "n,n");
    assert_eq!(shown(&min(Edition::AmosPro)), "?,?");
}

#[test]
fn extensions_supplied_with_amos_say_their_slot() {
    assert_eq!(named(Edition::AmosPro, "Bell").extension(), Some(1));
    let extensions = commands(Edition::AmosPro);
    // TOME was sold separately, so plain text does not know its names.
    assert!(!extensions.iter().any(|command| command.name() == "Map Do"));
}

#[test]
fn names_are_in_order_and_come_once() {
    for edition in [Edition::EasyAmos, Edition::Amos, Edition::AmosPro] {
        let names: Vec<_> = commands(edition)
            .iter()
            .map(|command| command.name().to_owned())
            .collect();
        assert!(names.is_sorted_by(|a, b| a < b), "{edition:?}");
        assert!(names.len() > 400, "{edition:?}");
    }
}

#[test]
fn a_place_is_in_a_value_of_its_command() {
    assert_eq!(place("Ink |1"), "Ink 0 n");
    assert_eq!(place("Ink 1|,2,3"), "Ink 0 n,n,n");
    assert_eq!(place("Ink 1,2,|3"), "Ink 2 n,n,n");
    assert_eq!(place("Bar 1,2 To |3,4"), "Bar 2 n,n To n,n");
    assert_eq!(place("Bar 1,2 T|o 3,4"), "Bar 1 n,n To n,n");
    assert_eq!(place("Cls : Ink |1 : Cls 2"), "Ink 0 n");
    assert_eq!(place("Print 1\nInk 5,|6\nCls"), "Ink 1 n,n");
    assert_eq!(place("START: Ink |1"), "Ink 0 n");
    assert_eq!(place("If A=1 Then Ink |1 Else Cls 2"), "Ink 0 n");
    assert_eq!(place("If A=1 Then Ink 1 Else Cls |2"), "Cls 0 n");
    assert_eq!(place("Trap Ink 1,|2"), "Ink 1 n,n");
}

#[test]
fn a_place_can_be_in_a_function() {
    assert_eq!(place("Ink Rnd(|6),2"), "Rnd 0 n");
    assert_eq!(place("Ink Rnd(6),|2"), "Ink 1 n,n");
    assert_eq!(place("Ink Rnd(6)|,2"), "Ink 0 n,n");
    assert_eq!(place("A=Min(1,Max(2,|3))"), "Max 1 ?,?");
    assert_eq!(place("A=Min(1,Max(2,3)|)"), "Min 1 ?,?");
    // The first brackets belong to the statement's value.
    assert_eq!(place("Colour (1+2),|3"), "Colour 1 n,n");
    assert_eq!(place("Print Colour(|1)"), "Colour 0 n");
    assert_eq!(place("Mid$(A$,|1)=B$"), "Mid$ 1 $,n");
}

#[test]
fn an_item_of_an_array_keeps_its_own_commas() {
    assert_eq!(place("Ink A(1,|2),3"), "Ink 0 n,n");
    assert_eq!(place("Ink A(1,2),|3"), "Ink 1 n,n");
}

#[test]
fn a_comma_in_a_string_is_not_a_separator() {
    assert_eq!(place("Text 1,2,\"a,b|\""), "Text 2 n,n,$");
    assert_eq!(place("Text 1,2,\"a,b|"), "Text 2 n,n,$");
}

#[test]
fn half_a_line_is_enough() {
    assert_eq!(place("Ink |"), "Ink 0 n");
    assert_eq!(place("Ink 1,|"), "Ink 1 n,n");
    assert_eq!(place("Ink 1,,|"), "Ink 2 n,n,n");
    assert_eq!(place("Ink 1,Rnd(|"), "Rnd 0 n");
    assert_eq!(place("Ink 1,Rnd(|\nCls"), "Rnd 0 n");
    assert_eq!(place("Bar 1,|"), "Bar 1 n,n To n,n");
    // A bracket that nothing opened ends nothing.
    assert_eq!(place("Ink 1),|2"), "Ink 1 n,n");
}

#[test]
fn values_that_fit_no_signature_still_have_a_place() {
    assert_eq!(place("Ink 1,2,3,|4"), "Ink 3 ?");
    assert_eq!(place("Ink 1 To |2"), "Ink 1 ?");
    assert_eq!(place("Input A,|B"), "Input 1 ?");
    assert_eq!(place("Input \"Name\";|A$"), "Input 1 ?");
    assert_eq!(place("Field 1,28 As |NAME$"), "Field 2 ?");
    assert_eq!(place("Polygon To 1,|2 To 3,4"), "Polygon 1 ?");
    assert_eq!(place("Wait Vbl |"), "Wait Vbl 0 ");
}

#[test]
fn some_places_are_in_no_value() {
    for text in [
        "|Ink 1",
        "I|nk 1",
        "Ink|",
        "SCORE=|1",
        "' Ink |1",
        "Rem Ink 1,|2",
        "Ink 1 : |",
        "Rnd|(6)",
        "FOO[|1]",
        "|",
    ] {
        // `Rem` is a comment from its first letter.
        assert_eq!(place(text), "nothing", "{text}");
    }
    assert_eq!(value_at("Ink 1", Edition::AmosPro, 6), None);
}

#[test]
fn a_place_says_where_the_name_is() {
    let source = "Cls\r\n  Screen Open 0,";
    let found = value_at(source, Edition::AmosPro, source.len());
    let Some(found) = found else {
        panic!("it is in Screen Open")
    };
    assert_eq!(&source[found.name()], "Screen Open");
    assert!(found.is_statement());
    assert_eq!(found.index(), 1);
}
