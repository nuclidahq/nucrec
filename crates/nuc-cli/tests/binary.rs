//! End-to-end checks of the `nuclide` binary: exit codes and output streams.

use std::process::Command;

fn nuclide(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_nuclide"))
        .args(args)
        .output()
        .expect("run nuclide")
}

#[test]
fn success_writes_to_stdout() {
    let out = nuclide(&["info", "U235"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("92235"));
}

#[test]
fn help_exits_with_zero() {
    let out = nuclide(&["--help"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("Usage"));
}

#[test]
fn usage_error_exits_with_two() {
    let out = nuclide(&["no-such-command"]);
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn bad_input_exits_with_one_and_message_on_stderr() {
    let out = nuclide(&["info", "Fe20"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("A = 20"));
}

#[test]
fn unknown_model_exits_with_one_and_lists_valid_ids() {
    let out = nuclide(&["models", "nope"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("valid: ctm"));
}
