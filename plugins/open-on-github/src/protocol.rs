//! JSON-RPC 2.0 over `Content-Length` frames, as Winc talks to a code plugin.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{self, BufRead, Read, Write};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const MAX_FRAME: usize = 100 << 20;

/// A connection to Winc.
#[derive(Clone)]
pub struct Host {
    inner: Arc<Inner>,
}

struct Inner {
    out: Mutex<Box<dyn Write + Send>>,
    next: AtomicU64,
    pending: Mutex<Pending>,
    closed: AtomicBool,
}

#[derive(Default)]
struct Pending {
    closed: bool,
    map: HashMap<u64, mpsc::Sender<Result<Value, String>>>,
}

/// A message from Winc.
pub enum Incoming {
    Notification {
        method: String,
        params: Value,
    },
    Request {
        id: Value,
        method: String,
        _params: Value,
    },
    Exit,
}

impl Host {
    pub fn stdio() -> Self {
        Self::new(io::stdout())
    }

    pub fn new(out: impl Write + Send + 'static) -> Self {
        Self {
            inner: Arc::new(Inner {
                out: Mutex::new(Box::new(out)),
                next: AtomicU64::new(0),
                pending: Mutex::new(Pending::default()),
                closed: AtomicBool::new(false),
            }),
        }
    }

    pub fn notify(&self, method: &str, params: Value) {
        self.send(&json!({"jsonrpc":"2.0","method":method,"params":params}));
    }

    pub fn respond(&self, id: &Value, result: Result<Value, (i32, String)>) {
        let mut message = json!({"jsonrpc":"2.0","id":id});
        match result {
            Ok(value) => message["result"] = value,
            Err((code, message_text)) => {
                message["error"] = json!({"code": code, "message": message_text});
            }
        }
        self.send(&message);
    }

    /// Sends a request to Winc and waits for the reply.
    pub fn request(&self, method: &str, params: Value, timeout: Duration) -> Result<Value, String> {
        let id = self.inner.next.fetch_add(1, Ordering::Relaxed) + 1;
        let (tx, rx) = mpsc::channel();
        {
            let mut pending = self.inner.pending.lock().unwrap();
            if pending.closed {
                return Err("The connection to Winc is closed.".to_owned());
            }
            pending.map.insert(id, tx);
        }
        self.send(&json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}));
        let deadline = Instant::now() + timeout;
        loop {
            let wait = deadline
                .saturating_duration_since(Instant::now())
                .min(Duration::from_millis(50));
            match rx.recv_timeout(wait) {
                Ok(reply) => return reply,
                Err(RecvTimeoutError::Disconnected) => {
                    return Err("The connection to Winc is closed.".to_owned());
                }
                Err(RecvTimeoutError::Timeout) => {
                    if Instant::now() >= deadline {
                        self.inner.pending.lock().unwrap().map.remove(&id);
                        self.notify("$/cancelRequest", json!({"id": id}));
                        return Err(format!("{method} timed out."));
                    }
                }
            }
        }
    }

    fn send(&self, message: &Value) {
        if self.inner.closed.load(Ordering::Relaxed) {
            return;
        }
        let Ok(bytes) = serde_json::to_vec(message) else {
            return;
        };
        let failed = {
            let mut out = self.inner.out.lock().unwrap();
            write_frame(&mut *out, &bytes).is_err()
        };
        if failed {
            self.shutdown();
        }
    }

    fn shutdown(&self) {
        self.inner.closed.store(true, Ordering::Relaxed);
        let mut pending = self.inner.pending.lock().unwrap();
        pending.closed = true;
        pending.map.clear();
    }

    fn deliver(&self, message: &Value) {
        let Some(id) = message.get("id").and_then(Value::as_u64) else {
            return;
        };
        let Some(tx) = self.inner.pending.lock().unwrap().map.remove(&id) else {
            return;
        };
        let reply = if let Some(error) = message.get("error").filter(|error| !error.is_null()) {
            Err(error["message"]
                .as_str()
                .unwrap_or("Winc request failed.")
                .to_owned())
        } else {
            Ok(message.get("result").cloned().unwrap_or(Value::Null))
        };
        let _ = tx.send(reply);
    }
}

/// Reads stdin until `winc/exit` or the end of input.
pub fn serve(host: &Host, mut on_message: impl FnMut(&Host, Incoming) -> bool) {
    let reader_host = host.clone();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut input = io::BufReader::new(io::stdin());
        while let Some(message) = read_frame(&mut input) {
            if message["jsonrpc"] != "2.0" {
                continue;
            }
            if message.get("method").is_none() {
                reader_host.deliver(&message);
                continue;
            }
            let method = message["method"].as_str().unwrap_or_default().to_owned();
            let params = message.get("params").cloned().unwrap_or(Value::Null);
            if method == "winc/exit" {
                let _ = tx.send(Incoming::Exit);
                break;
            }
            if let Some(id) = message.get("id").cloned() {
                if tx
                    .send(Incoming::Request {
                        id,
                        method,
                        _params: params,
                    })
                    .is_err()
                {
                    break;
                }
            } else if tx.send(Incoming::Notification { method, params }).is_err() {
                break;
            }
        }
        let _ = tx.send(Incoming::Exit);
        reader_host.shutdown();
    });

    while let Ok(incoming) = rx.recv() {
        let stop = matches!(incoming, Incoming::Exit);
        if !on_message(host, incoming) || stop {
            break;
        }
    }
}

fn read_frame(input: &mut impl BufRead) -> Option<Value> {
    let mut length = None;
    let mut remaining = 8192usize;
    loop {
        let mut line = String::new();
        let count = input
            .by_ref()
            .take(remaining as u64)
            .read_line(&mut line)
            .ok()?;
        if count == 0 || !line.ends_with('\n') {
            return None;
        }
        remaining = remaining.saturating_sub(count);
        if line == "\r\n" || line == "\n" {
            break;
        }
        let (name, value) = line.trim().split_once(':')?;
        if name.eq_ignore_ascii_case("Content-Length") {
            if length.is_some() {
                return None;
            }
            length = Some(value.trim().parse::<usize>().ok()?);
        }
    }
    let length = length.filter(|n| *n <= MAX_FRAME)?;
    let mut body = vec![0; length];
    input.read_exact(&mut body).ok()?;
    serde_json::from_slice(&body).ok()
}

fn write_frame(out: &mut impl Write, body: &[u8]) -> io::Result<()> {
    write!(out, "Content-Length: {}\r\n\r\n", body.len())?;
    out.write_all(body)?;
    out.flush()
}

/// Windows pipes translate `\n` unless stdio is binary.
pub fn prepare_stdio() {
    #[cfg(windows)]
    unsafe {
        extern "C" {
            fn _setmode(fd: i32, mode: i32) -> i32;
        }
        const O_BINARY: i32 = 0x8000;
        _setmode(0, O_BINARY);
        _setmode(1, O_BINARY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_round_trip() {
        let mut bytes = Vec::new();
        write_frame(&mut bytes, br#"{"a":1}"#).unwrap();
        let mut cursor = io::Cursor::new(bytes);
        let mut input = io::BufReader::new(&mut cursor);
        assert_eq!(read_frame(&mut input), Some(json!({"a":1})));
    }
}
