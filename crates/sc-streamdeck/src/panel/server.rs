//! The panel's small web server: its own pages, and the websockets of screens, inspectors and plugin.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::{unbounded_channel, UnboundedSender};
use tokio_tungstenite::tungstenite::{protocol::WebSocketConfig, Message};
use tokio_tungstenite::WebSocketStream;

use super::{Event, Peer};

const HEAD_LIMIT: usize = 16 * 1024;
const MESSAGE_LIMIT: usize = 16 * 1024 * 1024;
const PATIENCE: Duration = Duration::from_secs(5);

pub(super) struct Server {
    pub port: u16,
    pub bundle: PathBuf,
    /// The secret the plugin process registers with, so no other program can pose as it.
    pub token: String,
    pub events: UnboundedSender<Event>,
    pub next_id: AtomicU64,
}

pub(super) async fn run(server: Arc<Server>, listener: TcpListener) {
    loop {
        match listener.accept().await {
            Ok((stream, _)) => {
                let server = Arc::clone(&server);
                tokio::spawn(async move { server.connection(stream).await });
            }
            Err(_) => tokio::time::sleep(Duration::from_millis(200)).await,
        }
    }
}

struct Head {
    length: usize,
    method: String,
    path: String,
    headers: HashMap<String, String>,
}

impl Head {
    fn parse(bytes: &[u8]) -> Option<Self> {
        let text = std::str::from_utf8(bytes).ok()?;
        let mut lines = text.split("\r\n");
        let mut request = lines.next()?.split(' ');
        let (method, target) = (request.next()?, request.next()?);
        let headers = lines
            .filter_map(|line| line.split_once(':'))
            .map(|(name, value)| (name.to_ascii_lowercase(), value.trim().to_owned()))
            .collect();
        Some(Head {
            length: bytes.len(),
            method: method.to_owned(),
            path: target.split(['?', '#']).next()?.to_owned(),
            headers,
        })
    }

    fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(String::as_str)
    }
}

