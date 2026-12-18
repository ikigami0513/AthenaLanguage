//! The `athena` command.
//!
//! Until the toolchain exists, every command except `--version` fails with
//! [`NOT_IMPLEMENTED`], so the conformance runner sees every test fail.
#![forbid(unsafe_code)]

use std::process::ExitCode;

/// Exit code of a command that is not implemented yet. It differs from the
/// codes of `athena run` (0, 1 for an `Err`, 2 for a trap), so that no test
/// passes by accident.
const NOT_IMPLEMENTED: u8 = 70;

fn main() -> ExitCode {
    match std::env::args_os().nth(1) {
        Some(arg) if arg == "--version" => {
            println!("athena {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some(command) => {
            eprintln!("athena: {}: not implemented", command.to_string_lossy());
            ExitCode::from(NOT_IMPLEMENTED)
        }
        None => {
            eprintln!("athena: no command given");
            ExitCode::from(NOT_IMPLEMENTED)
        }
    }
}
