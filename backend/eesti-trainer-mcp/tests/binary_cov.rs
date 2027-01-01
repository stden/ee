//! Интеграционные тесты бинарника `eesti-trainer-mcp` (stdio и `--http` с graceful shutdown).

use serde_json::json;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

struct MockPg {
    url: String,
    addr: std::net::SocketAddr,
    stop: Arc<AtomicBool>,
    join: Option<std::thread::JoinHandle<()>>,
}

impl Drop for MockPg {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.addr);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

fn spawn_mock_pg() -> MockPg {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let stop_loop = stop.clone();
    let join = std::thread::spawn(move || {
        while !stop_loop.load(Ordering::SeqCst) {
            let Ok((stream, _)) = listener.accept() else {
                break;
            };
            if stop_loop.load(Ordering::SeqCst) {
                break;
            }
            std::thread::spawn(move || serve(stream));
        }
    });
    MockPg {
        url: format!("postgres://postgres@127.0.0.1:{}/mock_test", addr.port()),
        addr,
        stop,
        join: Some(join),
    }
}

fn send_msg(stream: &mut TcpStream, tag: u8, payload: &[u8]) -> std::io::Result<()> {
    stream.write_all(&[tag])?;
    stream.write_all(&((payload.len() + 4) as u32).to_be_bytes())?;
    stream.write_all(payload)
}

fn serve(mut stream: TcpStream) {
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    loop {
        let mut hdr = [0u8; 4];
        if stream.read_exact(&mut hdr).is_err() {
            return;
        }
        let len = u32::from_be_bytes(hdr) as usize;
        if len < 8 {
            return;
        }
        let mut body = vec![0u8; len - 4];
        if stream.read_exact(&mut body).is_err() {
            return;
        }
        let code = u32::from_be_bytes(body[..4].try_into().unwrap());
        if code == 80_877_103 {
            if stream.write_all(b"N").is_err() {
                return;
            }
            continue;
        }
        break;
    }

    if send_msg(&mut stream, b'R', &0i32.to_be_bytes()).is_err()
        || send_msg(&mut stream, b'Z', &[b'I']).is_err()
    {
        return;
    }

    loop {
        let mut tag = [0u8; 1];
        if stream.read_exact(&mut tag).is_err() {
            break;
        }
        let mut len_bytes = [0u8; 4];
        if stream.read_exact(&mut len_bytes).is_err() {
            break;
        }
        let len = u32::from_be_bytes(len_bytes) as usize;
        let mut payload = vec![0u8; len.saturating_sub(4)];
        if stream.read_exact(&mut payload).is_err() {
            break;
        }
        match tag[0] {
            b'X' => break,
            b'Q' => {
                if send_msg(&mut stream, b'C', b"OK\0").is_err()
                    || send_msg(&mut stream, b'Z', &[b'I']).is_err()
                {
                    break;
                }
            }
            b'P' => {
                let _ = send_msg(&mut stream, b'1', &[]);
            }
            b'D' => {
                let _ = send_msg(&mut stream, b't', &0i16.to_be_bytes());
                let _ = send_msg(&mut stream, b'n', &[]);
            }
            b'B' => {
                let _ = send_msg(&mut stream, b'2', &[]);
            }
            b'E' => {
                let _ = send_msg(&mut stream, b'C', b"OK\0");
            }
            b'C' => {
                let _ = send_msg(&mut stream, b'3', &[]);
            }
            b'S' => {
                let _ = send_msg(&mut stream, b'Z', &[b'I']);
            }
            _ => {}
        }
    }
}

