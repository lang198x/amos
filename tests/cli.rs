use lang198x_amos::ast::{SourceFile, View as _};
use std::process::Command;

fn command() -> Command {
    Command::new(env!("CARGO_BIN_EXE_lang198x-amos"))
}

#[test]
fn cli_and_library_share_the_supported_boundary() -> Result<(), Box<dyn std::error::Error>> {
    let root = env!("CARGO_MANIFEST_DIR");
    let good = command()
        .args([
            "check",
            "--profile",
            "amos-pro-2.00-observed",
            &format!("{root}/corpus/opening/sources/message.amos.txt"),
        ])
        .output()?;
    assert!(good.status.success());
    assert!(String::from_utf8_lossy(&good.stdout).contains("native compatibility not established"));
    let bad = command()
        .args([
            "check",
            "--profile",
            "amos-pro-2.00-observed",
            &format!("{root}/corpus/opening/sources/misspelt-command.amos.txt"),
        ])
        .output()?;
    assert_eq!(bad.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&bad.stderr).contains(":2:1: invalid:"));
    Ok(())
}

#[test]
fn profile_and_usage_errors_are_nonzero() -> Result<(), Box<dyn std::error::Error>> {
    let source = format!(
        "{}/corpus/opening/sources/message.amos.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    assert_eq!(
        command()
            .args(["check", "--profile", "latest", &source])
            .status()?
            .code(),
        Some(3)
    );
    assert_eq!(command().arg("check").status()?.code(), Some(64));
    assert!(command().arg("--help").status()?.success());
    Ok(())
}

