use std::{
    io::Write,
    process::{Command, Stdio},
};

const INPUT: &str = include_str!("../examples/mkfilex");
const EXPECTED: &str = include_str!("../examples/mkfilex.desugared");

#[test]
fn mkfilex_desugars_to_golden_file() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_mk"))
        .args(["-P", "desugar-debug"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(INPUT.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "mk failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        EXPECTED,
        "examples/mkfilex no longer desugars to examples/mkfilex.desugared; \
         regenerate it with `mk -P desugar-debug < examples/mkfilex > examples/mkfilex.desugared` \
         and review the diff"
    );
}
