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
    assert_eq!(bad.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&bad.stderr).contains(":2:1: unsupported:"));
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
    );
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
    let path = std::env::temp_dir().join(format!("lang198x-amos-{}-{name}", std::process::id()));
    std::fs::write(&path, bytes)?;
    let output = command().arg("inspect").arg(&path).output();
    let after = std::fs::read(&path);
    std::fs::remove_file(&path)?;
    assert_eq!(after?, bytes, "inspect changed the file");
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
