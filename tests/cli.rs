use std::io::Write;
use std::process::{Command, Output, Stdio};

fn invoke(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_atto-crash-analyzer"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("launch tool");
    if let Err(error) = child
        .stdin
        .take()
        .expect("pipe stdin")
        .write_all(input.as_bytes())
    {
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    }
    child.wait_with_output().expect("collect output")
}

fn check(args: &[&str], input: &str, code: i32, expected: &str) {
    let result = invoke(args, input);
    let stderr = String::from_utf8(result.stderr).expect("UTF-8 diagnostics");
    assert_eq!(result.status.code(), Some(code), "{stderr}");
    if code == 2 {
        assert!(
            result.stdout.is_empty(),
            "invalid input published partial stdout"
        );
        assert!(
            stderr.contains(expected),
            "expected {expected:?} in {stderr:?}"
        );
    } else {
        assert!(stderr.is_empty(), "{stderr}");
        assert_eq!(String::from_utf8(result.stdout).unwrap(), expected);
    }
}

#[test]
fn symbol_end_address_is_exclusive() {
    check(
        &[],
        "symbol 0x10 0x2 foo\nframe 0x11\nframe 0x12\n",
        0,
        "0x11 foo+0x1\n0x12 unresolved\n",
    );
}

#[test]
fn rejects_overflowing_range() {
    check(
        &[],
        "symbol 0xffffffffffffffff 0x1 foo\n",
        2,
        "invalid symbol size",
    );
}

#[test]
fn rejects_oversized_standard_input_before_parsing() {
    check(
        &[],
        &" ".repeat(1024 * 1024 + 1),
        2,
        "input exceeds 1048576 bytes",
    );
}
