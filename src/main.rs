#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ui;
use std::sync::atomic::{AtomicBool, Ordering};
static SCREENSHOT_FAILED: AtomicBool = AtomicBool::new(false);

/// Lets a GUI-subsystem build print to the terminal it was started from.
fn attach_console() {
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::System::Console::AttachConsole(
            windows_sys::Win32::System::Console::ATTACH_PARENT_PROCESS,
        );
    }
}

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|s| {
        matches!(
            s.as_str(),
            "--version" | "-V" | "--help" | "-h" | "--screenshot"
        )
    }) {
        attach_console();
    }
    match calculator::cli::handle(&args, &mut std::io::stdout()) {
        Ok(Some(code)) => return code,
        Err(error) => {
            // A mistyped option must not fail silently from a terminal.
            attach_console();
            eprintln!("{error}");
            return std::process::ExitCode::FAILURE;
        }
        Ok(None) => {}
    }
    if let Err(error) = ui::run(args) {
        eprintln!("Could not start Calculator: {error}");
        return std::process::ExitCode::FAILURE;
    }
    if SCREENSHOT_FAILED.load(Ordering::SeqCst) {
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}
