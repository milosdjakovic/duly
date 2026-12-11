#!/usr/bin/env python3
"""Drive the running dev app (src-tauri/src/drive.rs). Start the app with AGENT_DRIVE=47801.

  drive.py js 'return text()'          run JS in the window (helpers below are in scope)
  drive.py shot /tmp/x.png             screenshot of the app's window only
  drive.py theme dark|light|system     switch the appearance

Helpers, all found by what a user sees (label, button name, text):
  text()                    visible text of the page
  button(name)              a button by its accessible name or text
  click(name)               clicks it (pointer events too, for menus)
  field(label)              an input, textarea or picker by its label / aria-label
  fill(label, value)        types into it (input events)
  press(key, opts, target)  keydown on target (default: the focused element), e.g. press("s", {metaKey: true})
  pick(label, option)       opens a select/combobox and chooses an option by its text
  wait(ms)                  sleeps
  until(fn, ms)             waits until fn() is truthy (default 5 s), returns its value
"""
import json, os, socket, sys

PRELUDE = r"""
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const text = () => document.body.innerText;
const until = async (fn, ms = 5000) => {
  const end = Date.now() + ms;
  for (;;) {
    let v; try { v = await fn(); } catch { v = undefined; }
    if (v) return v;
    if (Date.now() > end) throw new Error("timed out waiting for " + fn);
    await wait(50);
  }
};
const nameOf = (el) => (el.getAttribute("aria-label") || el.textContent || "").trim();
const button = (name) => {
  const all = [...document.querySelectorAll('button, [role="button"], [role="option"], summary, a')];
  return all.find((b) => nameOf(b) === name) || all.find((b) => nameOf(b).includes(name))
    || (() => { throw new Error("no button " + name); })();
};
const click = async (name) => {
  const el = typeof name === "string" ? button(name) : name;
  if (el.dataset.slot === "select-trigger") {
    // Bits UI opens a select on pointerdown; a click after it would close it again.
    el.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, pointerType: "mouse", button: 0 }));
    await wait(150);
    return;
  }
  for (const t of ["pointerdown", "mousedown", "pointerup", "mouseup"])
    el.dispatchEvent(new PointerEvent(t, { bubbles: true, pointerType: "mouse", button: 0 }));
  el.click();
  await wait(150);
};
// Picks an item from a ⋮ menu: `menu("More for Example Ltd", "New invoice")`.
const menu = async (trigger, item) => {
  const el = button(trigger);
  el.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, pointerType: "mouse", button: 0 }));
  el.dispatchEvent(new PointerEvent("pointerup", { bubbles: true, pointerType: "mouse", button: 0 }));
  const hit = await until(() =>
    [...document.querySelectorAll("[role=menuitem]")].find((m) => m.textContent.trim() === item));
  hit.click();
  await wait(150);
};
const field = (label) => {
  const byAria = document.querySelector(`[aria-label="${label}"]`);
  if (byAria) return byAria;
  const l = [...document.querySelectorAll("label")].find((l) => l.textContent.trim() === label);
  const el = l && (l.htmlFor ? document.getElementById(l.htmlFor) : l.querySelector("input,textarea,button"));
  if (!el) throw new Error("no field " + label);
  return el;
};
const fill = async (label, value) => {
  const el = typeof label === "string" ? field(label) : label;
  el.focus();
  const proto = el.tagName === "TEXTAREA" ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
  Object.getOwnPropertyDescriptor(proto, "value").set.call(el, value);
  el.dispatchEvent(new Event("input", { bubbles: true }));
  await wait(80);
};
// Types at the caret a key at a time, as a person would: keydown, then the character, then input.
const type = async (label, value) => {
  const el = typeof label === "string" ? field(label) : label;
  el.focus();
  const proto = el.tagName === "TEXTAREA" ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
  const set = Object.getOwnPropertyDescriptor(proto, "value").set;
  for (const ch of value) {
    el.dispatchEvent(new KeyboardEvent("keydown", { key: ch, bubbles: true, cancelable: true }));
    const at = el.selectionStart ?? el.value.length;
    set.call(el, el.value.slice(0, at) + ch + el.value.slice(el.selectionEnd ?? at));
    el.setSelectionRange(at + 1, at + 1);
    el.dispatchEvent(new Event("input", { bubbles: true }));
    await wait(40);
  }
  await wait(120);
};
const press = async (key, opts = {}, target) => {
  (target || document.activeElement || document.body).dispatchEvent(
    new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...opts }));
  await wait(150);
};
const pick = async (label, option) => {
  await click(field(label));
  await wait(200);
  const search = document.querySelector('[data-slot="command-input"]');
  if (search) await fill(search, option);
  const opts = [...document.querySelectorAll('[role="option"], [data-slot="command-item"]')];
  const name = (o) => o.textContent.trim();
  const hit = opts.find((o) => name(o) === option) || opts.find((o) => name(o).startsWith(option));
  if (!hit) throw new Error("no option " + option + " in " + opts.map(name).join(", "));
  await click(hit);
  await wait(150);
};
"""

def send(req):
    port = int(os.environ.get("AGENT_DRIVE", "47801"))
    with socket.create_connection(("127.0.0.1", port), timeout=40) as s:
        s.sendall((json.dumps(req) + "\n").encode())
        data = b""
        while not data.endswith(b"\n"):
            chunk = s.recv(65536)
            if not chunk:
                break
            data += chunk
    return json.loads(data)

def main():
    kind, arg = sys.argv[1], (sys.argv[2] if len(sys.argv) > 2 else sys.stdin.read())
    req = {"js": PRELUDE + arg} if kind == "js" else {kind: arg}
    r = send(req)
    v = r.get("value")
    print(v if isinstance(v, str) else json.dumps(v, indent=1, ensure_ascii=False))
    sys.exit(0 if r.get("ok") else 1)

if __name__ == "__main__":
    main()