// Peeked, not read: a websocket handshake has to find the request still in the stream.
async fn head(stream: &TcpStream) -> Option<Head> {
    let mut buffer = vec![0; HEAD_LIMIT];
    loop {
        let count = stream.peek(&mut buffer).await.ok()?;
        if count == 0 {
            return None;
        }
        if let Some(end) = buffer[..count].windows(4).position(|w| w == b"\r\n\r\n") {
            return Head::parse(&buffer[..end + 4]);
        }
        if count == buffer.len() {
            return None;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

impl Server {
    async fn connection(&self, mut stream: TcpStream) {
        let Ok(Some(head)) = tokio::time::timeout(PATIENCE, head(&stream)).await else {
            return;
        };
        let upgrade = head
            .header("upgrade")
            .is_some_and(|value| value.eq_ignore_ascii_case("websocket"));
        if upgrade && self.allows(&head) {
            let limits = WebSocketConfig {
                max_message_size: Some(MESSAGE_LIMIT),
                ..WebSocketConfig::default()
            };
            let handshake = tokio_tungstenite::accept_async_with_config(stream, Some(limits));
            if let Ok(Ok(socket)) = tokio::time::timeout(PATIENCE, handshake).await {
                self.socket(socket, &head).await;
            }
            return;
        }

        // Windows resets a connection that closes with unread input, and the answer goes with it.
        let mut request = vec![0; head.length];
        if stream.read_exact(&mut request).await.is_err() {
            return;
        }
        let response = if upgrade {
            status("403 Forbidden")
        } else {
            self.page(&head)
        };
        let _ = tokio::time::timeout(PATIENCE, async {
            stream.write_all(&response).await?;
            stream.shutdown().await
        })
        .await;
    }

    fn is_our_host(&self, host: &str) -> bool {
        host.strip_suffix(&format!(":{}", self.port))
            .is_some_and(|name| matches!(name, "127.0.0.1" | "localhost"))
    }

    /// A web page somewhere else must not press buttons in the game: its `Origin` gives it away,
    /// and a name pointed at this PC shows in `Host`.
    fn allows(&self, head: &Head) -> bool {
        let origin = head.header("origin").is_none_or(|origin| {
            origin
                .strip_prefix("http://")
                .is_some_and(|host| self.is_our_host(host))
        });
        origin
            && head
                .header("host")
                .is_some_and(|host| self.is_our_host(host))
    }

    fn page(&self, head: &Head) -> Vec<u8> {
        if head.method != "GET"
            || !head
                .header("host")
                .is_some_and(|host| self.is_our_host(host))
        {
            return status("403 Forbidden");
        }
        let Some(file) = resolve(&self.bundle, &head.path) else {
            return status("403 Forbidden");
        };
        let Ok(contents) = std::fs::read(&file) else {
            return status("404 Not Found");
        };
        let mut response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\n\
             Content-Security-Policy: frame-ancestors 'self' file:\r\n\
             X-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
            mime(&file),
            contents.len()
        )
        .into_bytes();
        response.extend(contents);
        response
    }

    async fn socket(&self, mut socket: WebSocketStream<TcpStream>, head: &Head) {
        let peer = if head.path == "/deck" {
            Peer::Screen
        } else {
            let Ok(Some(hello)) = tokio::time::timeout(PATIENCE, next_json(&mut socket)).await
            else {
                return;
            };
            let uuid = hello["uuid"].as_str().unwrap_or_default();
            match hello["event"].as_str() {
                Some("registerPropertyInspector") => {
                    Peer::Inspector(uuid.strip_prefix("pi:").unwrap_or(uuid).to_owned())
                }
                Some("registerPlugin") if uuid == self.token => Peer::Plugin,
                _ => return,
            }
        };

        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (outgoing, mut queue) = unbounded_channel::<String>();
        if self.events.send(Event::Joined(id, peer, outgoing)).is_err() {
            return;
        }
        loop {
            tokio::select! {
                message = queue.recv() => {
                    let Some(message) = message else { break };
                    if socket.send(Message::Text(message)).await.is_err() { break }
                }
                message = next_json(&mut socket) => {
                    let Some(message) = message else { break };
                    if self.events.send(Event::Message(id, message)).is_err() { break }
                }
            }
        }
        let _ = self.events.send(Event::Left(id));
        let _ = tokio::time::timeout(PATIENCE, socket.close(None)).await;
    }
}

/// The next message that is JSON; `None` once the socket is gone.
async fn next_json(socket: &mut WebSocketStream<TcpStream>) -> Option<Value> {
    loop {
        if let Message::Text(text) = socket.next().await?.ok()? {
            if let Ok(value) = serde_json::from_str(&text) {
                return Some(value);
            }
        }
    }
}

fn status(line: &str) -> Vec<u8> {
    format!("HTTP/1.1 {line}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").into_bytes()
}

/// `/plugin/...` is the bundle, for the inspector and the art; everything else is the panel's page.
fn resolve(bundle: &Path, path: &str) -> Option<PathBuf> {
    let path = percent_decode(path.strip_prefix('/')?)?;
    let (mut file, rest) = match path.strip_prefix("plugin/") {
        Some(rest) => (bundle.to_path_buf(), rest),
        None if path.is_empty() => (bundle.join("panel"), "index.html"),
        None => (bundle.join("panel"), path.as_str()),
    };
    for part in rest.split('/') {
        if part.is_empty() || part.starts_with('.') || part.contains(['\\', ':', '\0']) {
            return None;
        }
        file.push(part);
    }
    Some(file)
}

fn percent_decode(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.bytes();
    while let Some(byte) = rest.next() {
        if byte == b'%' {
            let digits = [rest.next()?, rest.next()?];
            let digits = std::str::from_utf8(&digits).ok()?;
            bytes.push(u8::from_str_radix(digits, 16).ok()?);
        } else {
            bytes.push(byte);
        }
    }
    String::from_utf8(bytes).ok()
}

fn mime(file: &Path) -> &'static str {
    match file.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json",
        Some("png") => "image/png",
        Some("svg") => "image/svg+xml",
        Some("ttf") => "font/ttf",
        Some("otf") => "font/otf",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_stays_inside_the_bundle() {
        let bundle = Path::new("bundle");
        assert_eq!(
            resolve(bundle, "/"),
            Some(bundle.join("panel").join("index.html"))
        );
        assert_eq!(
            resolve(bundle, "/plugin/imgs/a%20b.png"),
            Some(bundle.join("imgs").join("a b.png"))
        );
        for bad in [
            "",
            "x",
            "//x",
            "/../x",
            "/%2e%2e/x",
            "/plugin/..%2fx",
            "/plugin/..%5cx",
            "/plugin/C:/x",
            "/%zz",
            "/%2",
            "/plugin/",
        ] {
            assert_eq!(resolve(bundle, bad), None, "{bad}");
        }
    }
}
