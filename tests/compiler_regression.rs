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

#[test]
fn function_call() {
    let output = run_example("function_call");
    assert!(output.contains("5"));
}

#[test]
fn function_scope_isolated() {
    let output = run_example("function_scope");

    assert!(output.contains("10"));
    assert!(output.contains("20"));
}

#[test]
fn block_scope_isolated() {
    let output = run_example("block_scope");
    assert!(output.contains("42"));
}

#[test]
fn block_scope_prevents_leak() {
    let output = Command::new(env!("CARGO_BIN_EXE_byngo"))
        .arg("examples/block_scope_leak.s")
        .output()
        .expect("failed to execute byngo");

    assert!(
        !output.status.success(),
        "Byngo unexpectedly accepted a leaked block variable"
    );

    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        stderr.contains("Undefined symbol 'inside'"),
        "Expected undefined-symbol error, got:\n{}",
        stderr
    );
}

#[test]
fn nested_scope_lookup() {
    let output = run_example("nested_scope_lookup");
    assert!(output.contains("42"));
}

#[test]
fn variable_shadowing() {
    let output = run_example("shadowing");

    assert!(output.contains("20"));
    assert!(output.contains("10"));
}

#[test]
fn function_return_from_if() {
    let output = run_example("function_return_if");
    assert!(output.contains("42"));
}

#[test]
fn function_return_from_loop() {
    let output = run_example("function_return_loop");
    assert!(output.contains("5"));
}

