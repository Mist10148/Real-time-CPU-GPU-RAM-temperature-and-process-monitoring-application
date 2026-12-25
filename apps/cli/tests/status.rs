use std::process::Command;

#[test]
fn argument_errors_are_machine_readable() {
    let result = Command::new(env!("CARGO_BIN_EXE_sentinel"))
        .args(["status", "--bad", "--json"])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    let data: serde_json::Value = serde_json::from_slice(&result.stderr).unwrap();
    assert_eq!(data["kind"], "error");
    assert_eq!(data["code"], 2);
}
