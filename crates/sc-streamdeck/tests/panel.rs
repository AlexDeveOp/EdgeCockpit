//! The panel with a stand-in plugin: its server's rules, the deck it plays and the layout it keeps.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use sc_streamdeck::keys::{ENCODER_MASTER_MODE, GAUGE, TRIGGER};
use sc_streamdeck::log::Logger;
use sc_streamdeck::panel::{Config, Panel};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc::unbounded_channel;
use tokio_tungstenite::tungstenite::{client::IntoClientRequest, Message};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

const PATIENCE: Duration = Duration::from_secs(10);

struct Socket(WebSocketStream<MaybeTlsStream<TcpStream>>);

impl Socket {
    async fn open(panel: &Panel, path: &str, headers: &[(&'static str, &str)]) -> Option<Self> {
        let mut request = format!("ws://{}{path}", panel.address)
            .into_client_request()
            .expect("a request");
        for (name, value) in headers {
            request
                .headers_mut()
                .insert(*name, value.parse().expect("a header value"));
        }
        let (socket, _) = tokio_tungstenite::connect_async(request).await.ok()?;
        Some(Socket(socket))
    }

    async fn screen(panel: &Panel) -> Self {
        Socket::open(panel, "/deck", &[]).await.expect("a screen")
    }

    async fn plugin(panel: &Panel) -> Self {
        let mut socket = Socket::open(panel, "/", &[]).await.expect("a socket");
        socket
            .send(json!({ "event": "registerPlugin", "uuid": panel.token }))
            .await;
        socket
    }

    async fn send(&mut self, message: Value) {
        self.0
            .send(Message::Text(message.to_string()))
            .await
            .expect("sent");
    }

    async fn find(&mut self, wanted: impl Fn(&Value) -> bool) -> Value {
        tokio::time::timeout(PATIENCE, async {
            loop {
                let message = self.0.next().await.expect("open").expect("a message");
                if let Message::Text(text) = message {
                    let value: Value = serde_json::from_str(&text).expect("JSON");
                    if wanted(&value) {
                        return value;
                    }
                }
            }
        })
        .await
        .expect("the message arrives")
    }

    async fn event(&mut self, name: &str) -> Value {
        self.find(|message| message["event"] == name).await
    }

    async fn view(&mut self, wanted: impl Fn(&Value) -> bool) -> Value {
        self.find(|message| message["type"] == "view" && wanted(message))
            .await
    }

    async fn is_closed(&mut self) -> bool {
        tokio::time::timeout(PATIENCE, async {
            loop {
                match self.0.next().await {
                    Some(Ok(Message::Close(_)) | Err(_)) | None => return true,
                    Some(Ok(_)) => {}
                }
            }
        })
        .await
        .unwrap_or(false)
    }
}

fn layout() -> Value {
    json!({
        "version": 1,
        "pages": ["one", "two"],
        "layers": {
            "one": {
                "name": "Flight",
                "keys": {
                    "0,0": { "uuid": GAUGE, "settings": {} },
                    "1,0": { "uuid": "com.elgato.streamdeck.profile.openchild", "settings": { "ProfileUUID": "FOLDER" } },
                },
                "dials": { "0": { "uuid": ENCODER_MASTER_MODE, "settings": {} } },
            },
            "two": { "name": "Ship", "keys": { "0,0": { "uuid": TRIGGER, "settings": {} } } },
            "folder": { "name": "Happy", "keys": { "0,0": { "uuid": "com.elgato.streamdeck.profile.backtoparent" } } },
        },
    })
}

async fn start(dir: &Path) -> Panel {
    let bundle = dir.join("bundle");
    std::fs::create_dir_all(bundle.join("panel")).expect("a folder");
    std::fs::write(bundle.join("panel/default.json"), layout().to_string()).expect("a layout");
    std::fs::write(bundle.join("panel/index.html"), "<!DOCTYPE html>panel").expect("a page");
    std::fs::write(dir.join("secret.txt"), "secret").expect("a file");
    let (out, _) = unbounded_channel();
    let config = Config {
        port: 0,
        bundle,
        data: dir.join("data"),
        plugin: None,
    };
    Panel::start(config, Arc::new(Logger::new(out)))
        .await
        .expect("a panel")
}

async fn get(panel: &Panel, request: &str, host: &str) -> String {
    let mut stream = TcpStream::connect(panel.address).await.expect("connected");
    let head = format!("{request} HTTP/1.1\r\nHost: {host}\r\n\r\n");
    stream.write_all(head.as_bytes()).await.expect("written");
    let mut answer = String::new();
    stream.read_to_string(&mut answer).await.expect("an answer");
    answer
}

#[tokio::test]
async fn it_serves_its_page_and_nothing_outside_the_bundle() {
    let dir = tempfile::tempdir().expect("a folder");
    let panel = start(dir.path()).await;
    let host = format!("localhost:{}", panel.address.port());

    let page = get(&panel, "GET /?edit", &host).await;
    assert!(page.starts_with("HTTP/1.1 200 OK"), "{page}");
    assert!(page.contains("frame-ancestors 'self' file:"), "{page}");
    assert!(page.ends_with("panel"), "{page}");
    for (request, host, status) in [
        ("GET /none.js", host.as_str(), "404"),
        ("GET /plugin/../../secret.txt", host.as_str(), "403"),
        ("GET /plugin/..%2f..%2fsecret.txt", host.as_str(), "403"),
        ("POST /", host.as_str(), "403"),
        ("GET /", "example.com", "403"),
        ("GET /", "localhost:1", "403"),
    ] {
        let answer = get(&panel, request, host).await;
        assert!(
            answer.starts_with(&format!("HTTP/1.1 {status}")),
            "{request} {host}: {answer}"
        );
    }
    panel.stop().await;
}

#[tokio::test]
async fn another_site_or_program_cannot_take_part() {
    let dir = tempfile::tempdir().expect("a folder");
    let panel = start(dir.path()).await;
    let ours = format!("http://localhost:{}", panel.address.port());

    assert!(Socket::open(&panel, "/deck", &[("origin", &ours)])
        .await
        .is_some());
    for headers in [
        [("origin", "https://example.com")],
        [("origin", "null")],
        [("host", "example.com")],
    ] {
        assert!(
            Socket::open(&panel, "/deck", &headers).await.is_none(),
            "{headers:?}"
        );
    }
    let mut intruder = Socket::open(&panel, "/", &[]).await.expect("a socket");
    intruder
        .send(json!({ "event": "registerPlugin", "uuid": "guess" }))
        .await;
    assert!(
        intruder.is_closed().await,
        "a plugin without the token is cut off"
    );
    panel.stop().await;
}

#[tokio::test]
async fn touches_reach_the_plugin_and_its_pictures_reach_the_screen() {
    let dir = tempfile::tempdir().expect("a folder");
    let panel = start(dir.path()).await;
    let mut screen = Socket::screen(&panel).await;
    let first = screen.view(|_| true).await;
    assert_eq!(first["connected"], false);
    assert_eq!(first["pages"], json!(["Flight", "Ship"]));

    let mut plugin = Socket::plugin(&panel).await;
    let device = plugin.event("deviceDidConnect").await;
    assert_eq!(device["deviceInfo"]["type"], 13);
    plugin.event("willAppear").await;
    screen.view(|view| view["connected"] == true).await;

    let (key, dial) = ("one|k|0,0", "one|d|0");
    plugin
        .send(json!({ "event": "setImage", "context": key, "payload": { "image": "data:a" } }))
        .await;
    let image = screen.find(|message| message["type"] == "image").await;
    assert_eq!(
        (&image["context"], &image["image"]),
        (&json!(key), &json!("data:a"))
    );

    screen.send(json!({ "type": "down", "context": key })).await;
    screen.send(json!({ "type": "up", "context": key })).await;
    let down = plugin.event("keyDown").await;
    assert_eq!(
        down["payload"]["coordinates"],
        json!({ "column": 0, "row": 0 })
    );
    plugin.event("keyUp").await;

    screen
        .send(json!({ "type": "rotate", "context": dial, "ticks": 99 }))
        .await;
    assert_eq!(plugin.event("dialRotate").await["payload"]["ticks"], 10);
    screen
        .send(json!({ "type": "tap", "context": dial, "x": 900, "y": -4, "hold": true }))
        .await;
    let tap = plugin.event("touchTap").await;
    assert_eq!(tap["payload"]["tapPos"], json!([199, 0]));
    assert_eq!(tap["payload"]["hold"], true);
    panel.stop().await;
}

#[tokio::test]
async fn a_screen_that_vanishes_lets_go_of_its_keys() {
    let dir = tempfile::tempdir().expect("a folder");
    let panel = start(dir.path()).await;
    let mut plugin = Socket::plugin(&panel).await;
    plugin.event("willAppear").await;
    let mut screen = Socket::screen(&panel).await;
    screen
        .send(json!({ "type": "down", "context": "one|d|0" }))
        .await;
    plugin.event("dialDown").await;
    drop(screen);
    plugin.event("dialUp").await;
    panel.stop().await;
}

#[tokio::test]
async fn pages_and_folders_open_and_close() {
    let dir = tempfile::tempdir().expect("a folder");
    let panel = start(dir.path()).await;
    let mut plugin = Socket::plugin(&panel).await;
    plugin.event("willAppear").await;
    let mut screen = Socket::screen(&panel).await;

    plugin
        .send(json!({ "event": "switchToProfile", "payload": { "profile": "profiles/EdgeCockpit Plus XL", "page": 1 } }))
        .await;
    plugin.event("willDisappear").await;
    assert_eq!(plugin.event("willAppear").await["action"], TRIGGER);
    screen.view(|view| view["page"] == 1).await;

    screen.send(json!({ "type": "page", "page": 0 })).await;
    screen
        .send(json!({ "type": "down", "context": "one|k|1,0" }))
        .await;
    screen
        .view(|view| view["slots"]["k|0,0"]["context"] == "folder|k|0,0")
        .await;
    screen
        .send(json!({ "type": "down", "context": "folder|k|0,0" }))
        .await;
    screen
        .view(|view| view["slots"]["k|0,0"]["context"] == "one|k|0,0")
        .await;
    panel.stop().await;
}

#[tokio::test]
async fn edits_are_kept_and_bad_ones_refused() {
    let dir = tempfile::tempdir().expect("a folder");
    let panel = start(dir.path()).await;
    let mut screen = Socket::screen(&panel).await;
    screen
        .send(json!({ "type": "put", "kind": "d", "pos": "1", "uuid": GAUGE }))
        .await;
    screen
        .send(json!({ "type": "put", "kind": "k", "pos": "9,0", "uuid": GAUGE }))
        .await;
    screen.send(json!({ "type": "import", "text": "{}" })).await;
    let refused = screen.find(|message| message["type"] == "imported").await;
    assert!(refused["error"].is_string(), "{refused}");
    screen
        .send(json!({ "type": "swap", "kind": "k", "from": "0,0", "to": "8,3" }))
        .await;
    screen
        .send(json!({ "type": "language", "value": "es" }))
        .await;
    screen.view(|view| view["language"] == "es").await;
    panel.stop().await;

    let panel = start(dir.path()).await;
    let mut screen = Socket::screen(&panel).await;
    let view = screen.view(|_| true).await;
    assert_eq!(view["language"], "es");
    assert_eq!(view["slots"]["k|8,3"]["uuid"], GAUGE);
    assert!(view["slots"]["k|0,0"].is_null());
    assert!(view["slots"]["d|1"].is_null());

    let official = layout().to_string().replace(
        "io.github.alexdeveop.edgecockpit.",
        "com.cloudimperiumgames.stardeck.",
    );
    screen
        .send(json!({ "type": "import", "text": official }))
        .await;
    let view = screen.view(|view| view["slots"]["k|0,0"].is_object()).await;
    assert_eq!(view["slots"]["k|0,0"]["uuid"], GAUGE);
    panel.stop().await;

    let kept = std::fs::read_dir(dir.path().join("data"))
        .expect("the data folder")
        .filter_map(Result::ok)
        .filter(|file| {
            let name = file.file_name();
            name.to_string_lossy().starts_with("profile-previous-")
        })
        .count();
    assert_eq!(kept, 1, "an import keeps the layout it replaces");
}

#[tokio::test]
async fn a_damaged_layout_is_set_aside() {
    let dir = tempfile::tempdir().expect("a folder");
    let data = dir.path().join("data");
    std::fs::create_dir_all(&data).expect("a folder");
    std::fs::write(data.join("profile.json"), "{ broken").expect("a file");
    let panel = start(dir.path()).await;
    let view = Socket::screen(&panel).await.view(|_| true).await;
    assert_eq!(view["pages"], json!(["Flight", "Ship"]));
    panel.stop().await;
    let aside = std::fs::read_dir(&data)
        .expect("the data folder")
        .filter_map(Result::ok)
        .any(|file| file.file_name().to_string_lossy().contains("broken"));
    assert!(aside);
}
