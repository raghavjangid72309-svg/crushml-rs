use std::process::Command;

#[test]
fn generates_completions_for_supported_shells() {
    for shell in ["bash", "zsh", "fish", "powershell"] {
        let output = Command::new(env!("CARGO_BIN_EXE_crushml"))
            .args(["completions", shell])
            .output()
            .expect("failed to run crushml");

        assert!(output.status.success(), "failed for {shell}");
        assert!(output.stderr.is_empty());

        let script = String::from_utf8(output.stdout).unwrap();

        assert!(script.contains("crushml"));
        assert!(script.contains("--demo"));
        assert!(script.contains("completions"));
    }
}

#[test]
fn rejects_unsupported_shell() {
    let output = Command::new(env!("CARGO_BIN_EXE_crushml"))
        .args(["completions", "unsupported"])
        .output()
        .unwrap();

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
}

#[test]
fn rejects_missing_shell() {
    let output = Command::new(env!("CARGO_BIN_EXE_crushml"))
        .arg("completions")
        .output()
        .unwrap();

    assert!(!output.status.success());
}
