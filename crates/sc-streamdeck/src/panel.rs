//! A virtual Stream Deck + XL in a web page, for the Corsair Xeneon Edge and the editor on the PC.
//!
//! iCUE's Stream Deck widget has no dials, so the plugin hosts its own deck: it serves the page on
//! this PC, plays the part of the Stream Deck app and runs a second copy of itself against it. That
//! copy only runs while a screen or the editor is open.

pub mod profile;
mod server;

use std::collections::{BTreeSet, HashMap};
use std::hash::{BuildHasher, Hasher};
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicU64;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Map, Value};
use tokio::net::TcpListener;
use tokio::process::{Child, Command};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio::time::Instant;

use crate::game_process::{is_game, GAME_EXES};
use crate::log::Logger;
use crate::profiles::{SD_PAGE, SD_PROFILE};
use crate::PLUGIN_UUID;
use profile::{Kind, Profile, Slot, BACK_TO_PARENT, COLUMNS, OPEN_CHILD, ROWS};

pub const DEFAULT_PORT: u16 = 2950;
/// Moves the panel to another port; `0` turns it off.
pub const PORT_ENV: &str = "EDGECOCKPIT_PANEL_PORT";
/// Where the layout is kept, instead of `%APPDATA%\EdgeCockpit`.
pub const DATA_ENV: &str = "EDGECOCKPIT_DATA_DIR";
/// Set for the copy that the panel starts, which must not start a panel of its own.
pub const CHILD_ENV: &str = "EDGECOCKPIT_PANEL_CHILD";

const PROFILE: &str = "EdgeCockpit Plus XL";
const DEVICE: &str = "edgecockpit-panel";
const DEVICE_TYPE: u32 = 13;
const SAVE_AFTER: Duration = Duration::from_millis(300);
const IDLE_AFTER: Duration = Duration::from_secs(30);
const RETRY_PORT: Duration = Duration::from_secs(15);
const WATCH_GAME: Duration = Duration::from_secs(10);
const LONGEST_RESTART: Duration = Duration::from_secs(30);

type Out = UnboundedSender<String>;

enum Peer {
    Screen,
    Inspector(String),
    Plugin,
}

enum Event {
    Joined(u64, Peer, Out),
    Message(u64, Value),
    Left(u64),
    Game(bool),
}

#[derive(Clone)]
pub struct Config {
    pub port: u16,
    pub bundle: PathBuf,
    pub data: PathBuf,
    /// The plugin to run against the panel; `None` leaves that to the caller.
    pub plugin: Option<PathBuf>,
}

impl Config {
    /// The panel as the Stream Deck app's copy of the plugin runs it; `None` when it must not.
    #[must_use]
    pub fn from_env() -> Option<Self> {
        if std::env::var_os(CHILD_ENV).is_some() {
            return None;
        }
        let port = match std::env::var(PORT_ENV) {
            Ok(port) => port.parse().ok()?,
            Err(_) => DEFAULT_PORT,
        };
        if port == 0 {
            return None;
        }
        let data = match std::env::var_os(DATA_ENV) {
            Some(data) => PathBuf::from(data),
            None => Path::new(&std::env::var_os("APPDATA")?).join("EdgeCockpit"),
        };
        Some(Config {
            port,
            bundle: crate::render::art::plugin_dir()?,
            data,
            plugin: Some(std::env::current_exe().ok()?),
        })
    }
}

/// A running panel. Dropping it ends the server but may lose the last change: call [`Panel::stop`].
pub struct Panel {
    pub address: SocketAddr,
    /// What a plugin has to register as.
    pub token: String,
    stop: Option<oneshot::Sender<()>>,
    server: JoinHandle<()>,
    host: JoinHandle<()>,
}

