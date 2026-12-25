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
fn defaults_to_the_logo_without_a_display() {
    let result = scop(&[]);
    assert!(result.status.success());
    assert!(result.stderr.is_empty());
    assert_eq!(String::from_utf8(result.stdout).unwrap(),
        "Model: resources/42.obj\nPositions: 42\nTexture coordinates: 0\nNormals: 0\nFaces: 47\nTriangles: 76\n");
}

#[test]
fn accepts_an_explicit_path() {
    let result = scop(&["resources/teapot.obj"]);
    assert!(result.status.success());
    let summary = String::from_utf8(result.stdout).unwrap();
    assert!(summary.starts_with("Model: resources/teapot.obj\n"));
    assert!(summary.ends_with("Faces: 6320\nTriangles: 6320\n"));
}

#[test]
fn reports_failures_on_stderr() {
    for (args, expected) in [
        (&["missing.obj"][..], "missing.obj: "),
        (
            &["tests/fixtures/invalid.obj"],
            "tests/fixtures/invalid.obj:4: position index 4 out of bounds (3 available)",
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
