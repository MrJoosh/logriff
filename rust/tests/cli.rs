fn run(args: &[&str], input: &str) -> (i32, String, String) {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let mut child = Command::new(env!("CARGO_BIN_EXE_logriff"))
        .args(args)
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
    let out = child.wait_with_output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

#[test]
fn happy_path_exit_code() {
    let input: &str = r#"192.168.1.10 - - [06/Nov/2026:08:12:01 +0000] "GET /api/v1/health HTTP/1.1" 200 42 1.2 "Go-http-client/1.1"
10.0.0.5 - - [06/Nov/2026:08:12:02 +0000] "POST /api/v1/auth/login HTTP/1.1" 401 128 85.4 "Mozilla/5.0 (Windows NT 10.0; Win64; x64)"
192.168.1.15 - - [06/Nov/2026:08:12:03 +0000] "GET /api/v1/items/4912 HTTP/2.0" 200 8920 14.8 "curl/8.1.2"
172.16.0.22 - - [06/Nov/2026:08:12:04 +0000] "GET /assets/main.css HTTP/1.1" 304 0 0.8 "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)"
10.0.0.12 - - [06/Nov/2026:08:12:05 +0000] "DELETE /api/v1/sessions/current HTTP/1.1" 500 240 210.6 "PostmanRuntime/7.32.3"
"#;
    let (rc, stdout, stderr) = run(&[], input);
    assert_eq!(rc, 0);
    assert!(stdout.contains("LogRiff Summary"));
    assert!(stdout.contains("Lines Processed : 5"));
    assert!(stdout.contains("Matched Records : 5"));
    assert!(stdout.contains("Skipped (Errors): 0"));
    assert_eq!(stderr, "");
}

#[test]
fn help_exit_code() {
    let input: &str = "";
    let (rc, stdout, stderr) = run(&["-h"], input);
    assert_eq!(rc, 0);
    assert!(stdout.contains("Usage:"));
    assert_eq!(stderr, "");
}

#[test]
fn invalid_arg_exit_code() {
    let input: &str = "";
    let (rc, stdout, stderr) = run(&["--foo"], input);
    assert_eq!(rc, 1);
    assert_eq!(stdout, "");
    assert!(stderr.contains("Usage:"));
}

#[test]
fn malformed_input_strict_exit_code() {
    let input: &str = "not a log line!\n";
    let (rc, stdout, stderr) = run(&["--strict"], input);
    assert_eq!(rc, 3);
    assert_eq!(stdout, "");
    assert_eq!(
        stderr.trim(),
        "malformed input in line 1: failed to parse line"
    );
}

#[test]
fn malformed_input_non_strict_exit_code() {
    let input: &str = "not a log line!\n";
    let (rc, stdout, stderr) = run(&[], input);
    assert_eq!(rc, 0);
    assert!(stdout.contains("LogRiff Summary"));
    assert!(stdout.contains("Lines Processed : 1"));
    assert!(stdout.contains("Matched Records : 0"));
    assert!(stdout.contains("Skipped (Errors): 1"));
    assert_eq!(stderr, "");
}

#[test]
fn specified_stdin() {
    let input: &str = r#"192.168.1.10 - - [06/Nov/2026:08:12:01 +0000] "GET /api/v1/health HTTP/1.1" 200 42 1.2 "Go-http-client/1.1""#;
    let (rc, stdout, stderr) = run(&["-"], input);
    assert_eq!(rc, 0);
    assert!(stdout.contains("LogRiff Summary"));
    assert!(stdout.contains("Lines Processed : 1"));
    assert!(stdout.contains("Matched Records : 1"));
    assert!(stdout.contains("Skipped (Errors): 0"));
    assert_eq!(stderr, "");
}

#[test]
fn strict_validation_error_is_reported_once_with_line_number() {
    let good =
        r#"192.168.1.10 - - [06/Nov/2026:08:12:01 +0000] "GET / HTTP/1.1" 200 42 1.2 "agent""#;
    let bad = r#"10.0.0.5 - - [06/Nov/2026:08:12:02 +0000] "FLY / HTTP/1.1" 200 42 1.2 "agent""#;
    let (rc, _, stderr) = run(&["--strict"], &format!("{good}\n{bad}\n"));
    assert_eq!(rc, 3);
    assert_eq!(
        stderr.trim(),
        "malformed input in line 2: invalid method: FLY"
    );
}

#[test]
fn file_not_found_error_code() {
    let (rc, stdout, stderr) = run(&["/this/file/does/not/exist/anywhere.log"], "");
    assert_eq!(rc, 2);
    assert_eq!(stdout, "");
    assert!(stderr.contains("I/O error"));
}

#[test]
fn invalid_status_code_filter_range() {
    let (rc, stdout, stderr) = run(&["-s", "500", "-e", "200"], "");
    assert_eq!(rc, 1);
    assert_eq!(stdout, "");
    assert!(stderr.contains("cannot be greater"));
}

#[test]
fn filtered_status_percentage_denominator() {
    let input: &str = r#"192.168.1.10 - - [06/Nov/2026:08:12:01 +0000] "GET /api/v1/health HTTP/1.1" 200 42 1.2 "Go-http-client/1.1"
10.0.0.5 - - [06/Nov/2026:08:12:02 +0000] "POST /api/v1/auth/login HTTP/1.1" 500 128 85.4 "Mozilla/5.0 (Windows NT 10.0; Win64; x64)"
192.168.1.15 - - [06/Nov/2026:08:12:03 +0000] "GET /api/v1/items/4912 HTTP/2.0" 200 8920 14.8 "curl/8.1.2"
"#;
    let (rc, stdout, stderr) = run(&["-s", "500"], input);
    assert_eq!(rc, 0);
    assert!(stdout.contains("Matched Records : 1"));
    assert!(stdout.contains("500 :       1 (100.00%)"));
    assert_eq!(stderr, "");
}