impl Panel {
    /// # Errors
    /// When the port is taken, or there is no layout to show.
    pub async fn start(config: Config, logger: Arc<Logger>) -> std::io::Result<Self> {
        // The port first: a second copy must not touch the files of the first.
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, config.port)).await?;
        let address = listener.local_addr()?;
        let token = token();
        let (events, inbox) = unbounded_channel();
        let server = Arc::new(server::Server {
            port: address.port(),
            bundle: config.bundle.clone(), // clone: the host reads the default layout from it
            token: token.clone(),          // clone: one for the server, one for the plugin's launch
            events: events.clone(),        // clone: the host's game watch reports through it too
            next_id: AtomicU64::new(0),
        });
        let host = Host::new(config, address.port(), token.clone(), events, logger)?;
        let (stop, stopped) = oneshot::channel();
        Ok(Panel {
            address,
            token,
            stop: Some(stop),
            server: tokio::spawn(server::run(server, listener)),
            host: tokio::spawn(host.run(inbox, stopped)),
        })
    }

    /// Saves the layout and ends the plugin copy.
    pub async fn stop(mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        let _ = (&mut self.host).await;
    }
}

impl Drop for Panel {
    fn drop(&mut self) {
        self.server.abort();
        if self.stop.is_some() {
            self.host.abort();
        }
    }
}

/// Keeps a panel up until `stopped` resolves, waiting while another program holds the port.
pub async fn serve(
    config: Option<Config>,
    logger: Arc<Logger>,
    mut stopped: oneshot::Receiver<()>,
) {
    let Some(config) = config else {
        return;
    };
    let mut told = false;
    loop {
        // clone: the port may be taken, and then it starts again
        match Panel::start(config.clone(), Arc::clone(&logger)).await {
            Ok(panel) => {
                logger.info(format!("panel on http://localhost:{}", config.port));
                let _ = stopped.await;
                panel.stop().await;
                return;
            }
            Err(error) if !told => {
                told = true;
                logger.warn(format!(
                    "no panel on port {} yet, still trying: {error}",
                    config.port
                ));
            }
            Err(_) => {}
        }
        tokio::select! {
            () = tokio::time::sleep(RETRY_PORT) => {}
            _ = &mut stopped => return,
        }
    }
}

// The hasher's keys come from the system's random source, which spares a dependency.
fn token() -> String {
    let part = || {
        let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
        hasher.write_u8(0);
        hasher.finish()
    };
    format!("{:016x}{:016x}", part(), part())
}

struct Host {
    config: Config,
    port: u16,
    token: String,
    events: UnboundedSender<Event>,
    logger: Arc<Logger>,
    profile: Profile,
    globals: Value,
    language: &'static str,
    page: usize,
    folder: Option<String>,
    images: HashMap<String, String>,
    screens: HashMap<u64, Out>,
    /// What each screen holds down, to let go if it vanishes.
    held: HashMap<u64, BTreeSet<String>>,
    inspectors: HashMap<u64, (String, Out)>,
    plugin: Option<(u64, Out)>,
    child: Option<Child>,
    launched: Instant,
    failures: u32,
    game_up: bool,
    save_at: Option<Instant>,
    launch_at: Option<Instant>,
    idle_at: Option<Instant>,
}

/// A context is `layer|kind|position`, so it says where its slot is.
fn context_of(layer: &str, kind: Kind, position: &str) -> String {
    format!("{layer}|{}|{position}", kind.letter())
}

fn parse_context(context: &str) -> Option<(&str, Kind, &str)> {
    let mut parts = context.split('|');
    let (layer, kind, position) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() {
        return None;
    }
    Some((layer, Kind::parse(kind)?, position))
}

async fn until(at: Option<Instant>) {
    match at {
        Some(at) => tokio::time::sleep_until(at).await,
        None => std::future::pending().await,
    }
}

async fn exit(child: &mut Option<Child>) {
    match child {
        Some(child) => drop(child.wait().await),
        None => std::future::pending().await,
    }
}

fn stamp() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis())
}

fn write(file: &Path, text: &str) -> std::io::Result<()> {
    let fresh = file.with_extension("tmp");
    std::fs::write(&fresh, text)?;
    std::fs::rename(&fresh, file)
}

