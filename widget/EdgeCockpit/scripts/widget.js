"use strict";
// Shows the panel that the EdgeCockpit plugin serves on this PC, and says so when it is not there.
const PANEL = "http://localhost:2950/";
let started = false, up = false, fails = 0;
const language = () => (typeof iCUE !== "undefined" && iCUE && iCUE.iCUELanguage) || navigator.language || "en";
const say = (en, es) => (/^es/i.test(language()) ? es : en);
const $ = (id) => document.getElementById(id);

// --- Looks: each iCUE setting is a global variable with its name ---
let media = null, mediaPath = "";
function paintMedia(m) {
	let path = (m && m.pathToAsset) || "";
	try {
		path = decodeURIComponent(path);
	} catch {} // a lone % in the file name
	if (path !== mediaPath) {
		mediaPath = path;
		$("media").replaceChildren();
		media = null;
		if (path) {
			media = document.createElement(/\.(webm|mp4|mkv)$/i.test(path) ? "video" : "img");
			if (media.tagName === "VIDEO") Object.assign(media, { muted: true, loop: true, autoplay: true, playsInline: true });
			media.src = path.replace(/%/g, "%25").replace(/#/g, "%23");
			$("media").append(media);
		}
	}
	if (!media) return;
	// iCUE gives position and scale for a base canvas; this fits them to the real size of the widget.
	const fit = Math.min(innerWidth / (m.baseWidth || innerWidth), innerHeight / (m.baseHeight || innerHeight));
	media.style.transform = `translate(${(m.positionX || 0) * fit}px, ${(m.positionY || 0) * fit}px) scale(${(m.scale ?? 1) * fit}) translate(50%, 50%) rotate(${m.angle || 0}deg) translate(-50%, -50%)`;
}
function paint() {
	$("backdrop").style.backgroundColor = typeof backgroundColor === "string" ? backgroundColor : "#000000";
	$("backdrop").style.opacity = (typeof backgroundOpacity === "undefined" ? 0 : Number(backgroundOpacity)) / 100;
	paintMedia(typeof backgroundMedia === "undefined" ? null : backgroundMedia);
	if (!$("panel").src) return;
	$("panel").contentWindow.postMessage({
		type: "theme",
		language: language(),
		position: typeof dialPosition === "undefined" ? "auto" : dialPosition,
		arrange: typeof arrange === "undefined" ? false : arrange,
		keyColor: typeof keyColor === "undefined" ? "" : keyColor,
		keyOpacity: typeof keyOpacity === "undefined" ? 70 : keyOpacity,
		borders: typeof showBorders === "undefined" ? true : showBorders,
		borderColor: typeof borderColor === "undefined" ? "" : borderColor,
		arrowColor: typeof arrowColor === "undefined" ? "" : arrowColor,
	}, PANEL);
}
$("panel").addEventListener("load", paint);
addEventListener("resize", paint);

async function alive() {
	const ctl = new AbortController();
	const timer = setTimeout(() => ctl.abort(), 2500);
	try {
		await fetch("http://localhost:2950/icon.svg", { mode: "no-cors", cache: "no-store", signal: ctl.signal });
		return true;
	} catch {
		return false;
	} finally {
		clearTimeout(timer);
	}
}
function show(next, text) {
	up = next;
	$("panel").hidden = !next;
	$("notice").hidden = next;
	$("message").textContent = text || "";
}
async function check() {
	if (await alive()) {
		fails = 0;
		if (!up) {
			$("panel").src = PANEL;
			show(true);
		}
	} else {
		fails += 1;
		if (!up || fails >= 2) show(false, say("Open the Stream Deck app with the EdgeCockpit plugin on this PC", "Abre la app Stream Deck con el plugin EdgeCockpit en este PC"));
	}
	setTimeout(check, up ? 5000 : 3000);
}
function init() {
	if (started) return;
	started = true;
	paint();
	// The preview shows everything, but a click there must not press a key.
	if (typeof iCUE !== "undefined" && iCUE && iCUE.isPreview === true) $("panel").style.pointerEvents = "none";
	show(false, say("Looking for EdgeCockpit on this PC", "Buscando EdgeCockpit en este PC"));
	check();
}
// iCUE declares icueEvents with let, so it has to be assigned by name.
const events = { onICUEInitialized: init, onDataUpdated: paint };
try {
	icueEvents = events;
} catch {
	window.icueEvents = events;
}
if (typeof iCUE_initialized !== "undefined" && iCUE_initialized) init();
setTimeout(init, 2000);