#[tokio::test]
async fn mcp_binary_stdio_and_http_modes() {
    let bin = env!("CARGO_BIN_EXE_eesti-trainer-mcp");
    let token = "mcp-binary-test-secret-token-at-least-32-chars";

    // 1. Режим stdio: полный MCP-handshake и корректное завершение при закрытии stdin.
    let mut stdio_child = Command::new(bin)
        .env_remove("EESTI_MCP_BIND")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    {
        let mut child_in = stdio_child.stdin.take().unwrap();
        let mut child_out = std::io::BufReader::new(stdio_child.stdout.take().unwrap());
        child_in
            .write_all(
                br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"test","version":"0"}}}"#,
            )
            .unwrap();
        child_in.write_all(b"\n").unwrap();
        child_in
            .write_all(br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
            .unwrap();
        child_in.write_all(b"\n").unwrap();
        child_in.flush().unwrap();
        let mut line = String::new();
        std::io::BufRead::read_line(&mut child_out, &mut line).unwrap();
        assert!(line.contains("eesti-trainer"));
    }
    assert!(stdio_child.wait().unwrap().success());

    // 2. Режим --http без EESTI_MCP_TOKEN, без EESTI_DATABASE_URL, с неверным URL и недоступной базой.
    assert!(!Command::new(bin)
        .arg("--http")
        .env_remove("EESTI_MCP_TOKEN")
        .env_remove("EESTI_MCP_BIND")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success());

    assert!(!Command::new(bin)
        .arg("--http")
        .env("EESTI_MCP_TOKEN", token)
        .env_remove("EESTI_DATABASE_URL")
        .env_remove("EESTI_MCP_BIND")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success());

    assert!(!Command::new(bin)
        .env("EESTI_MCP_BIND", "127.0.0.1:0")
        .env_remove("EESTI_MCP_TOKEN")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success());

    for bad_db in ["ftp://bad", "postgres://postgres@127.0.0.1:1/bad"] {
        assert!(!Command::new(bin)
            .arg("--http")
            .env("EESTI_MCP_TOKEN", token)
            .env("EESTI_DATABASE_URL", bad_db)
            .env_remove("EESTI_MCP_BIND")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .success());
    }

    // 3. Режим --http с моком PG поднимается, отвечает /health и /mcp и корректно завершается по SIGTERM.
    let pg = spawn_mock_pg();
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let bind = format!("127.0.0.1:{port}");
    let mut http_child = Command::new(bin)
        .arg("--http")
        .env("EESTI_DATABASE_URL", &pg.url)
        .env("EESTI_MCP_BIND", &bind)
        .env("EESTI_MCP_PUBLIC_URL", format!("http://{bind}"))
        .env("EESTI_MCP_TOKEN", token)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();

    let client = reqwest::Client::new();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Ok(resp) = client.get(format!("http://{bind}/health")).send().await {
            if resp.status().is_success() {
                break;
            }
        }
        assert!(Instant::now() < deadline, "MCP-сервер не поднялся");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let mcp_resp = client
        .post(format!("http://{bind}/mcp"))
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {token}"))
        .header("Accept", "application/json, text/event-stream")
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "binary-test", "version": "0"}
            }
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(mcp_resp.status().as_u16(), 200);
    drop(client);

    let pid = http_child.id().to_string();
    let _ = Command::new("kill").args(["-TERM", &pid]).status();
    let status = http_child.wait().unwrap();
    assert!(status.success(), "graceful shutdown status: {status}");

    // 4. Второй запуск --http завершается по SIGINT (ветка ctrl_c).
    let port2 = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let bind2 = format!("127.0.0.1:{port2}");
    let mut http_child2 = Command::new(bin)
        .arg("--http")
        .env("EESTI_DATABASE_URL", &pg.url)
        .env("EESTI_MCP_BIND", &bind2)
        .env("EESTI_MCP_PUBLIC_URL", format!("http://{bind2}"))
        .env("EESTI_MCP_TOKEN", token)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let client2 = reqwest::Client::new();
    let deadline2 = Instant::now() + Duration::from_secs(10);
    loop {
        if let Ok(resp) = client2.get(format!("http://{bind2}/health")).send().await {
            if resp.status().is_success() {
                break;
            }
        }
        assert!(Instant::now() < deadline2, "MCP-сервер 2 не поднялся");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    drop(client2);
    let pid2 = http_child2.id().to_string();
    let _ = Command::new("kill").args(["-INT", &pid2]).status();
    let status2 = http_child2.wait().unwrap();
    assert!(status2.success(), "SIGINT shutdown status: {status2}");

    // 5. EESTI_MCP_BIND включает HTTP-режим даже без флага --http.
    let bind_only = Command::new(bin)
        .env_clear()
        .env("EESTI_MCP_BIND", "127.0.0.1:0")
        .env("EESTI_MCP_TOKEN", token)
        .output()
        .unwrap();
    assert!(!bind_only.status.success());
    let bind_err = String::from_utf8_lossy(&bind_only.stderr);
    assert!(
        bind_err.contains("EESTI_DATABASE_URL не задан для HTTP-режима"),
        "expected HTTP mode error from EESTI_MCP_BIND without --http, got: {bind_err}"
    );
}