impl Host {
    fn new(
        config: Config,
        port: u16,
        token: String,
        events: UnboundedSender<Event>,
        logger: Arc<Logger>,
    ) -> std::io::Result<Self> {
        std::fs::create_dir_all(&config.data)?;
        let default = default_profile(&config.bundle)?;
        let profile =
            load(&config.data.join("profile.json"), &logger, Profile::parse).unwrap_or(default);
        let mut saved = load(&config.data.join("settings.json"), &logger, |text| {
            serde_json::from_str::<Map<String, Value>>(text).map_err(|error| error.to_string())
        })
        .unwrap_or_default();
        let globals = saved.remove("plugin").filter(Value::is_object);
        Ok(Host {
            language: language(saved.get("language")),
            config,
            port,
            token,
            events,
            logger,
            profile,
            globals: globals.unwrap_or_else(
                || json!({ "auto_profile_switch": true, "auto_profile_switch_prompted": true }),
            ),
            page: 0,
            folder: None,
            images: HashMap::new(),
            screens: HashMap::new(),
            held: HashMap::new(),
            inspectors: HashMap::new(),
            plugin: None,
            child: None,
            launched: Instant::now(),
            failures: 0,
            game_up: false,
            save_at: None,
            launch_at: None,
            idle_at: None,
        })
    }

    async fn run(mut self, mut inbox: UnboundedReceiver<Event>, mut stop: oneshot::Receiver<()>) {
        let mut game = tokio::time::interval(WATCH_GAME);
        loop {
            let (save_at, launch_at, idle_at) = (self.save_at, self.launch_at, self.idle_at);
            let watching = self.child.is_some();
            tokio::select! {
                event = inbox.recv() => match event {
                    Some(event) => self.handle(event),
                    None => break,
                },
                () = until(save_at) => self.save(),
                () = until(launch_at) => self.launch(),
                () = until(idle_at) => self.rest().await,
                () = exit(&mut self.child) => self.exited(),
                _ = game.tick(), if watching => self.look_for_game(),
                _ = &mut stop => break,
            }
        }
        if self.save_at.is_some() {
            self.save();
        }
        self.rest().await;
    }

    // --- The plugin's process ---

    fn launch(&mut self) {
        self.launch_at = None;
        let Some(plugin) = self.config.plugin.as_ref() else {
            return;
        };
        if self.child.is_some() {
            return;
        }
        let mut command = Command::new(plugin);
        command
            .args(["-port", &self.port.to_string()])
            .args(["-pluginUUID", &self.token])
            .args(["-registerEvent", "registerPlugin"])
            .args(["-info", &info().to_string()])
            .env(CHILD_ENV, "1")
            .current_dir(&self.config.bundle)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .kill_on_drop(true);
        #[cfg(windows)]
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        self.launched = Instant::now();
        match command.spawn() {
            Ok(child) => self.child = Some(child),
            Err(error) => {
                self.logger
                    .error(format!("the panel could not start its plugin: {error}"));
                self.retry();
            }
        }
    }

    fn retry(&mut self) {
        let wait = Duration::from_secs(1 << self.failures.min(5)).min(LONGEST_RESTART);
        self.failures += 1;
        self.launch_at = Some(Instant::now() + wait);
    }

    fn exited(&mut self) {
        self.child = None;
        self.plugin = None;
        if self.launched.elapsed() > Duration::from_secs(60) {
            self.failures = 0;
        }
        self.logger
            .warn("the panel's plugin ended; starting it again");
        self.retry();
        self.show();
    }

    /// Nobody is looking: the copy ends, and the next screen starts it again.
    async fn rest(&mut self) {
        self.idle_at = None;
        self.launch_at = None;
        self.plugin = None;
        if let Some(mut child) = self.child.take() {
            let _ = child.kill().await;
        }
    }

    fn look_for_game(&self) {
        let events = self.events.clone(); // clone: the look-up runs on another thread
        tokio::task::spawn_blocking(move || {
            let Ok(mut system) = sysinfo::System::new() else {
                return;
            };
            system.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
            let up = system
                .processes()
                .values()
                .any(|process| process.name().to_str().is_some_and(is_game));
            let _ = events.send(Event::Game(up));
        });
    }

