mod inspect;
mod list;

use lang198x_amos::{CheckStatus, DiagnosticKind, Profile, check, location};
use std::{
    env, fs,
    io::{self, Write as _},
    process::ExitCode,
};

const USAGE: &str = "\
usage: lang198x-amos check --profile PROFILE FILE
       lang198x-amos inspect FILE
       lang198x-amos list FILE";

fn run() -> Result<ExitCode, String> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.as_slice() == ["--help"] {
        println!(
            "{USAGE}\n\ncheck: checks a text listing's supported source structure, not native runtime compatibility.\n  Profile: amos-pro-2.00-observed (no additional extension qualification)\n\ninspect: shows the parts of a program saved by AMOS. It does not read the program or change the file.\n\nlist: shows a program saved by AMOS as text, as AMOS Professional's editor would.\n  Exits with 2 if any part has no text. It does not check the program or change the file."
        );
        return Ok(ExitCode::SUCCESS);
    }
    if let [command, path] = args.as_slice()
        && command == "inspect"
    {
        return inspect_file(path);
    }
    if let [command, path] = args.as_slice()
        && command == "list"
    {
        return list_file(path);
    }
    let [command, option, profile, path] = args.as_slice() else {
        return Err(USAGE.into());
    };
    if command != "check" || option != "--profile" {
        return Err(USAGE.into());
    }
    let source = fs::read_to_string(path).map_err(|error| {
        format!("{path}: cannot read UTF-8 text listing: {error}; native files need decoding")
    })?;
    let checked = check(
        &source,
        &Profile {
            id: profile,
            extensions: &[],
        },
    );
    for diagnostic in &checked.program.diagnostics {
        let (line, column) =
            location(&source, diagnostic.span.start).ok_or("invalid diagnostic source range")?;
        let kind = match diagnostic.kind {
            DiagnosticKind::Invalid => "invalid",
            DiagnosticKind::Unsupported => "unsupported",
            DiagnosticKind::UnknownProfile => "unknown-profile",
            _ => "unknown",
        };
        eprintln!("{path}:{line}:{column}: {kind}: {}", diagnostic.message);
    }
    match checked.status {
        CheckStatus::SupportedStructure => {
            println!(
                "supported source structure: {} statements; profile {profile}; native compatibility not established by this check",
                checked.program.statements.len()
            );
            Ok(ExitCode::SUCCESS)
        }
        CheckStatus::Invalid => Ok(ExitCode::from(1)),
        CheckStatus::Unsupported => Ok(ExitCode::from(2)),
        CheckStatus::UnknownCompatibility => Ok(ExitCode::from(3)),
    }
}

fn inspect_file(path: &str) -> Result<ExitCode, String> {
    let bytes = fs::read(path).map_err(|error| format!("{path}: cannot read: {error}"))?;
    Ok(match inspect::describe(&bytes) {
        Ok(parts) => {
            println!("{parts}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{path}: {error}");
            ExitCode::from(1)
        }
    })
}

fn list_file(path: &str) -> Result<ExitCode, String> {
    let bytes = fs::read(path).map_err(|error| format!("{path}: cannot read: {error}"))?;
    let listing = match list::list(&bytes) {
        Ok(listing) => listing,
        Err(error) => {
            eprintln!("{path}: {error}");
            return Ok(ExitCode::from(1));
        }
    };
    // Whatever reads the listing may stop early, as `head` does.
    match io::stdout().write_all(listing.text.as_bytes()) {
        Err(error) if error.kind() != io::ErrorKind::BrokenPipe => {
            return Err(format!("cannot write the listing: {error}"));
        }
        _ => {}
    }
    if let Some(error) = &listing.damage {
        eprintln!("{path}: the listing stops early: {error}");
        return Ok(ExitCode::from(1));
    }
    if listing.missing.is_empty() {
        return Ok(ExitCode::SUCCESS);
    }
    eprint!("{path}: the listing is incomplete:\n{}", listing.notes());
    Ok(ExitCode::from(2))
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(64)
        }
    }
}
