use std::{
    io::Write,
    process::{Command, Stdio},
};

const GROUPS_INPUT: &str = include_str!("../examples/groups");
const GROUPS_EXPECTED: &str = include_str!("../examples/groups.desugared");
const TEMPLATES_INPUT: &str = include_str!("../examples/templates");
const TEMPLATES_EXPECTED: &str = include_str!("../examples/templates.desugared");

fn assert_desugars_to_golden(input: &str, expected: &str, name: &str) {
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
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "mk failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        expected,
        "examples/{name} no longer desugars to examples/{name}.desugared; \
         regenerate it with `mk -P desugar-debug < examples/{name} > examples/{name}.desugared` \
         and review the diff"
    );
}

#[test]
fn groups_desugars_to_golden_file() {
    assert_desugars_to_golden(GROUPS_INPUT, GROUPS_EXPECTED, "groups");
}

#[test]
fn templates_desugar_to_golden_file() {
    assert_desugars_to_golden(TEMPLATES_INPUT, TEMPLATES_EXPECTED, "templates");
}