    fn send_game(&self) {
        let event = if self.game_up {
            "applicationDidLaunch"
        } else {
            "applicationDidTerminate"
        };
        self.to_plugin(&json!({ "event": event, "payload": { "application": GAME_EXES[0] } }));
    }

    // --- Files ---

    fn save(&mut self) {
        self.save_at = None;
        let settings = json!({ "language": self.language, "plugin": self.globals });
        let saved = serde_json::to_string(&self.profile)
            .map_err(std::io::Error::from)
            .and_then(|text| write(&self.config.data.join("profile.json"), &text))
            .and_then(|()| {
                write(
                    &self.config.data.join("settings.json"),
                    &settings.to_string(),
                )
            });
        if let Err(error) = saved {
            self.logger
                .error(format!("the panel could not save its layout: {error}"));
        }
    }

    fn save_soon(&mut self) {
        self.save_at
            .get_or_insert_with(|| Instant::now() + SAVE_AFTER);
    }

    /// Keeps the current layout beside the new one, which then takes its place.
    fn replace(&mut self, profile: Profile) -> Result<(), String> {
        let file = format!("profile-previous-{}.json", stamp());
        let text = serde_json::to_string(&self.profile).map_err(|error| error.to_string())?;
        write(&self.config.data.join(file), &text).map_err(|error| error.to_string())?;
        self.leave();
        self.profile = profile;
        self.images.clear();
        self.page = 0;
        self.folder = None;
        self.enter();
        self.save_soon();
        self.show();
        Ok(())
    }

    // --- What is on the screen ---

    fn layer_id(&self) -> &str {
        self.folder
            .as_deref()
            .unwrap_or_else(|| &self.profile.pages[self.page])
    }

    fn slot(&self, context: &str) -> Option<&Slot> {
        let (layer, kind, position) = parse_context(context)?;
        self.profile.layers.get(layer)?.slots(kind).get(position)
    }

    fn slot_mut(&mut self, context: &str) -> Option<&mut Slot> {
        let (layer, kind, position) = parse_context(context)?;
        let layer = self.profile.layers.get_mut(layer)?;
        layer.slots_mut(kind).get_mut(position)
    }

    fn contexts(&self) -> Vec<String> {
        let id = self.layer_id();
        let Some(layer) = self.profile.layers.get(id) else {
            return Vec::new();
        };
        [Kind::Key, Kind::Dial]
            .into_iter()
            .flat_map(|kind| {
                let positions = layer.slots(kind).keys();
                positions.map(move |position| context_of(id, kind, position))
            })
            .collect()
    }

    fn view(&self) -> Value {
        let slots: Map<String, Value> = self
            .contexts()
            .into_iter()
            .filter_map(|context| {
                let slot = self.slot(&context)?;
                let (_, kind, position) = parse_context(&context)?;
                let place = format!("{}|{position}", kind.letter());
                let image = self.images.get(&context).or(slot.image.as_ref());
                let slot = json!({ "context": context, "uuid": slot.uuid, "image": image });
                Some((place, slot))
            })
            .collect();
        let pages: Vec<&str> = self
            .profile
            .pages
            .iter()
            .map(|page| self.profile.layers[page].name.as_str())
            .collect();
        json!({
            "type": "view",
            "page": self.page,
            "pages": pages,
            "connected": self.plugin.is_some(),
            "language": self.language,
            "slots": slots,
        })
    }

    fn to_screens(&self, message: &Value) {
        let text = message.to_string();
        for screen in self.screens.values() {
            let _ = screen.send(text.clone()); // clone: one copy per screen
        }
    }

    fn show(&self) {
        self.to_screens(&self.view());
    }

    fn go(&mut self, page: usize, folder: Option<String>) {
        let next = folder.as_ref().or(self.profile.pages.get(page));
        if next.is_none_or(|next| next == self.layer_id()) {
            return;
        }
        self.leave();
        self.page = page;
        self.folder = folder;
        self.enter();
        self.show();
    }

    fn leave(&self) {
        for context in self.contexts() {
            self.tell("willDisappear", &context, json!({}));
        }
    }

