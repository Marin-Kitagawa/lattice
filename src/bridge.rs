//! A tiny localhost bridge for the browser extensions.
//!
//! The HTTP thread never touches SQLite. It forwards one request through a
//! channel to the UI thread, which owns the database, and returns that answer.

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::Sender;
use std::time::Duration;

pub(crate) const PORT: u16 = 47822;

pub(crate) enum BridgeOp {
    State,
    CreateList(String),
    CreateJourney(String),
    Save {
        kind: String,
        title: String,
        url: String,
        note: String,
        day: String,
        list_id: Option<i64>,
        list_name: String,
        journey_id: Option<i64>,
        journey_name: String,
    },
}

pub(crate) struct BridgeRequest {
    pub op: BridgeOp,
    pub reply: Sender<String>,
}

pub(crate) fn start(tx: Sender<BridgeRequest>, token: String) -> Option<u16> {
    let listener = match TcpListener::bind(("127.0.0.1", PORT)) {
        Ok(listener) => listener,
        Err(_) => return None,
    };
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let _ = stream.set_read_timeout(Some(Duration::from_secs(8)));
            let _ = stream.set_write_timeout(Some(Duration::from_secs(8)));
            handle(stream, &token, &tx);
        }
    });
    Some(PORT)
}

fn handle(mut stream: TcpStream, token: &str, tx: &Sender<BridgeRequest>) {
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut header_end = None;
    let mut content_length = 0usize;
    loop {
        let read = match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => read,
            Err(_) => return,
        };
        buffer.extend_from_slice(&chunk[..read]);
        if header_end.is_none() {
            if let Some(position) = find(&buffer, b"\r\n\r\n") {
                header_end = Some(position + 4);
                let head = String::from_utf8_lossy(&buffer[..position]);
                for line in head.lines() {
                    if let Some(value) = line
                        .to_ascii_lowercase()
                        .strip_prefix("content-length:")
                    {
                        content_length = value.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(end) = header_end {
            if buffer.len() >= end + content_length {
                break;
            }
        }
        if buffer.len() > 2 * 1024 * 1024 {
            return;
        }
    }
    let Some(head_end) = header_end else {
        respond(&mut stream, 400, json!({"ok": false, "error": "bad request"}));
        return;
    };
    let head = String::from_utf8_lossy(&buffer[..head_end]).to_string();
    let mut lines = head.lines();
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("").split('?').next().unwrap_or("");

    if method == "OPTIONS" {
        write_response(&mut stream, 204, "", true);
        return;
    }
    if !token.is_empty() {
        let supplied = head.lines().find_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.eq_ignore_ascii_case("x-lattice-token")
                .then(|| value.trim().to_string())
        });
        if supplied.as_deref() != Some(token) {
            respond(
                &mut stream,
                401,
                json!({"ok": false, "error": "missing or wrong extension token"}),
            );
            return;
        }
    }
    if method == "GET" && path == "/health" {
        respond(
            &mut stream,
            200,
            json!({"ok": true, "app": "lattice", "bridge": PORT}),
        );
        return;
    }
    if method == "GET" && path == "/state" {
        forward(&mut stream, BridgeOp::State, tx);
        return;
    }
    if method != "POST" {
        respond(&mut stream, 404, json!({"ok": false, "error": "not found"}));
        return;
    }
    let body = buffer
        .get(head_end..head_end + content_length)
        .unwrap_or(&[]);
    let value: Value = match serde_json::from_slice(body) {
        Ok(value) => value,
        Err(_) => {
            respond(
                &mut stream,
                400,
                json!({"ok": false, "error": "expected a JSON body"}),
            );
            return;
        }
    };
    let string = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    };
    let id = |key: &str| value.get(key).and_then(Value::as_i64);
    let op = match path {
        "/save" => BridgeOp::Save {
            kind: string("kind"),
            title: string("title"),
            url: string("url"),
            note: string("note"),
            day: string("day"),
            list_id: id("list_id"),
            list_name: string("list_name"),
            journey_id: id("journey_id"),
            journey_name: string("journey_name"),
        },
        "/list" => BridgeOp::CreateList(string("name")),
        "/journey" => BridgeOp::CreateJourney(string("name")),
        _ => {
            respond(&mut stream, 404, json!({"ok": false, "error": "not found"}));
            return;
        }
    };
    forward(&mut stream, op, tx);
}

fn forward(stream: &mut TcpStream, op: BridgeOp, tx: &Sender<BridgeRequest>) {
    let (reply_tx, reply_rx) = std::sync::mpsc::channel();
    if tx
        .send(BridgeRequest {
            op,
            reply: reply_tx,
        })
        .is_err()
    {
        respond(
            stream,
            503,
            json!({"ok": false, "error": "Lattice is not ready"}),
        );
        return;
    }
    match reply_rx.recv_timeout(Duration::from_secs(6)) {
        Ok(answer) => write_response(stream, 200, &answer, false),
        Err(_) => respond(
            stream,
            504,
            json!({"ok": false, "error": "Lattice did not answer in time"}),
        ),
    }
}

fn respond(stream: &mut TcpStream, status: u16, value: Value) {
    write_response(stream, status, &value.to_string(), false);
}

fn write_response(stream: &mut TcpStream, status: u16, body: &str, empty: bool) {
    let reason = match status {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        404 => "Not Found",
        503 => "Service Unavailable",
        504 => "Gateway Timeout",
        _ => "OK",
    };
    let body = if empty { "" } else { body };
    let response = format!(
        "HTTP/1.1 {status} {reason}\r\n\
         Content-Type: application/json; charset=utf-8\r\n\
         Content-Length: {}\r\n\
         Access-Control-Allow-Origin: *\r\n\
         Access-Control-Allow-Headers: content-type,x-lattice-token\r\n\
         Access-Control-Allow-Methods: GET,POST,OPTIONS\r\n\
         Connection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

fn find(bytes: &[u8], needle: &[u8]) -> Option<usize> {
    bytes
        .windows(needle.len())
        .position(|window| window == needle)
}
