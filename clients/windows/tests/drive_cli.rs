//! The actual Windows CLI must deny an unattended real Drive task before
//! trying to connect to the brain or touching the desktop.
use std::process::{Command, Stdio};

#[test]
fn drive_without_terminal_consent_stops_before_brain() {
    let output = Command::new(env!("CARGO_BIN_EXE_freefall-windows"))
        .args(["--mode", "drive", "--text", "type a sentence"])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("explicit per-task consent required"),
        "{:?}",
        output
    );
    assert!(output.stdout.is_empty(), "no session started");
}
