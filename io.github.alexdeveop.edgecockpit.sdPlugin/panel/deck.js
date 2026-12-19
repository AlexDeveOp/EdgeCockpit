"use strict";
// The panel on the Xeneon Edge and, with ?edit, its editor on the PC.
const COLS = 9, ROWS = 4, DIALS = 6, P = "io.github.alexdeveop.edgecockpit.";
const EDIT = /[?&]edit/.test(location.search);
const TEXT = {
  en: {
    title: "EdgeCockpit panel", pick: "Pick a key or a dial", dial: "Dial", key: "Key", column: "column", row: "row", action: "Action", empty: "— empty —", folder: "Folder", clear: "Clear",
    help: "Click a key or a dial to change it. Drag one onto another to swap them. Changes are saved and show on the Xeneon Edge at once.",
    reset: "Restore the default", resetAsk: "Go back to the default layout? The current one is kept as a copy.", import: "Import", export: "Export", badFile: "That file can't be used: ", language: "Language", auto: "Automatic",
    left: "Turn left", push: "Press the dial", right: "Turn right", inspector: "Action settings",
    offline: "No connection with EdgeCockpit. Open the Stream Deck app on this PC.", starting: "Starting…", moving: "Drag a screen or a key onto another to swap them. When you finish, turn off Move by touch in iCUE.",
  },
  es: {
    title: "Panel de EdgeCockpit", pick: "Elige una tecla o un dial", dial: "Dial", key: "Tecla", column: "columna", row: "fila", action: "Acción", empty: "— vacío —", folder: "Carpeta", clear: "Vaciar",
    help: "Haz clic en una tecla o en un dial para cambiarlo. Arrastra uno sobre otro para intercambiarlos. Los cambios se guardan solos y se ven al momento en la Xeneon Edge.",
    reset: "Volver al original", resetAsk: "¿Volver a la distribución original? Se guarda una copia de la actual.", import: "Importar", export: "Exportar", badFile: "Ese fichero no sirve: ", language: "Idioma", auto: "Automático",
    left: "Girar a la izquierda", push: "Pulsar el dial", right: "Girar a la derecha", inspector: "Ajustes de la acción",
    offline: "Sin conexión con EdgeCockpit. Abre la app Stream Deck en este PC.", starting: "Arrancando…", moving: "Arrastra una pantalla o una tecla sobre otra para cambiarlas. Al acabar, apaga «Mover con el dedo» en iCUE.",
  },
};
// Each action: English, Spanish.
const ACTIONS = {
  k: { trigger: ["Game action", "Acción del juego"], "state-toggle": ["State toggle", "Interruptor con estado"], gauge: ["Gauge", "Indicador"], annunciator: ["Annunciator", "Testigo de aviso"], boost: ["Boost", "Boost"], "master-mode": ["Master mode", "Modo maestro"], "operator-mode": ["Operator mode", "Modo de operador"], "quantum-drive": ["Quantum drive", "Motor cuántico"], navigation: ["Navigation", "Navegación"], mission: ["Mission", "Misión"], "flight-instrument": ["Flight instrument", "Instrumento de vuelo"], pilot: ["Pilot", "Piloto"], "ship-status": ["Ship status", "Estado de la nave"], "page-nav": ["Change page", "Cambiar de página"], status: ["Game (connection)", "Juego (conexión)"] },
  d: { "encoder-instruments": ["Flight instruments", "Instrumentos de vuelo"], "encoder-ship": ["Ship", "Nave"], "encoder-navigation": ["Navigation", "Navegación"], "encoder-mission": ["Mission", "Misión"], "encoder-pilot": ["Pilot", "Piloto"], "encoder-master-mode": ["Master mode", "Modo maestro"], "encoder-game": ["Game", "Juego"] },
};
const PAGES_ES = { Flight: "Piloto", Ship: "Nave", "Ship Weapons": "Armas", "Ship IFCS": "IFCS", "On Foot": "A pie", Social: "Social", Mining: "Minería", Salvage: "Salvage", Scanning: "Escáner" };
let lang = "en", outer = ""; // `outer`: the language of iCUE, when the widget holds this page
const t = (name) => TEXT[lang][name];
const $ = (id) => document.getElementById(id);
const cells = new Map(); // "k|column,row" or "d|n" -> { box, img }
let ws = null, view = null, selected = null, dragging = null;
let shown = null; // the settings open in the editor: context and action

