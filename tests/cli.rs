use std::process::Command;

#[test]
fn default_and_explicit_markdown_are_identical() {
    let exe = env!("CARGO_BIN_EXE_atto-docs");
    let a = Command::new(exe).output().unwrap();
    let b = Command::new(exe).arg("--markdown").output().unwrap();
    assert!(a.status.success() && b.status.success());
    assert_eq!(a.stdout, b.stdout);
    assert_eq!(a.stdout, atto_docs::markdown(atto_help::REGISTRY).unwrap().as_bytes());
    let bad = Command::new(exe).arg("--unknown").output().unwrap();
    assert_eq!(bad.status.code(), Some(2));
    assert!(bad.stdout.is_empty());
}