    fn enter(&self) {
        for context in self.contexts() {
            self.tell("willAppear", &context, json!({}));
        }
    }

    fn place(&mut self, kind: Kind, position: &str, slot: Option<Slot>) {
        let layer = self.layer_id().to_owned();
        let context = context_of(&layer, kind, position);
        self.tell("willDisappear", &context, json!({}));
        self.images.remove(&context);
        let page = self.page;
        let Some(layer) = self.profile.layers.get_mut(&layer) else {
            return;
        };
        let Some(mut slot) = slot else {
            layer.slots_mut(kind).remove(position);
            return;
        };
        if slot.is_ours() {
            // The plugin tells its page from these two.
            slot.settings[SD_PROFILE] = json!(PROFILE);
            slot.settings[SD_PAGE] = json!(page);
        }
        layer.slots_mut(kind).insert(position.to_owned(), slot);
        self.tell("willAppear", &context, json!({}));
    }

    // --- Messages to the plugin and its inspectors ---

    fn to_plugin(&self, message: &Value) {
        if let Some((_, plugin)) = &self.plugin {
            let _ = plugin.send(message.to_string());
        }
    }

    fn event(&self, name: &str, context: &str, extra: Value) -> Option<Value> {
        let slot = self.slot(context)?;
        let (_, kind, position) = parse_context(context)?;
        let (column, row) = kind.coordinates(position)?;
        let mut payload = json!({
            "settings": slot.settings,
            "coordinates": { "column": column, "row": row },
            "controller": if kind == Kind::Dial { "Encoder" } else { "Keypad" },
            "isInMultiAction": false,
        });
        if kind == Kind::Key {
            payload["state"] = json!(0);
        }
        if let Value::Object(extra) = extra {
            for (name, value) in extra {
                payload[name] = value;
            }
        }
        Some(json!({
            "event": name, "action": slot.uuid, "context": context, "device": DEVICE,
            "payload": payload,
        }))
    }

    fn tell(&self, name: &str, context: &str, extra: Value) {
        if self.slot(context).is_some_and(Slot::is_ours) {
            if let Some(event) = self.event(name, context, extra) {
                self.to_plugin(&event);
            }
        }
    }

    fn globals_event(&self, request: &Value) -> Value {
        let mut event = json!({
            "event": "didReceiveGlobalSettings", "payload": { "settings": self.globals },
        });
        if let Some(id) = request.get("id") {
            event["id"] = id.clone(); // clone: the answer repeats the request's id
        }
        event
    }

    fn to_inspectors(&self, context: &str, message: &Value) {
        for (of, inspector) in self.inspectors.values() {
            if of == context {
                let _ = inspector.send(message.to_string());
            }
        }
    }

    fn inspector_notice(&self, name: &str, context: &str) {
        if let Some(slot) = self.slot(context) {
            self.to_plugin(&json!({
                "event": name, "action": slot.uuid, "context": context, "device": DEVICE,
            }));
        }
    }

    // --- Events ---

    fn handle(&mut self, event: Event) {
        match event {
            Event::Joined(id, Peer::Screen, out) => {
                let _ = out.send(self.view().to_string());
                self.screens.insert(id, out);
                self.idle_at = None;
                if self.child.is_none() && self.launch_at.is_none() {
                    self.launch();
                }
            }
            Event::Joined(id, Peer::Inspector(context), out) => {
                if self.slot(&context).is_some_and(Slot::is_ours) {
                    self.inspector_notice("propertyInspectorDidAppear", &context);
                    self.inspectors.insert(id, (context, out));
                }
            }
            Event::Joined(id, Peer::Plugin, out) => {
                self.plugin = Some((id, out));
                self.to_plugin(&self.globals_event(&Value::Null));
                self.to_plugin(&json!({
                    "event": "deviceDidConnect", "device": DEVICE, "deviceInfo": device(),
                }));
                self.enter();
                if self.game_up {
                    self.send_game();
                }
                self.show();
            }
            Event::Left(id) => self.left(id),
            Event::Game(up) => {
                if up != self.game_up {
                    self.game_up = up;
                    self.send_game();
                }
            }
            Event::Message(id, message) => {
                if self.is_plugin(id) {
                    self.on_plugin(&message);
                } else if self.screens.contains_key(&id) {
                    self.on_screen(id, &message);
                } else if let Some((context, out)) = self.inspectors.get(&id).cloned() {
                    self.on_inspector(&context, &out, &message);
                }
            }
        }
    }