document.body.classList.toggle("edit", EDIT);
const send = (o) => ws?.readyState === 1 && ws.send(JSON.stringify(o));
const ctx = (id) => view?.slots[id]?.context;

function cell(id, cls) {
  const box = document.createElement("div");
  box.className = `${cls} empty`;
  box.dataset.id = id;
  const img = new Image();
  img.hidden = true;
  img.alt = "";
  box.append(img);
  cells.set(id, { box, img });
  if (EDIT) editable(id, box);
  return box;
}

// Press and release always come in pairs, even if the finger slides off the key.
function hold(el, down, up) {
  let active = null;
  el.addEventListener("pointerdown", (e) => {
    if (active !== null || e.button > 0) return;
    active = e.pointerId;
    el.setPointerCapture(e.pointerId);
    el.classList.add("down");
    down(e);
  });
  const end = (e) => {
    if (e.pointerId !== active) return;
    active = null;
    el.classList.remove("down");
    up(e);
  };
  el.addEventListener("pointerup", end);
  el.addEventListener("pointercancel", end);
}
function press(el, id) {
  let context;
  hold(el, () => {
    context = ctx(id);
    if (context) send({ type: "down", context });
  }, () => context && send({ type: "up", context }));
}

// On the strip: sliding turns the dial, a tap taps and holding is the long touch.
function strip(el, id, turn) {
  let x0, moved, t0;
  hold(el, (e) => {
    x0 = e.clientX;
    moved = false;
    t0 = performance.now();
  }, (e) => {
    if (moved || e.type === "pointercancel" || !ctx(id)) return;
    const r = el.getBoundingClientRect();
    send({ type: "tap", context: ctx(id), x: ((e.clientX - r.left) / r.width) * 200, y: ((e.clientY - r.top) / r.height) * 100, hold: performance.now() - t0 > 500 });
  });
  el.addEventListener("pointermove", (e) => {
    if (!el.classList.contains("down")) return;
    const ticks = Math.trunc((e.clientX - x0) / 45);
    if (!ticks) return;
    moved = true;
    x0 += ticks * 45;
    turn(ticks);
  });
}

for (let r = 0; r < ROWS; r++) {
  for (let c = 0; c < COLS; c++) {
    const id = `k|${c},${r}`;
    const box = cell(id, "key");
    if (!EDIT) press(box, id);
    $("keys").append(box);
  }
}
for (let n = 0; n < DIALS; n++) {
  const id = `d|${n}`;
  const dial = document.createElement("div");
  const screen = cell(id, "screen");
  const knob = document.createElement("div");
  dial.className = "dial off";
  knob.className = "knob";
  const turn = (ticks) => ctx(id) && send({ type: "rotate", context: ctx(id), ticks });
  for (const [text, label, ticks] of [["\u2039", "left", -1], ["\u25CF", "push", 0], ["\u203A", "right", 1]]) {
    const b = document.createElement("button");
    b.textContent = text;
    b.dataset.label = label;
    if (ticks) {
      let timer;
      hold(b, () => {
        turn(ticks);
        timer = setInterval(turn, 220, ticks);
      }, () => clearInterval(timer));
    } else press(b, id);
    knob.append(b);
  }
  if (!EDIT) strip(screen, id, turn);
  dial.append(screen, knob);
  $("dials").append(dial);
}

