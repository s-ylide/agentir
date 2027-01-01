//! Black-box e2e: the built `agentir`, as a program in another language drives it.

use std::io::Write;
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::Duration;

/// How long the whole of this file may take, the build aside.
const WITHIN: Duration = Duration::from_secs(30);

fn watchdog() {
    thread::spawn(|| {
        thread::sleep(WITHIN);
        eprintln!("e2e: over {WITHIN:?}");
        std::process::exit(124);
    });
}

const BIN: &str = env!("CARGO_BIN_EXE_agentir");

/// Runs the program over `stdin` and waits for it.
fn run(args: &[&str], stdin: &str) -> Output {
    let mut child = Command::new(BIN)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn");
    let mut pipe = child.stdin.take().expect("stdin");
    pipe.write_all(stdin.as_bytes()).expect("write stdin");
    drop(pipe);
    child.wait_with_output().expect("wait")
}

#[test]
fn a_registry_directory_comes_back_as_listed_sessions() {
    watchdog();
    let dir = std::env::temp_dir().join(format!("agentir-e2e-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("registry");
    let entry = r#"{"sessionId":"ABC","name":"walk","status":"busy","pid":7,"cwd":"/w"}"#;
    std::fs::write(dir.join("7.json"), entry).expect("entry");
    let out = run(&["observe-registry", &dir.to_string_lossy()], "");
    std::fs::remove_dir_all(&dir).expect("clean");
    assert!(out.status.success());
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(said.contains("\"abc\"") && said.contains("walk"), "{said}");
}

#[test]
fn the_schema_is_printed_and_what_is_not_a_live_session_is_refused() {
    watchdog();
    let schema = run(&["schema-live"], "");
    assert!(String::from_utf8_lossy(&schema.stdout).contains("$schema"));
    assert!(run(&["check-live"], "[]").status.success());
    assert!(!run(&["check-live"], r#"[{"nope":1}]"#).status.success());
    assert_eq!(run(&["no-such-word"], "").status.code(), Some(2));
}