    fn is_plugin(&self, id: u64) -> bool {
        self.plugin
            .as_ref()
            .is_some_and(|(plugin, _)| *plugin == id)
    }

    fn left(&mut self, id: u64) {
        if self.is_plugin(id) {
            self.plugin = None;
            self.show();
        }
        if self.screens.remove(&id).is_some() {
            for context in self.held.remove(&id).unwrap_or_default() {
                self.release(&context);
            }
            if self.screens.is_empty() {
                self.idle_at = Some(Instant::now() + IDLE_AFTER);
            }
        }
        if let Some((context, _)) = self.inspectors.remove(&id) {
            if !self.inspectors.values().any(|(of, _)| *of == context) {
                self.inspector_notice("propertyInspectorDidDisappear", &context);
            }
        }
    }

    fn release(&self, context: &str) {
        let dial = parse_context(context).is_some_and(|(_, kind, _)| kind == Kind::Dial);
        self.tell(if dial { "dialUp" } else { "keyUp" }, context, json!({}));
    }

    fn on_plugin(&mut self, message: &Value) {
        let context = message["context"].as_str().unwrap_or_default();
        let payload = &message["payload"];
        match message["event"].as_str().unwrap_or_default() {
            "setImage" => {
                let image = payload["image"].as_str().filter(|image| !image.is_empty());
                let image = match image {
                    Some(image) => {
                        self.images.insert(context.to_owned(), image.to_owned());
                        Some(image)
                    }
                    None => {
                        self.images.remove(context);
                        self.slot(context).and_then(|slot| slot.image.as_deref())
                    }
                };
                self.to_screens(&json!({ "type": "image", "context": context, "image": image }));
            }
            // A dial's part of the touch strip is one 200x100 picture.
            "setFeedback" => {
                let part = &payload["instrument"];
                if let Some(image) = part.as_str().or_else(|| part["value"].as_str()) {
                    self.images.insert(context.to_owned(), image.to_owned());
                    self.to_screens(
                        &json!({ "type": "image", "context": context, "image": image }),
                    );
                }
            }
            "setSettings" => {
                if self.set_settings(context, payload) {
                    if let Some(event) = self.event("didReceiveSettings", context, json!({})) {
                        self.to_inspectors(context, &event);
                    }
                }
            }
            "setGlobalSettings" => {
                self.set_globals(payload);
                let event = self.globals_event(&Value::Null).to_string();
                for (_, inspector) in self.inspectors.values() {
                    let _ = inspector.send(event.clone()); // clone: one copy per inspector
                }
            }
            "getGlobalSettings" => self.to_plugin(&self.globals_event(message)),
            "sendToPropertyInspector" => self.to_inspectors(context, message),
            "switchToProfile" => {
                if payload["profile"] == format!("profiles/{PROFILE}") {
                    self.go(index(&payload["page"]).unwrap_or(0), None);
                }
            }
            event @ ("showAlert" | "showOk") => {
                self.to_screens(&json!({ "type": event, "context": context }));
            }
            "openUrl" => open_url(payload["url"].as_str().unwrap_or_default()),
            "logMessage" => {
                if let Some(line) = payload["message"].as_str() {
                    self.logger.debug(|| format!("[panel] {line}"));
                }
            }
            _ => {}
        }
    }

    fn set_settings(&mut self, context: &str, settings: &Value) -> bool {
        let Some(slot) = self.slot_mut(context).filter(|_| settings.is_object()) else {
            return false;
        };
        slot.settings = settings.clone(); // clone: the message is borrowed
        self.save_soon();
        true
    }

    fn set_globals(&mut self, settings: &Value) {
        if settings.is_object() {
            self.globals = settings.clone(); // clone: the message is borrowed
            self.save_soon();
        }
    }

