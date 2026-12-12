#!/usr/bin/env node
// Screenshots of the UI showcase in headless Chrome, with steps first (open a menu, type), to look
// at states a static page doesn't show. Needs the showcase served (pnpm showcase or tauri dev).
//   node scripts/showcase-shot.mjs OUT.png [--theme both] [--width 1500] [--height 1200]
//     [--js 'document.querySelector("#organisms").scrollIntoView()'] [--click "Search"] [--wait 400]
// Steps run in the order given: --js runs code in the page, --click clicks a button by its name or
// text (pointer events, like a person), --wait pauses. The shot is of the window.
import { spawn } from "node:child_process";
import { mkdtempSync } from "node:fs";
import { writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

const CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const args = process.argv.slice(2);
const out = args.shift();
const opt = { theme: "light", width: "1500", height: "1200", url: "http://localhost:1420/showcase" };
const steps = [];
while (args.length) {
	const k = args.shift().replace(/^--/, "");
	const v = args.shift();
	if (["js", "click", "wait"].includes(k)) steps.push([k, v]);
	else opt[k] = v;
}
const port = 9300 + Math.floor(Math.random() * 500);
const chrome = spawn(CHROME, [
	"--headless=new", "--disable-gpu", "--hide-scrollbars", `--remote-debugging-port=${port}`,
	`--user-data-dir=${mkdtempSync(join(tmpdir(), "showcase-"))}`, `--window-size=${opt.width},${opt.height}`, "about:blank",
], { stdio: "ignore" });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
try {
	let target;
	for (let i = 0; i < 50 && !target; i++) {
		await sleep(100);
		target = await fetch(`http://127.0.0.1:${port}/json`).then((r) => r.json()).then((l) => l.find((t) => t.type === "page")).catch(() => null);
	}
	const ws = new WebSocket(target.webSocketDebuggerUrl);
	await new Promise((r) => ws.addEventListener("open", r));
	let id = 0;
	const waiting = new Map();
	ws.addEventListener("message", (e) => {
		const m = JSON.parse(e.data);
		if (!waiting.has(m.id)) return;
		waiting.get(m.id)(m);
		waiting.delete(m.id);
	});
	const send = (method, params = {}) => new Promise((r) => { waiting.set(++id, r); ws.send(JSON.stringify({ id, method, params })); });
	const run = async (code) => {
		const r = await send("Runtime.evaluate", { expression: `(async () => { ${code} })()`, awaitPromise: true, returnByValue: true });
		if (r.result?.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description ?? "script failed");
		return r.result?.result?.value;
	};
	await send("Page.enable");
	await send("Page.navigate", { url: `${opt.url}?theme=${opt.theme}` });
	await sleep(2500);
	for (const [k, v] of steps) {
		if (k === "wait") await sleep(Number(v));
		if (k === "js") console.log(await run(v) ?? "");
		if (k === "click") {
			await run(`const name = ${JSON.stringify(v)};
				const all = [...document.querySelectorAll("button, [role=button], [role=combobox], a")];
				const b = all.find((x) => (x.getAttribute("aria-label") ?? x.textContent.trim()) === name || x.textContent.trim() === name)
					?? all.find((x) => x.textContent.trim().startsWith(name));
				if (!b) throw new Error("no button " + name);
				b.scrollIntoView({ block: "center" });
				for (const t of ["pointerdown", "mousedown", "pointerup", "mouseup"]) b.dispatchEvent(new PointerEvent(t, { bubbles: true, pointerType: "mouse", button: 0 }));
				// Menus and selects open on pointerdown; a click after it would close them again.
				if (!["menu", "listbox"].includes(b.getAttribute("aria-haspopup") ?? "") && b.dataset.slot !== "select-trigger") b.click();`);
			await sleep(400);
		}
	}
	const shot = await send("Page.captureScreenshot", { format: "png" });
	await writeFile(out, Buffer.from(shot.result.data, "base64"));
	ws.close();
} finally {
	chrome.kill();
}