function setImage(id, src) {
  const { img } = cells.get(id);
  img.hidden = !src;
  if (!src) return img.removeAttribute("src");
  if (src.startsWith("data:")) img.src = src;
  else img.src = src.trimStart().startsWith("<svg") ? `data:image/svg+xml,${encodeURIComponent(src)}` : `/plugin/${src}`;
}
function notice() {
  const text = ws?.readyState !== 1 ? t("offline") : view && !view.connected ? t("starting") : arranging ? t("moving") : "";
  $("notice").textContent = text;
  $("notice").hidden = !text;
}
function translate() {
  const chosen = view && view.language !== "auto" ? view.language : outer || navigator.language;
  lang = /^es/i.test(chosen) ? "es" : "en";
  document.documentElement.lang = lang;
  document.title = t("title");
  for (const el of document.querySelectorAll("[data-text]")) el.textContent = t(el.dataset.text);
  for (const el of document.querySelectorAll("[data-label]")) el.setAttribute("aria-label", t(el.dataset.label));
  if (view) $("language").value = view.language;
}
function render() {
  translate();
  for (const [id, { box }] of cells) {
    const slot = view.slots[id];
    box.classList.toggle("empty", !slot);
    if (id[0] === "d") box.parentElement.classList.toggle("off", !slot);
    setImage(id, slot?.image);
  }
  if (EDIT) renderEditor();
  notice();
}

// Tries every arrangement and keeps the one with the largest keys and screens.
let position = "auto"; // "side": screens beside the keys; "bottom": below them
function layout() {
  const d = $("deck");
  const W = d.clientWidth - 16, H = d.clientHeight - 16;
  const gap = Math.max(5, Math.round(H * 0.014)), split = 24;
  const side = !EDIT && (position === "side" || (position !== "bottom" && W / H >= 3));
  const dcols = side ? 2 : 6, drows = DIALS / dcols;
  let best = null;
  for (const kcols of side || EDIT ? [COLS] : [COLS, COLS * 2]) { // 18 columns: rows 3 and 4 move to the right of 1 and 2
    const krows = (COLS * ROWS) / kcols;
    for (const beside of EDIT ? [false] : [false, true]) { // the dial buttons: below their screen or beside it
      const ctrl = Math.max(beside ? 36 : 26, Math.round(H * (beside ? 0.08 : 0.065)));
      for (let key = 30; key <= (H - (krows - 1) * gap) / krows; key++) {
        const kw = kcols * key + (kcols - 1) * gap, kh = krows * key + (krows - 1) * gap;
        if (kw > W) break;
        const w = ((side ? W - kw - split : W) - (dcols - 1) * gap) / dcols - (beside ? ctrl + 4 : 0);
        const h = ((side ? H : H - kh - 2 * gap) - (drows - 1) * gap) / drows - (beside ? 0 : ctrl + 4);
        const dw = Math.floor(Math.min(w, h * 2));
        const score = key ** 1.2 * dw;
        if (dw > 0 && (!best || score > best.score)) best = { score, key, dw, ctrl, kcols, beside };
      }
    }
  }
  if (!best) return;
  d.classList.toggle("stack", !side);
  d.classList.toggle("beside", best.beside);
  const px = { "--gap": gap, "--split": side ? split : gap * 2, "--key": best.key, "--dw": best.dw, "--ctrl": best.ctrl };
  for (const [k, v] of Object.entries(px)) d.style.setProperty(k, `${v}px`);
  d.style.setProperty("--dcols", dcols);
  d.style.setProperty("--kcols", best.kcols);
  // 18 columns change where a key shows, not its position in the layout.
  for (const [id, { box }] of cells) {
    if (id[0] !== "k") continue;
    const [c, r] = id.slice(2).split(",").map(Number);
    const wide = best.kcols > COLS && r >= 2;
    box.style.gridArea = `${(wide ? r - 2 : r) + 1} / ${(wide ? c + COLS : c) + 1}`;
  }
}
addEventListener("resize", layout);
addEventListener("contextmenu", (e) => EDIT || e.preventDefault());
layout();

function connect() {
  ws = new WebSocket(`ws://${location.host}/deck`);
  ws.onmessage = (e) => {
    const m = JSON.parse(e.data);
    if (m.type === "view") {
      view = m;
      return render();
    }
    if (m.type === "settings") return openSettings(m);
    if (m.type === "export") return download(m.profile);
    if (m.type === "imported") return m.error && alert(t("badFile") + m.error);
    const id = view && Object.keys(view.slots).find((k) => view.slots[k].context === m.context);
    if (!id) return;
    if (m.type === "image") {
      view.slots[id].image = m.image;
      return setImage(id, m.image);
    }
    const { box } = cells.get(id);
    const cls = m.type === "showOk" ? "ok" : "alert";
    box.classList.add(cls);
    setTimeout(() => box.classList.remove(cls), 900);
  };
  ws.onopen = notice;
  ws.onclose = () => {
    notice();
    setTimeout(connect, 1500);
  };
}