    fn on_inspector(&mut self, context: &str, out: &Out, message: &Value) {
        let payload = &message["payload"];
        match message["event"].as_str().unwrap_or_default() {
            "setSettings" => {
                if self.set_settings(context, payload) {
                    self.tell("didReceiveSettings", context, json!({}));
                }
            }
            "getSettings" => {
                if let Some(event) = self.event("didReceiveSettings", context, json!({})) {
                    let _ = out.send(event.to_string());
                }
            }
            "setGlobalSettings" => {
                self.set_globals(payload);
                self.to_plugin(&self.globals_event(&Value::Null));
            }
            "getGlobalSettings" => {
                let _ = out.send(self.globals_event(message).to_string());
            }
            "sendToPlugin" => {
                if let Some(slot) = self.slot(context) {
                    self.to_plugin(&json!({
                        "event": "sendToPlugin", "action": slot.uuid, "context": context,
                        "payload": payload,
                    }));
                }
            }
            "openUrl" => open_url(payload["url"].as_str().unwrap_or_default()),
            _ => {}
        }
    }

    fn reply(&self, id: u64, answer: &Value) {
        if let Some(screen) = self.screens.get(&id) {
            let _ = screen.send(answer.to_string());
        }
    }

    fn on_screen(&mut self, id: u64, message: &Value) {
        let context = message["context"].as_str().unwrap_or_default();
        match message["type"].as_str().unwrap_or_default() {
            "page" => {
                if let Some(page) = index(&message["page"]) {
                    self.go(page, None);
                }
            }
            "put" => self.put(message),
            "swap" => self.swap(message),
            "language" => {
                self.language = language(message.get("value"));
                self.save_soon();
                self.show();
            }
            "export" => self.reply(id, &json!({ "type": "export", "profile": self.profile })),
            "import" | "reset" => {
                let profile = match message["text"].as_str() {
                    Some(text) => Profile::parse(text),
                    None => default_profile(&self.config.bundle).map_err(|error| error.to_string()),
                };
                let error = profile.and_then(|profile| self.replace(profile)).err();
                if let Some(error) = &error {
                    self.logger
                        .warn(format!("the panel kept its layout: {error}"));
                }
                self.reply(id, &json!({ "type": "imported", "error": error }));
            }
            // The editor asks for these to open the inspector.
            "settings" => {
                if let Some(mut event) = self.event("settings", context, json!({})) {
                    event["type"] = json!("settings");
                    self.reply(id, &event);
                }
            }
            kind => self.touched(id, kind, context, message),
        }
    }

    /// A finger on a key, a dial's button or its part of the strip.
    fn touched(&mut self, id: u64, kind: &str, context: &str, message: &Value) {
        // Letting go always counts; anything else only on the page that is showing.
        if kind == "up" {
            let held = self.held.get_mut(&id);
            if held.is_some_and(|held| held.remove(context)) {
                self.release(context);
            }
            return;
        }
        let (Some(slot), Some((layer, place, _))) = (self.slot(context), parse_context(context))
        else {
            return;
        };
        if layer != self.layer_id() {
            return;
        }
        match (kind, place) {
            ("down", Kind::Key) if !slot.is_ours() => self.open_folder(context),
            ("down", _) => {
                if self.held.entry(id).or_default().insert(context.to_owned()) {
                    let dial = place == Kind::Dial;
                    self.tell(
                        if dial { "dialDown" } else { "keyDown" },
                        context,
                        json!({}),
                    );
                }
            }
            ("rotate", Kind::Dial) => {
                let ticks = message["ticks"].as_i64().unwrap_or(0).clamp(-10, 10);
                if ticks != 0 {
                    self.tell(
                        "dialRotate",
                        context,
                        json!({ "ticks": ticks, "pressed": false }),
                    );
                }
            }
            ("tap", Kind::Dial) => {
                let at = |name: &str, most: f64| {
                    let value = message[name].as_f64().unwrap_or(0.0);
                    value.round().clamp(0.0, most) as u32
                };
                let place = [at("x", 199.0), at("y", 99.0)];
                let hold = message["hold"] == true;
                self.tell(
                    "touchTap",
                    context,
                    json!({ "tapPos": place, "hold": hold }),
                );
            }
            _ => {}
        }
    }

