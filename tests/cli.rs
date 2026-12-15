use std::process::Command;

#[test]
fn unsupported_arguments_are_never_echoed() {
    let output = Command::new(env!("CARGO_BIN_EXE_enzim-passwords"))
        .arg("--unsupported-test-option")
        .output()
        .expect("run Passwords");
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert_eq!(
        output.stderr,
        b"Unsupported option. No files or records accepted on the command line.\n"
    );
}

#[test]
fn self_check_does_not_require_a_desktop() {
    let output = Command::new(env!("CARGO_BIN_EXE_enzim-passwords"))
        .env_clear()
        .arg("--check")
        .output()
        .expect("run self-check");
    assert!(output.status.success());
}