// --- Move by touch: dragging swaps, and nothing goes to the game ---
let arranging = false, move = null;
const NAV = [".page-nav", ".openchild", ".backtoparent"]; // a tap still changes the page, to arrange them all
function endMove() {
  if (!move) return;
  move.box.classList.remove("moving");
  move.box.style.transform = "";
  move.over?.classList.remove("drop");
  move = null;
}
const stop = (e) => {
  if (!arranging) return false;
  e.stopPropagation();
  e.preventDefault();
  return true;
};
document.addEventListener("pointerdown", (e) => {
  if (!stop(e) || move) return;
  const box = e.target.closest(".key, .screen") || e.target.closest(".dial")?.firstChild;
  const id = box?.dataset.id;
  if (!ctx(id)) return;
  move = { id, box, context: ctx(id), pointer: e.pointerId, x: e.clientX, y: e.clientY, far: false, over: null };
  box.classList.add("moving");
}, true);
document.addEventListener("pointermove", (e) => {
  if (!stop(e) || e.pointerId !== move?.pointer) return;
  const dx = e.clientX - move.x, dy = e.clientY - move.y;
  move.far ||= Math.hypot(dx, dy) > 12;
  if (!move.far) return;
  move.box.style.transform = `translate(${dx}px, ${dy}px)`;
  const under = document.elementsFromPoint(e.clientX, e.clientY).map((el) => el.closest(".key") || el.closest(".dial")?.firstChild).find((el) => el && el !== move.box);
  const over = under?.dataset.id[0] === move.id[0] ? under : null;
  if (over === move.over) return;
  move.over?.classList.remove("drop");
  over?.classList.add("drop");
  move.over = over;
}, true);
for (const type of ["pointerup", "pointercancel"]) {
  document.addEventListener(type, (e) => {
    if (!stop(e) || e.pointerId !== move?.pointer) return;
    const { id, context, far, over } = move;
    endMove();
    if (type === "pointercancel" || ctx(id) !== context) return; // the page changed meanwhile
    if (over) send({ type: "swap", kind: id[0], from: id.slice(2), to: over.dataset.id.slice(2) });
    else if (!far && NAV.some((s) => view.slots[id].uuid.endsWith(s))) for (const t of ["down", "up"]) send({ type: t, context });
  }, true);
}

