mod edition;
mod inspect;
mod list;
mod saved;

use format198x_commodore_amiga_amos::{Edition, ParseError};
use lang198x_amos::{CheckStatus, DiagnosticKind, Profile, check, location};
use saved::Outcome;
use std::{
    env, fs,
    io::{self, Write as _},
    process::ExitCode,
};

const USAGE: &str = "\
usage: lang198x-amos check --edition EDITION FILE
       lang198x-amos check --profile PROFILE FILE
       lang198x-amos inspect FILE
       lang198x-amos list [--edition EDITION] FILE";

fn run() -> Result<ExitCode, String> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.as_slice() == ["--help"] {
        println!(
            "{USAGE}\n\nEditions: easy (Easy AMOS 1.01), amos (AMOS The Creator 1.1), pro (AMOS Professional 2.00).\n  A saved program does not say which it is for.\n\ncheck --edition: checks a program saved by AMOS, and reports commands that the edition does not have.\n  A pass means that this tool knows every form in the program, not that the program runs.\n\ncheck --profile: checks a text listing's supported source structure, not native runtime compatibility.\n  Profile: amos-pro-2.00-observed (no additional extension qualification)\n\ninspect: shows the parts of a program saved by AMOS. It does not read the program or change the file.\n\nlist: shows a program saved by AMOS as text, as the edition's editor would. Without one, as AMOS Professional's.\n  Exits with 2 if any part has no text. It does not check the program or change the file."
        );
        return Ok(ExitCode::SUCCESS);
    }
    let words: Vec<_> = args.iter().map(String::as_str).collect();
    match words[..] {
        ["inspect", path] => return inspect_file(path),
        ["list", path] => return list_file(path, Edition::default()),
        ["list", "--edition", name, path] => return list_file(path, edition::named(name)?.0),
        ["check", "--edition", name, path] => return check_saved(path, name),
        _ => {}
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
    let selected = Profile {
        id: profile,
        extensions: &[],
    };
    let known = selected.is_known();
    let checked = check(&source, &selected).map_err(|error| format!("{path}: {error}"))?;
    for diagnostic in checked.parse.diagnostics() {
        let start = diagnostic.range().start().to_usize();
        let (line, column) = location(&source, start).ok_or("invalid diagnostic source range")?;
        let kind = match diagnostic.kind() {
            DiagnosticKind::Invalid => "invalid",
            DiagnosticKind::Unsupported => "unsupported",
            _ => "unknown",
        };
        eprintln!("{path}:{line}:{column}: {kind}: {}", diagnostic.message());
    }
    if !known {
        eprintln!(
            "{path}:1:1: unknown-profile: release or extension configuration is not qualified"
        );
    }
    match checked.status {
        CheckStatus::SupportedStructure => {
            println!(
                "supported source structure: {} statements; profile {profile}; native compatibility not established by this check",
                saved::statements(&checked.parse)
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

fn list_file(path: &str, edition: Edition) -> Result<ExitCode, String> {
    let bytes = fs::read(path).map_err(|error| format!("{path}: cannot read: {error}"))?;
    let listing = match list::list(&bytes, edition) {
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

fn check_saved(path: &str, name: &str) -> Result<ExitCode, String> {
    let (edition, release) = edition::named(name)?;
    let bytes = fs::read(path).map_err(|error| format!("{path}: cannot read: {error}"))?;
    let listing = match list::list(&bytes, edition) {
        Ok(listing) => listing,
        Err(error) => {
            eprintln!("{path}: {error}");
            if error == ParseError::NotAmos {
                eprintln!("For a text listing, use --profile.");
            }
            return Ok(ExitCode::from(1));
        }
    };
    if let Some(error) = &listing.damage {
        eprintln!("{path}: damaged, so not checked: {error}");
        return Ok(ExitCode::from(1));
    }
    let report =
        saved::check(&listing, edition, release).map_err(|error| format!("{path}: {error}"))?;
    eprint!("{}", report.describe(path, &listing.text));
    Ok(match report.outcome {
        Outcome::Supported => {
            println!(
                "supported source structure: {} statements; {release}; this does not show that the program runs",
                report.statements
            );
            ExitCode::SUCCESS
        }
        Outcome::Unsupported => ExitCode::from(2),
        Outcome::Wrong => ExitCode::from(1),
    })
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
