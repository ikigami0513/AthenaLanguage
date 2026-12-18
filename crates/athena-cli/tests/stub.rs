//! Integration tests of the stub `athena` command.

use std::process::Command;

fn athena() -> Command {
    Command::new(env!("CARGO_BIN_EXE_athena"))
}

#[test]
fn version_succeeds() {
    let output = athena().arg("--version").output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout, format!("athena {}\n", env!("CARGO_PKG_VERSION")));
}

#[test]
fn every_command_fails_with_code_70() {
    for args in [
        &["run", "main.ath"][..],
        &["check"],
        &["asm", "x.athasm"],
        &[],
    ] {
        let output = athena().args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(70), "args: {args:?}");
        assert!(output.stdout.is_empty(), "args: {args:?}");
    }
}
