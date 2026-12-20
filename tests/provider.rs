// Drive the real executable over loopback. No secrets or external service required.
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    process::{Command, Stdio},
    thread,
};

#[test]
fn plan_delegate_recover_and_export() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        for (expected, reply) in [
            ("previous note", "Plan for the example"),
            ("Execute this approved", "SKILL company-snapshot"),
            ("A snapshot is", "DELEGATE equity compute the example"),
            ("You are Equity Research", "CALC 8 / 2"),
            ("Observation: [1] 4", "FINAL Four [1]"),
            ("Observation: Four [1]", "FINAL Bad source [9]"),
            ("Use valid numbered", "FINAL Four [1]\nLiteral %0A\tend"),
        ] {
            let (mut socket, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(&socket);
            let mut size = 0;
            let mut headers = String::new();
            loop {
                let mut line = String::new();
                assert!(reader.read_line(&mut line).unwrap() > 0);
                if line == "\r\n" {
                    break;
                }
                if let Some(value) = line.to_lowercase().strip_prefix("content-length: ") {
                    size = value.trim().parse().unwrap();
                }
                headers.push_str(&line);
            }
            assert!(headers.starts_with("POST /v1/chat/completions "));
            assert!(!headers.contains("do-not-forward"));
            let mut buf = vec![0; size];
            reader.read_exact(&mut buf).unwrap();
            let request: Value = serde_json::from_slice(&buf).unwrap();
            assert!(
                request["messages"].to_string().contains(expected),
                "{expected}"
            );
            let body = json!({"choices":[{"message":{"content":reply}}]}).to_string();
            write!(socket,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",body.len(),body).unwrap();
        }
    });
    let path = std::env::temp_dir().join(format!("ta-test-{}.md", std::process::id()));
    std::fs::File::create_new(&path)
        .unwrap()
        .write_all(b"previous note")
        .unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_tradingagents"))
        .env_clear()
        .env("TA_BASE_URL", url)
        .env("TA_MODEL", "mock")
        .env("OPENAI_API_KEY", "do-not-forward")
        .args(["--plan", "--session"])
        .arg(&path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"Work this out\n/run\n/exit\n")
        .unwrap();
    let result = child.wait_with_output().unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(result.status.success());
    server.join().unwrap();
    assert!(text.contains("Four [1]\nLiteral %0A\tend"));
    assert!(text.contains("CALC 8 / 2 (computed)"));
    assert!(!text.contains("Bad source"));
}