// --- Looks: sent by the iCUE widget that holds this page ---
function theme(o) {
  const pct = (v) => Math.max(0, Math.min(100, Number(v) || 0));
  const color = (v, def) => (/^#[0-9a-f]{6}$/i.test(v) ? v : def);
  const mix = (c, p) => `color-mix(in srgb, ${c} ${p}%, transparent)`;
  const key = color(o.keyColor, "#1b1f25"), line = color(o.borderColor, "#2d343d"), solid = pct(o.keyOpacity);
  const vars = {
    "--key-bg": mix(key, solid),
    "--knob-bg": mix(key, solid),
    "--empty-bg": mix(key, solid / 2),
    "--line": o.borders === false ? "transparent" : line,
    "--knob-line": o.borders === false ? "transparent" : line,
    "--line-empty": o.borders === false ? "transparent" : mix(line, 40),
    "--knob-text": color(o.arrowColor, "#8fb3d9"),
  };
  position = o.position;
  arranging = o.arrange === true;
  outer = String(o.language || "");
  translate();
  document.body.classList.toggle("arranging", arranging);
  if (!arranging) endMove();
  layout();
  notice();
  for (const [k, v] of Object.entries(vars)) document.documentElement.style.setProperty(k, v);
  document.body.classList.add("themed");
}
addEventListener("message", (e) => {
  if (window !== parent && e.source === parent && e.data?.type === "theme") theme(e.data);
});

// --- Editor ---
function editable(id, box) {
  box.draggable = true;
  box.addEventListener("click", () => {
    selected = id;
    renderEditor();
  });
  box.addEventListener("dragstart", (e) => {
    dragging = id;
    e.dataTransfer.setData("text/plain", id);
  });
  box.addEventListener("dragover", (e) => {
    if (dragging?.[0] !== id[0]) return;
    e.preventDefault();
    box.classList.add("drop");
  });
  box.addEventListener("dragleave", () => box.classList.remove("drop"));
  box.addEventListener("drop", (e) => {
    e.preventDefault();
    box.classList.remove("drop");
    if (dragging?.[0] === id[0] && dragging !== id) {
      selected = id;
      closeSettings();
      send({ type: "swap", kind: id[0], from: dragging.slice(2), to: id.slice(2) });
    }
    dragging = null;
  });
}
function closeSettings() {
  shown = null;
  $("pi").hidden = true;
  $("pi").onload = null;
  $("pi").src = "about:blank";
}
function renderEditor() {
  $("tabs").replaceChildren(...view.pages.map((name, i) => {
    const b = document.createElement("button");
    b.textContent = (lang === "es" && PAGES_ES[name]) || name;
    b.classList.toggle("on", i === view.page);
    b.onclick = () => {
      selected = null;
      send({ type: "page", page: i });
    };
    return b;
  }));
  for (const [id, { box }] of cells) box.classList.toggle("sel", id === selected);
  const kind = selected?.[0];
  const slot = selected && view.slots[selected];
  const short = slot?.uuid.startsWith(P) ? slot.uuid.slice(P.length) : "";
  $("title").textContent = !selected ? t("pick") : kind === "d" ? `${t("dial")} ${+selected[2] + 1}` : `${t("key")}: ${t("column")} ${+selected[2] + 1}, ${t("row")} ${+selected[4] + 1}`;
  $("action").hidden = !selected;
  $("clear").hidden = !slot;
  if (selected) {
    const options = [new Option(t(slot && !short ? "folder" : "empty"), "")];
    for (const [k, v] of Object.entries(ACTIONS[kind])) options.push(new Option(v[lang === "es" ? 1 : 0], k));
    $("action").replaceChildren(...options);
    $("action").value = short;
  }
  const want = short && view.connected ? `${slot.context} ${short}` : null;
  if (want === shown) return;
  closeSettings();
  shown = want;
  if (want) send({ type: "settings", context: slot.context });
}
function openSettings(m) {
  if (shown !== `${m.context} ${m.action.slice(P.length)}`) return;
  const pi = $("pi");
  const info = { application: { language: "en", platform: "windows", version: "8.0.0.0" }, plugin: { uuid: P.slice(0, -1), version: "1.0.0" }, devicePixelRatio: 1, colors: {}, devices: [{ id: m.device, name: "EdgeCockpit panel", size: { columns: COLS, rows: ROWS }, type: 13 }] };
  pi.hidden = false;
  pi.onload = () => pi.contentWindow.connectElgatoStreamDeckSocket(Number(location.port), `pi:${m.context}`, "registerPropertyInspector", JSON.stringify(info), JSON.stringify({ action: m.action, context: m.context, device: m.device, payload: m.payload }));
  pi.src = `/plugin/propertyinspector/pi.html?${Date.now()}`;
}
function put(short) {
  closeSettings();
  send({ type: "put", kind: selected[0], pos: selected.slice(2), uuid: short ? P + short : null });
}
$("action").onchange = (e) => put(e.target.value);
$("clear").onclick = () => put("");
$("reset").onclick = () => {
  if (!confirm(t("resetAsk"))) return;
  selected = null;
  closeSettings();
  send({ type: "reset" });
};

$("language").onchange = (e) => send({ type: "language", value: e.target.value });
$("export").onclick = () => send({ type: "export" });
function download(profile) {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(new Blob([JSON.stringify(profile)], { type: "application/json" }));
  a.download = "edgecockpit-panel.json";
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 10000);
}
$("import").onclick = () => $("file").click();
$("file").onchange = async (e) => {
  const file = e.target.files[0];
  e.target.value = ""; // so that the same file can be picked again
  if (!file) return;
  selected = null;
  closeSettings();
  send({ type: "import", text: await file.text() });
};

translate();
connect();
