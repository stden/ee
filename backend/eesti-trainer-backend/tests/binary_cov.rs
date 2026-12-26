//! Интеграционные тесты бинарника `eesti-trainer-backend` поверх встроенного мока PostgreSQL.

use serde_json::json;
use std::collections::HashMap;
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

fn read_cstr(buf: &[u8], pos: &mut usize) -> String {
    let start = *pos;
    while *pos < buf.len() && buf[*pos] != 0 {
        *pos += 1;
    }
    let s = String::from_utf8_lossy(&buf[start..*pos]).into_owned();
    if *pos < buf.len() {
        *pos += 1;
    }
    s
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

    let mut prepared = HashMap::<String, String>::new();
    let mut portals = HashMap::<String, (String, Vec<Option<Vec<u8>>>)>::new();
    let mut tx_status = b'I';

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
        if tag[0] == b'X' {
            break;
        }
        let res: std::io::Result<()> = (|| match tag[0] {
            b'Q' => {
                let mut pos = 0;
                let sql = read_cstr(&payload, &mut pos);
                let trimmed = sql.trim();
                if trimmed.eq_ignore_ascii_case("BEGIN")
                    || trimmed
                        .to_ascii_uppercase()
                        .starts_with("START TRANSACTION")
                {
                    tx_status = b'T';
                    send_msg(&mut stream, b'C', b"BEGIN\0")?;
                } else if trimmed.eq_ignore_ascii_case("COMMIT") {
                    tx_status = b'I';
                    send_msg(&mut stream, b'C', b"COMMIT\0")?;
                } else if trimmed.eq_ignore_ascii_case("ROLLBACK") {
                    tx_status = b'I';
                    send_msg(&mut stream, b'C', b"ROLLBACK\0")?;
                } else {
                    send_msg(&mut stream, b'C', b"OK\0")?;
                }
                send_msg(&mut stream, b'Z', &[tx_status])
            }
            b'P' => {
                let mut pos = 0;
                let name = read_cstr(&payload, &mut pos);
                let sql = read_cstr(&payload, &mut pos);
                prepared.insert(name, sql);
                send_msg(&mut stream, b'1', &[])
            }
            b'D' => {
                let mut pos = 0;
                let kind = payload[pos];
                pos += 1;
                let name = read_cstr(&payload, &mut pos);
                let sql = if kind == b'S' {
                    prepared.get(&name).cloned().unwrap_or_default()
                } else {
                    portals
                        .get(&name)
                        .map(|(s, _)| s.clone())
                        .unwrap_or_default()
                };
                let (param_oids, cols): (Vec<u32>, Vec<(&str, u32, i16)>) = if sql
                    .contains("INSERT INTO exercises")
                    || sql.contains("INSERT INTO colors")
                {
                    (vec![23, 25, 25, 25, 25, 25], vec![])
                } else if sql.contains("INSERT INTO verbs") {
                    (
                        vec![23, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25],
                        vec![],
                    )
                } else if sql.contains("INSERT INTO gradation") {
                    (vec![23, 25, 25, 25, 25, 25, 25, 25], vec![])
                } else if sql.contains("INSERT INTO b1_themes")
                    || sql.contains("INSERT INTO b1_words")
                {
                    (vec![23, 25, 25, 25, 25], vec![])
                } else if sql.contains("INSERT INTO word_progress") {
                    (
                        vec![25, 23],
                        vec![
                            ("word", 25, -1),
                            ("correct_count", 23, 4),
                            ("wrong_count", 23, 4),
                            ("streak", 23, 4),
                            ("last_correct_at", 25, -1),
                            ("last_answered_at", 25, -1),
                        ],
                    )
                } else if sql.contains("INSERT INTO answers") {
                    (vec![25, 25, 16], vec![])
                } else {
                    (vec![], vec![])
                };

                let mut p = Vec::new();
                p.extend_from_slice(&(param_oids.len() as i16).to_be_bytes());
                for oid in param_oids {
                    p.extend_from_slice(&oid.to_be_bytes());
                }
                send_msg(&mut stream, b't', &p)?;
                if cols.is_empty() {
                    send_msg(&mut stream, b'n', &[])
                } else {
                    let mut r = Vec::new();
                    r.extend_from_slice(&(cols.len() as i16).to_be_bytes());
                    for (cname, oid, clen) in cols {
                        r.extend_from_slice(cname.as_bytes());
                        r.push(0);
                        r.extend_from_slice(&0i32.to_be_bytes());
                        r.extend_from_slice(&0i16.to_be_bytes());
                        r.extend_from_slice(&oid.to_be_bytes());
                        r.extend_from_slice(&clen.to_be_bytes());
                        r.extend_from_slice(&(-1i32).to_be_bytes());
                        r.extend_from_slice(&1i16.to_be_bytes());
                    }
                    send_msg(&mut stream, b'T', &r)
                }
            }
            b'B' => {
                let mut pos = 0;
                let portal = read_cstr(&payload, &mut pos);
                let stmt = read_cstr(&payload, &mut pos);
                let n_fmts = i16::from_be_bytes(payload[pos..pos + 2].try_into().unwrap());
                pos += 2 + (n_fmts as usize) * 2;
                let n_params = i16::from_be_bytes(payload[pos..pos + 2].try_into().unwrap());
                pos += 2;
                let mut params = Vec::with_capacity(n_params as usize);
                for _ in 0..n_params {
                    let plen = i32::from_be_bytes(payload[pos..pos + 4].try_into().unwrap());
                    pos += 4;
                    if plen < 0 {
                        params.push(None);
                    } else {
                        let end = pos + plen as usize;
                        params.push(Some(payload[pos..end].to_vec()));
                        pos = end;
                    }
                }
                let sql = prepared.get(&stmt).cloned().unwrap_or_default();
                portals.insert(portal, (sql, params));
                send_msg(&mut stream, b'2', &[])
            }
            b'E' => {
                let mut pos = 0;
                let portal = read_cstr(&payload, &mut pos);
                let (sql, params) = portals.get(&portal).cloned().unwrap_or_default();
                if sql.contains("INSERT INTO word_progress") {
                    let word = params
                        .first()
                        .and_then(|p| p.as_ref())
                        .cloned()
                        .unwrap_or_else(|| b"tere".to_vec());
                    let mut d = Vec::new();
                    d.extend_from_slice(&6i16.to_be_bytes());
                    d.extend_from_slice(&(word.len() as i32).to_be_bytes());
                    d.extend_from_slice(&word);
                    for v in [1i32, 0i32, 1i32] {
                        d.extend_from_slice(&4i32.to_be_bytes());
                        d.extend_from_slice(&v.to_be_bytes());
                    }
                    let ts = b"2026-01-01T00:00:00Z";
                    for _ in 0..2 {
                        d.extend_from_slice(&(ts.len() as i32).to_be_bytes());
                        d.extend_from_slice(ts);
                    }
                    send_msg(&mut stream, b'D', &d)?;
                }
                send_msg(&mut stream, b'C', b"OK\0")
            }
            b'C' => {
                let mut pos = 0;
                let kind = payload[pos];
                pos += 1;
                let name = read_cstr(&payload, &mut pos);
                if kind == b'S' {
                    prepared.remove(&name);
                } else {
                    portals.remove(&name);
                }
                send_msg(&mut stream, b'3', &[])
            }
            b'S' => send_msg(&mut stream, b'Z', &[tx_status]),
            _ => Ok(()),
        })();
        if res.is_err() {
            break;
        }
    }
}

