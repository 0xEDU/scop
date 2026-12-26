use std::process::{Command, Output};

fn scop(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_scop"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env_remove("DISPLAY")
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn reports_failures_on_stderr() {
    for (args, expected) in [
        (&["missing.obj"][..], "missing.obj: "),
        (
            &["tests/fixtures/invalid.obj"],
            "tests/fixtures/invalid.obj:4: position index 4 out of bounds (3 available)",
        ),
        (
            &["tests/fixtures/degenerate.obj"],
            "tests/fixtures/degenerate.obj: model contains no non-degenerate triangles",
        ),
        (&["one.obj", "two.obj"], "Usage: scop [model.obj]"),
    ] {
        let result = scop(args);
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        let error = String::from_utf8(result.stderr).unwrap();
        assert!(error.starts_with(expected), "{error}");
    }
}
