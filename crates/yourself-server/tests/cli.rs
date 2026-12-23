use std::{fs, process::Command};
use tempfile::tempdir;

const EXE: &str = env!("CARGO_BIN_EXE_agentyou");

#[test]
fn no_daemon_inbox_or_credentials_on_the_default_path() {
    let dir = tempdir().unwrap();
    let run = |args: &[&str]| {
        Command::new(EXE)
            .current_dir(dir.path())
            .env_remove("TEAMOROUTER_API_KEY")
            .args(args)
            .output()
            .unwrap()
    };
    let help = run(&[]);
    assert!(help.status.success());
    assert!(String::from_utf8(help.stdout)
        .unwrap()
        .contains("No HTTP listener"));
    for args in [
        &["--port", "4317"][..],
        &["--teamo"],
        &["--local", "x", "--teamo"],
        &["--teamo", "--system-one", "gate", "8009", "--once"],
        &["--system-one", "gate", "8009", "--once"],
        &["--local", "x", "--once", "--system-one", "gate"],
        &["--local", "x", "--once", "--system-one", "gate", "0"],
        &["--local", "x", "--once", "--system-one", "", "8009"],
        &["--journal", "--web"],
        &["--local", "x", "--once", "--fork-at", "1"],
        &["--journal", "--fork-at", "1"],
        &["--local", "x", "--context", "nonexistent.md"],
        &["--chat", "hello"],
        &["--prompt", "make me a list"],
        &["--work", "1"],
    ] {
        assert!(!run(args).status.success());
    }
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn first_transport_failure_is_durable_and_does_not_touch_legacy_data() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("app.sqlite"), b"untouched").unwrap();
    let socket = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = socket.local_addr().unwrap().port().to_string();
    drop(socket);
    let run = |args: &[&str]| {
        Command::new(EXE)
            .current_dir(dir.path())
            .args(["--data-dir", "."])
            .args(args)
            .output()
            .unwrap()
    };
    let output = run(&["--local", "test", "--once", "--port", &port]);
    assert!(!output.status.success());
    let record: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(record["outcome"]["kind"], "failed");
    assert_eq!(record["cause"], "birth");
    assert_eq!(run(&["--journal"]).stdout, output.stdout);
    assert_eq!(
        fs::read(dir.path().join("app.sqlite")).unwrap(),
        b"untouched"
    );
}

#[test]
fn a_local_pair_records_a_failed_first_request_without_credentials() {
    let dir = tempdir().unwrap();
    let socket = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = socket.local_addr().unwrap().port().to_string();
    drop(socket);
    let output = Command::new(EXE)
        .current_dir(dir.path())
        .env_remove("TEAMOROUTER_API_KEY")
        .args(["--local", "writer", "--port", &port, "--once"])
        .args(["--system-one", "gate", &port])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let record: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(record["model"], "local/gate + local/writer");
    assert!(record["attention"].is_null());
    assert_eq!(record["outcome"]["kind"], "failed");
}

#[test]
fn the_action_schema_is_an_explicit_local_choice() {
    let dir = tempdir().unwrap();
    let run = |args: &[&str]| {
        Command::new(EXE)
            .current_dir(dir.path())
            .env_remove("TEAMOROUTER_API_KEY")
            .args(args)
            .output()
            .unwrap()
    };
    for args in [
        &["--schema", "--teamo"][..],
        &["--schema", "--journal"],
        &["--local", "writer", "--schema", "--schema"],
    ] {
        assert!(!run(args).status.success());
    }
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    let socket = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = socket.local_addr().unwrap().port().to_string();
    drop(socket);
    let out = run(&["--local", "writer", "--schema", "--port", &port, "--once"]);
    assert!(!out.status.success());
    let turn: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(turn["model"], "local/writer [schema]");
    assert_eq!(turn["outcome"]["kind"], "failed");
    assert_eq!(run(&["--journal"]).stdout, out.stdout);
}
