mod inspect;

use lang198x_amos::{CheckStatus, DiagnosticKind, Profile, check, location};
use std::{env, fs, process::ExitCode};

const USAGE: &str =
    "usage: lang198x-amos check --profile PROFILE FILE\n       lang198x-amos inspect FILE";

fn run() -> Result<ExitCode, String> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.as_slice() == ["--help"] {
        println!(
            "{USAGE}\n\ncheck: checks a text listing's supported source structure, not native runtime compatibility.\n  Profile: amos-pro-2.00-observed (no additional extension qualification)\n\ninspect: shows the parts of a program saved by AMOS. It does not read the program or change the file."
        );
        return Ok(ExitCode::SUCCESS);
    }
    if let [command, path] = args.as_slice()
        && command == "inspect"
    {
        return inspect_file(path);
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

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(64)
        }
    }
}