#[test]
fn cli_checks_the_same_perfect_ten_fragment_as_the_library()
-> Result<(), Box<dyn std::error::Error>> {
    let path = format!(
        "{}/corpus/parser/perfect-ten.amos.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    let source = std::fs::read_to_string(&path)?;
    let checked = lang198x_amos::check(
        &source,
        &lang198x_amos::Profile {
            id: "amos-pro-2.00-observed",
            extensions: &[],
        },
    )?;
    assert_eq!(
        checked.status,
        lang198x_amos::CheckStatus::SupportedStructure
    );
    let output = command()
        .args(["check", "--profile", "amos-pro-2.00-observed", &path])
        .output()?;
    assert_eq!(output.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 statements"));
    Ok(())
}

/// Runs `inspect` on a file holding `bytes`, which are written by hand here.
fn inspect(name: &str, bytes: &[u8]) -> Result<std::process::Output, Box<dyn std::error::Error>> {
    run("inspect", name, bytes)
}

/// Runs a command that only reads a file, on one holding `bytes`.
fn run(
    subcommand: &str,
    name: &str,
    bytes: &[u8],
) -> Result<std::process::Output, Box<dyn std::error::Error>> {
    let path = std::env::temp_dir().join(format!(
        "lang198x-amos-{}-{}-{name}",
        std::process::id(),
        subcommand.replace(' ', "")
    ));
    std::fs::write(&path, bytes)?;
    let output = command().args(subcommand.split(' ')).arg(&path).output();
    let after = std::fs::read(&path);
    std::fs::remove_file(&path)?;
    assert_eq!(after?, bytes, "{subcommand} changed the file");
    Ok(output?)
}

#[test]
fn inspect_names_the_parts_of_a_saved_program() -> Result<(), Box<dyn std::error::Error>> {
    let basic = inspect(
        "basic",
        b"AMOS Basic V1.3 \0\0\0\x04\x01\x01\x01\x01AmBs\0\0",
    )?;
    assert_eq!(basic.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(basic.stdout)?.lines().collect::<Vec<_>>(),
        [
            "family: AMOS Basic (not the edition that saved it)",
            "header: 0..16, \"AMOS Basic V1.3 \"",
            "program: 20..24, 4 bytes, tokens not read",
            "banks: 24..30, 6 bytes, not checked",
        ]
    );
    let pro = inspect("pro", b"AMOS Pro101V\0\0\0\0\0\0\0\0")?;
    let text = String::from_utf8(pro.stdout)?;
    assert!(text.contains(r#""AMOS Pro101V\x00\x00\x00\x00""#), "{text}");
    assert!(text.contains("program: 20..20, 0 bytes"), "{text}");
    Ok(())
}

#[test]
fn inspect_refuses_what_it_cannot_split() -> Result<(), Box<dyn std::error::Error>> {
    let short = inspect("short", b"AMOS Basic V1.3 \0\0\0\x04\x01\x01")?;
    assert_eq!(short.status.code(), Some(1));
    assert!(short.stdout.is_empty());
    assert!(String::from_utf8(short.stderr)?.contains("cut short"));
    let text = inspect("text", b"Print \"Hello\"\n")?;
    assert_eq!(text.status.code(), Some(1));
    assert!(String::from_utf8(text.stderr)?.contains("not a saved AMOS program"));
    let missing = command().args(["inspect", "no-such-file.AMOS"]).status()?;
    assert_eq!(missing.code(), Some(64));
    assert_eq!(command().arg("inspect").status()?.code(), Some(64));
    Ok(())
}

/// A saved program holding `lines`, each without its length and end.
fn saved(lines: &[&[u8]]) -> Result<Vec<u8>, std::num::TryFromIntError> {
    let mut body = Vec::new();
    for line in lines {
        body.push(u8::try_from(line.len().div_ceil(2) + 2)?);
        body.push(1);
        body.extend_from_slice(line);
        body.extend([0, 0]);
    }
    let length = u32::try_from(body.len())?.to_be_bytes();
    Ok([b"AMOS Basic V1.3 ", &length[..], &body, b"AmBs\0\0"].concat())
}

const PRINT_HI: &[u8] = b"\x04\x76\0\x26\0\x02Hi";

#[test]
fn list_gives_text_that_check_can_read() -> Result<(), Box<dyn std::error::Error>> {
    let listed = run("list", "text", &saved(&[PRINT_HI, PRINT_HI])?)?;
    assert_eq!(listed.status.code(), Some(0));
    assert!(listed.stderr.is_empty());
    let text = String::from_utf8(listed.stdout)?;
    assert_eq!(text, "Print \"Hi\"\nPrint \"Hi\"\n");
    let program = lang198x_amos::parse(&text, lang198x_amos::Edition::AmosPro)?;
    assert!(program.diagnostics().is_empty());
    let file = SourceFile::cast(program.tree().root()).ok_or("a source file")?;
    assert_eq!(file.statements().count(), 2);
    Ok(())
}

#[test]
fn list_says_what_is_missing() -> Result<(), Box<dyn std::error::Error>> {
    let extension = b"\0\x4E\x0C\0\0\x06";
    let codes = b"\x04\x76\0\x26\0\x04\xE9\x80\xAD!";
    let listed = run("list", "gaps", &saved(&[extension, extension, codes])?)?;
    assert_eq!(listed.status.code(), Some(2));
    assert_eq!(
        String::from_utf8(listed.stdout)?
            .lines()
            .collect::<Vec<_>>(),
        [
            "[command $0006 of extension 12]",
            "[command $0006 of extension 12]",
            "Print \"é\\x80\\xAD!\"",
        ]
    );
    let notes = String::from_utf8(listed.stderr)?;
    assert!(notes.contains("the listing is incomplete"), "{notes}");
    assert!(
        notes.contains("command $0006 of extension 12, 2 times"),
        "{notes}"
    );
    assert!(
        notes.contains(r"characters shown as \xNN, 2 times"),
        "{notes}"
    );
    Ok(())
}

#[test]
fn separate_extensions_are_named_in_saved_programs() -> Result<(), Box<dyn std::error::Error>> {
    let number = |value: u8| [0, 0x3E, 0, 0, 0, value];
    let shuffle = |values: &[u8]| {
        let mut tokens = b"\0\x4E\x09\0\0\x16".to_vec();
        for (at, &value) in values.iter().enumerate() {
            if at > 0 {
                tokens.extend([0, 0x5C]);
            }
            tokens.extend(number(value));
        }
        tokens
    };
    let load_3d = b"\0\x4E\x04\0\0\x16\0\x26\0\x02oe";
    let good = saved(&[load_3d, &shuffle(&[5, 52, 1])])?;
    let listed = run("list", "separate", &good)?;
    assert_eq!(listed.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(listed.stdout)?,
        "Td Load \"oe\"\nShuffle 5,52,1\n"
    );
    let (code, _, errors) = check_saved("pro", "separate", &good)?;
    assert_eq!((code, errors.as_str()), (Some(0), ""));
    // Their values are checked too.
    let (code, _, errors) = check_saved("pro", "values", &saved(&[&shuffle(&[5, 52])])?)?;
    assert_eq!(code, Some(1), "{errors}");
    // In plain text, `Range` may be the program's own name.
    let text = lang198x_amos::parse("Range=1", lang198x_amos::Edition::AmosPro)?;
    assert!(text.diagnostics().is_empty());
    Ok(())
}

#[test]
fn accents_in_strings_and_comments_are_text() -> Result<(), Box<dyn std::error::Error>> {
    let string = b"\x04\x76\0\x26\0\x02\xE9!";
    let comment = b"\x06\x4A\0\x0A Fran\xE7ois\0";
    let program = saved(&[string, comment, b"\x06\x52\0\x02 \xA9"])?;
    let listed = run("list", "accents", &program)?;
    assert_eq!(listed.status.code(), Some(0));
    assert!(listed.stderr.is_empty());
    assert_eq!(
        String::from_utf8(listed.stdout)?,
        "Print \"é!\"\nRem François\n' ©\n"
    );
    // `check` accepts any character there, even one that `list` cannot show.
    let program = saved(&[string, comment, b"\x04\x76\0\x26\0\x02\x80\0"])?;
    let (code, _, errors) = check_saved("pro", "accents", &program)?;
    assert_eq!((code, errors.as_str()), (Some(0), ""));
    Ok(())
}

#[test]
fn list_leaves_a_locked_procedure_locked() -> Result<(), Box<dyn std::error::Error>> {
    // `Procedure A`, marked as locked, then one scrambled line and `End Proc`.
    let start = b"\x03\x76\0\0\0\x1A\0\0\xE0\0\0\x06\0\0\x02\x80a\0";
    let bytes = saved(&[start, PRINT_HI, b"\x03\x90"])?;
    let listed = run("list", "locked", &bytes)?;
    let text = String::from_utf8(listed.stdout)?;
    assert_eq!(listed.status.code(), Some(2), "{text}");
    assert!(
        text.contains("\n[the inside of a locked procedure]\nEnd Proc\n"),
        "{text}"
    );
    assert!(!text.contains("Hi"), "{text}");
    Ok(())
}

#[test]
fn list_stops_at_damage_and_refuses_other_files() -> Result<(), Box<dyn std::error::Error>> {
    let mut bytes = saved(&[PRINT_HI, PRINT_HI])?;
    // The second line now claims to run past the end.
    bytes[32] = 0xFF;
    let damaged = run("list", "damaged", &bytes)?;
    assert_eq!(damaged.status.code(), Some(1));
    assert_eq!(damaged.stdout, b"Print \"Hi\"\n");
    assert!(String::from_utf8(damaged.stderr)?.contains("stops early"));
    let text = run("list", "other", b"Print \"Hello\"\n")?;
    assert_eq!(text.status.code(), Some(1));
    assert!(text.stdout.is_empty());
    assert_eq!(command().arg("list").status()?.code(), Some(64));
    Ok(())
}

/// Runs `check` on a saved program, and gives its exit code, output and errors.
fn check_saved(
    edition: &str,
    name: &str,
    bytes: &[u8],
) -> Result<(Option<i32>, String, String), Box<dyn std::error::Error>> {
    let output = run(&format!("check --edition {edition}"), name, bytes)?;
    // The file's own name varies, so leave it out.
    let errors = String::from_utf8(output.stderr)?;
    let errors: String = errors
        .lines()
        .map(|line| {
            line.split_once(": ")
                .map_or(line, |(_, rest)| rest)
                .to_owned()
                + "\n"
        })
        .collect();
    Ok((
        output.status.code(),
        String::from_utf8(output.stdout)?,
        errors,
    ))
}

const MULTI_WAIT: &[u8] = b"\x23\xD0";

#[test]
fn check_reads_a_saved_program() -> Result<(), Box<dyn std::error::Error>> {
    let program = saved(&[PRINT_HI, PRINT_HI])?;
    for (edition, release) in [
        ("easy", "Easy AMOS 1.01"),
        ("amos", "AMOS The Creator 1.1"),
        ("pro", "AMOS Professional 2.00"),
    ] {
        let (code, text, errors) = check_saved(edition, "good", &program)?;
        assert_eq!((code, errors.as_str()), (Some(0), ""));
        assert!(text.contains("2 statements"), "{text}");
        assert!(text.contains(release), "{text}");
    }
    Ok(())
}

#[test]
fn check_says_where_in_the_listing_and_the_file() -> Result<(), Box<dyn std::error::Error>> {
    // The first line takes 12 bytes after the 20 of the header. `Multi Wait`
    // is then two bytes into a line of six.
    let program = saved(&[PRINT_HI, MULTI_WAIT, MULTI_WAIT])?;
    let (code, _, errors) = check_saved("pro", "place", &program)?;
    assert_eq!((code, errors.as_str()), (Some(0), ""));

    let (code, _, errors) = check_saved("amos", "place", &program)?;
    assert_eq!(code, Some(1));
    let absent =
        "line 2, column 1 (byte 34): not in AMOS The Creator 1.1: Multi Wait (and 1 more)\n";
    assert_eq!(errors, absent);
    Ok(())
}

#[test]
fn check_never_passes_what_it_cannot_read() -> Result<(), Box<dyn std::error::Error>> {
    let extension = b"\0\x4E\x0C\0\0\x06";
    // A name cannot hold an accent.
    let name = b"\x04\x76\0\x06\0\0\x02\0\xE9\0";
    let gaps = saved(&[PRINT_HI, extension, name])?;
    let (code, text, errors) = check_saved("pro", "gaps", &gaps)?;
    assert_eq!((code, text.as_str()), (Some(2), ""));
    // The marker itself is not reported as something in the program.
    assert_eq!(
        errors,
        "line 2, column 1 (byte 34): unsupported: no text for command $0006 of extension 12\n\
         line 3, column 7 (byte 46): unsupported: text outside ASCII\n"
    );

    let mut damaged = saved(&[PRINT_HI, PRINT_HI])?;
    damaged[32] = 0xFF;
    let (code, text, errors) = check_saved("pro", "damaged", &damaged)?;
    assert_eq!((code, text.as_str()), (Some(1), ""));
    assert!(errors.contains("damaged, so not checked"), "{errors}");

    let (code, _, errors) = check_saved("pro", "text", b"Print \"Hello\"\n")?;
    assert_eq!(code, Some(1));
    assert!(errors.contains("use --profile"), "{errors}");
    let (code, ..) = check_saved("latest", "edition", &gaps)?;
    assert_eq!(code, Some(64));
    Ok(())
}

#[test]
fn list_uses_the_names_of_the_edition() -> Result<(), Box<dyn std::error::Error>> {
    let program = saved(&[b"\x1B\xAE"])?;
    let easy = run("list --edition easy", "names", &program)?;
    assert_eq!(easy.stdout, b"Get Bob Palette \n");
    for other in ["list", "list --edition amos", "list --edition pro"] {
        assert_eq!(
            run(other, "names", &program)?.stdout,
            b"Get Sprite Palette \n"
        );
    }
    Ok(())
}
