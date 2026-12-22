//! Command-line behaviour that needs no display.

use std::process::Command;

fn zenity(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_zenity-rs"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn attach_is_accepted_and_its_value_consumed() {
    for args in [["--attach", "0x1234"].as_slice(), &["--attach=0x1234"]] {
        let mut args = args.to_vec();
        args.push("--version");
        let output = zenity(&args);
        assert!(output.status.success(), "{args:?} was rejected");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            env!("CARGO_PKG_VERSION")
        );
    }
}

#[test]
fn attach_rejects_a_value_that_is_not_a_window_id() {
    let output = zenity(&["--attach", "window", "--version"]);
    assert_eq!(output.status.code(), Some(255));
    assert!(output.stdout.is_empty());
}
