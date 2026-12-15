//! Small command surface for version, help, and workspace launch flags.
use std::{io::Write, process::ExitCode};

pub const HELP: &str = "Calculator — a native desktop calculator\n\nUSAGE:\n  calculator [--compact] [--light | --high-contrast]
           [--converter | --formulas | --notes]\n  calculator --version\n\nOPTIONS:\n  --compact        Start in ultra-compact mode\n  --light          Start with the light appearance\n  --high-contrast  Start with the high-contrast appearance\n  --help, -h       Show this help\n  --version, -V    Print the installed version\n  --converter      Open the unit converter\n  --formulas       Open the formulas workspace\n  --notes          Open Math notes\n";

pub fn handle(args: &[String], output: &mut impl Write) -> Result<Option<ExitCode>, String> {
    let first = args.first().map(String::as_str);
    match first {
        Some("--version" | "-V") if args.len() == 1 => {
            writeln!(output, "calculator {}", env!("CARGO_PKG_VERSION"))
                .map_err(|e| e.to_string())?;
            return Ok(Some(ExitCode::SUCCESS));
        }
        Some("--help" | "-h") if args.len() == 1 => {
            write!(output, "{HELP}").map_err(|e| e.to_string())?;
            return Ok(Some(ExitCode::SUCCESS));
        }
        _ => {}
    }
    validate_gui_args(args)?;
    Ok(None)
}

pub fn validate_gui_args(args: &[String]) -> Result<(), String> {
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--screenshot" => {
                if !cfg!(windows) {
                    return Err("Screenshot export is available on Windows.".into());
                }
                i += 1;
                if args
                    .get(i)
                    .is_none_or(|s| s.is_empty() || s.starts_with("--"))
                {
                    return Err("--screenshot requires a PNG file path".into());
                }
            }
            // --demo and --settings stage documentation screenshots.
            "--compact" | "--light" | "--high-contrast" | "--demo" | "--settings"
            | "--converter" | "--formulas" | "--notes" => {}
            value => return Err(format!("Unknown argument: {value}. Run calculator --help.")),
        }
        i += 1;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|s| s.to_string()).collect()
    }
    #[test]
    fn version_and_help_work_without_opening_the_gui_or_network() {
        let mut output = Vec::new();
        assert!(
            handle(&args(&["--version"]), &mut output)
                .unwrap()
                .is_some()
        );
        assert_eq!(
            String::from_utf8(output).unwrap(),
            format!("calculator {}\n", env!("CARGO_PKG_VERSION"))
        );
        let mut output = Vec::new();
        assert!(handle(&args(&["--help"]), &mut output).unwrap().is_some());
        let help = String::from_utf8(output).unwrap();
        assert!(help.contains("--compact"));
        assert!(help.contains("--notes"));
    }
    #[test]
    fn opens_math_notes_directly() {
        assert_eq!(validate_gui_args(&args(&["--notes", "--compact"])), Ok(()));
        assert!(HELP.contains("--notes"));
    }
    #[test]
    fn invalid_and_incomplete_arguments_are_rejected() {
        for values in [
            &["--lang"][..],
            &["--lang", "en"],
            &["--programmer"],
            &["--graph"],
            &["--unknown"],
            &["--screenshot"],
            &["update"],
            &["update", "--check"],
            &["--version", "extra"],
        ] {
            assert!(handle(&args(values), &mut Vec::new()).is_err());
        }
        assert!(
            handle(&args(&["--compact", "--light"]), &mut Vec::new())
                .unwrap()
                .is_none()
        );
    }
}
