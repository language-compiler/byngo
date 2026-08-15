use std::process::Command;

fn run_example(name: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_byngo"))
        .arg(format!("examples/{name}.s"))
        .output()
        .expect("failed to execute byngo");

    assert!(
        output.status.success(),
        "Byngo failed on {name}:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );

    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn if_else_true() {
    let output = run_example("if_else");
    assert!(output.contains("1"));
}

#[test]
fn if_else_false() {
    let output = run_example("if_else_false");
    assert!(output.contains("2"));
}

#[test]
fn nested_if() {
    let output = run_example("nested_if");
    assert!(output.contains("42"));
}

#[test]
fn while_continue() {
    let output = run_example("c");
    assert!(output.contains("50"));
}

#[test]
fn while_break() {
    let output = run_example("break");
    assert!(output.contains("5"));
}