    fn open_folder(&mut self, context: &str) {
        let Some(slot) = self.slot(context) else {
            return;
        };
        match slot.uuid.as_str() {
            OPEN_CHILD => {
                let child = slot.settings["ProfileUUID"]
                    .as_str()
                    .map(str::to_lowercase)
                    .filter(|child| self.profile.layers.contains_key(child));
                if child.is_some() {
                    self.go(self.page, child);
                }
            }
            BACK_TO_PARENT => self.go(self.page, None),
            _ => {}
        }
    }

    /// Puts an action in a place, or empties it.
    fn put(&mut self, message: &Value) {
        let Some(kind) = message["kind"].as_str().and_then(Kind::parse) else {
            return;
        };
        let position = message["pos"].as_str().unwrap_or_default();
        if kind.coordinates(position).is_none() {
            return;
        }
        let slot = match message["uuid"].as_str() {
            Some(uuid) if !kind.accepts(uuid) => return,
            Some(uuid) => Some(Slot {
                uuid: uuid.to_owned(),
                settings: json!({ "see_through": true }),
                image: None,
            }),
            None => None,
        };
        self.place(kind, position, slot);
        self.save_soon();
        self.show();
    }

    fn swap(&mut self, message: &Value) {
        let Some(kind) = message["kind"].as_str().and_then(Kind::parse) else {
            return;
        };
        let place = |name: &str| {
            let position = message[name].as_str()?;
            kind.coordinates(position).map(|_| position)
        };
        let (Some(from), Some(to)) = (place("from"), place("to")) else {
            return;
        };
        if from == to {
            return;
        }
        let layer = self.layer_id();
        let [first, second] = [from, to].map(|at| self.slot(&context_of(layer, kind, at)).cloned());
        self.place(kind, from, second);
        self.place(kind, to, first);
        self.save_soon();
        self.show();
    }
}

fn index(value: &Value) -> Option<usize> {
    usize::try_from(value.as_u64()?).ok()
}

fn language(value: Option<&Value>) -> &'static str {
    match value.and_then(Value::as_str) {
        Some("en") => "en",
        Some("es") => "es",
        _ => "auto",
    }
}

fn device() -> Value {
    json!({
        "id": DEVICE,
        "name": "EdgeCockpit panel",
        "size": { "columns": COLUMNS, "rows": ROWS },
        "type": DEVICE_TYPE,
    })
}

fn info() -> Value {
    json!({
        "application": {
            "font": "Segoe UI", "language": "en", "platform": "windows",
            "platformVersion": "10.0", "version": "8.0.0.0",
        },
        "colors": {},
        "devicePixelRatio": 2,
        "plugin": { "uuid": PLUGIN_UUID, "version": env!("CARGO_PKG_VERSION") },
        "devices": [device()],
    })
}

/// The layout of the bundled + XL profile, which `cargo xtask generate` writes.
fn default_profile(bundle: &Path) -> std::io::Result<Profile> {
    let text = std::fs::read_to_string(bundle.join("panel").join("default.json"))?;
    Profile::parse(&text).map_err(std::io::Error::other)
}

/// Reads a saved file; a damaged one is set aside, not overwritten.
fn load<T>(file: &Path, logger: &Logger, parse: impl Fn(&str) -> Result<T, String>) -> Option<T> {
    let text = std::fs::read_to_string(file).ok()?;
    match parse(&text) {
        Ok(value) => Some(value),
        Err(error) => {
            let name = file.file_name()?.to_string_lossy();
            logger.error(format!("{name} is damaged and was set aside: {error}"));
            let aside = file.with_extension(format!("broken-{}.json", stamp()));
            let _ = std::fs::rename(file, aside);
            None
        }
    }
}

fn open_url(url: &str) {
    if url.starts_with("https://") && !url.contains(|c: char| c.is_whitespace() || c == '"') {
        let _ = std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn();
    }
}