#[tokio::test]
async fn backend_binary_seed_serve_and_origin_enforcement() {
    let bin = env!("CARGO_BIN_EXE_eesti-trainer-backend");

    // 1. Без EESTI_DATABASE_URL и при недоступной базе бинарник завершается ошибкой.
    let missing_env = Command::new(bin)
        .env_remove("EESTI_DATABASE_URL")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(!missing_env.success());

    let unreachable_db = Command::new(bin)
        .env(
            "EESTI_DATABASE_URL",
            "postgres://postgres@127.0.0.1:1/bad_db",
        )
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(!unreachable_db.success());

    let pg = spawn_mock_pg();

    // 2. Команда seed проходит и завершается 0.
    let seed_status = Command::new(bin)
        .arg("seed")
        .env("EESTI_DATABASE_URL", &pg.url)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(seed_status.success());

    // 3. Запуск HTTP-сервера проверяет Origin в нетестовой сборке (!cfg!(test)).
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let bind = format!("127.0.0.1:{port}");
    let mut child = Command::new(bin)
        .env("EESTI_DATABASE_URL", &pg.url)
        .env("EESTI_BIND", &bind)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();

    let deadline = Instant::now() + Duration::from_secs(10);
    let client = reqwest::Client::new();
    loop {
        if let Ok(resp) = client.get(format!("http://{bind}/health")).send().await {
            if resp.status().is_success() {
                break;
            }
        }
        assert!(Instant::now() < deadline, "сервер не поднялся");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let missing_origin = client
        .post(format!("http://{bind}/progress"))
        .json(&json!({"word": "tere", "correct": true}))
        .send()
        .await
        .unwrap();
    assert_eq!(missing_origin.status().as_u16(), 403);
    assert_eq!(missing_origin.text().await.unwrap(), "origin required");

    let valid_origin = client
        .post(format!("http://{bind}/progress"))
        .header(reqwest::header::ORIGIN, "https://ee.hara.center")
        .json(&json!({"word": "tere", "correct": true, "answer": "tere"}))
        .send()
        .await
        .unwrap();
    assert_eq!(valid_origin.status().as_u16(), 200);
    drop(client);

    let pid = child.id().to_string();
    let _ = Command::new("kill").args(["-TERM", &pid]).status();
    let status = child.wait().unwrap();
    assert!(status.success(), "graceful shutdown status: {status}");
}
