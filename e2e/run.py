#!/usr/bin/env python3
"""End-to-end run of the real app on a throwaway vault, with screenshots in light and dark.

  pnpm e2e                    build, run every flow, write the report
  pnpm e2e -- --only clients  only flows whose name contains "clients"
  pnpm e2e -- --no-build      reuse the last build
  pnpm e2e -- --keep          leave the app open at the end (to look around)
  pnpm e2e -- --front         show the window while it runs (default: behind your windows)
  pnpm e2e --vault DIR --flows FILE   a copy of another vault, other flows (e.g. a look at real data)

What it does:
1. Builds a debug app with the UI built in (in the shared cache, then copied to target/e2e-app, so
   `pnpm tauri dev` is untouched).
2. Copies fixtures/vaults/v3-sample to a temp folder and points a temp settings folder at it
   (AGENT_CONFIG_DIR): your own vaults and recent list are never seen or changed.
3. Starts the app with the driver on (AGENT_DRIVE), runs the flows in e2e/flows.py in order,
   each checking what the screen shows and what the vault files hold, and takes screenshots.
   Email goes to a local SMTP server (e2e/smtp_sink.py), passwords to a file (AGENT_SECRETS).
4. Writes e2e/out/report.html: every step's screenshot in light and dark, failures first.

Exits 1 if a flow failed. By default the app runs in the background (AGENT_BACKGROUND): no Dock
icon, its window behind yours, and it never takes focus, so you can keep working.
"""
import argparse, html, importlib.util, os, shutil, socket, subprocess, sys, tempfile, time, traceback
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "e2e" / "out"
# The app builds in the same cache as tests and the dev app, so the compiled dependencies are
# shared (a cache of its own was a second 3 GB), then is copied here, where a dev build can't
# replace it.
TARGET = ROOT / "src-tauri" / "target"
APP = TARGET / "e2e-app"
PORT = 47811
# The day the run takes as today, for the app, the duly command it runs, and the flows: schedules
# and due dates depend on it, so a run gives the same weeks and numbers on any day.
TODAY = "2026-12-12"
os.environ["AGENT_TODAY"] = TODAY
# Past 9:00, so the day's notification (#3) shows as soon as it is turned on.
os.environ["AGENT_NOW"] = TODAY + "T10:00"

sys.path.insert(0, str(ROOT / "e2e"))
import smtp_sink  # noqa: E402

spec = importlib.util.spec_from_file_location("drive", ROOT / "scripts" / "agent" / "drive.py")
drive = importlib.util.module_from_spec(spec)
spec.loader.exec_module(drive)


# A fake Google and Microsoft for accounts that sign in (#6); the app is started pointing at it.
OAUTH = smtp_sink.OAuthSink()


class Failed(Exception):
    pass


class UI:
    """What a flow gets: the running app, the vault folder, checks and screenshots."""

    def __init__(self, vault: Path):
        self.vault = vault
        self.secrets = vault.parent / "secrets.json"
        self.smtp = smtp_sink.Sink()  # emails the app sends, for flows to check
        self.imap = smtp_sink.ImapSink()  # copies the app saves to Sent
        self.oauth = OAUTH  # emails sent through a signed-in account
        self.steps = []  # (flow, step, light png, dark png)
        self.flow = ""
        self.no_shots = False

    def req(self, **r):
        os.environ["AGENT_DRIVE"] = str(PORT)
        ans = drive.send(r)
        if not ans.get("ok"):
            raise Failed(f"{list(r)[0]}: {ans.get('value')}")
        return ans.get("value")

    def js(self, body: str):
        """Runs an async JS body in the window with the driver's helpers (click, fill, pick, until…)."""
        return self.req(js=drive.PRELUDE + body)

    def text(self) -> str:
        return self.js("return text()")

    def see(self, *texts: str, timeout=5000):
        """Waits until every text is on screen."""
        import json
        want = json.dumps(list(texts))
        try:
            self.js(f"await until(() => {want}.every((t) => text().includes(t)), {timeout}); return true")
        except Failed:
            page = self.text()
            missing = [t for t in texts if t not in page]
            raise Failed(f"not on screen: {missing}\n--- screen ---\n{page[:1500]}")

    def not_see(self, *texts: str):
        page = self.text()
        there = [t for t in texts if t in page]
        if there:
            raise Failed(f"should not be on screen: {there}")

    def config(self) -> str:
        """This computer's app config (config.toml), next to the vault in the run's folder."""
        return (self.vault.parent / "config" / "config.toml").read_text()

    def file(self, rel: str) -> str:
        p = self.vault / rel
        if not p.exists():
            listing = "\n".join(str(f.relative_to(self.vault)) for f in sorted(self.vault.rglob("*")) if f.is_file())
            raise Failed(f"no file {rel} in the vault; it has:\n{listing}")
        return p.read_text()

    def no_file(self, rel: str):
        if (self.vault / rel).exists():
            raise Failed(f"{rel} should not exist")

    def check(self, cond, msg: str):
        if not cond:
            raise Failed(msg)

    def shot(self, step: str):
        """Screenshot of the window now, in light and in dark."""
        base = OUT / "shots" / f"{len(self.steps):03d}-{self.flow}-{step}".replace(" ", "-")
        pngs = []
        for theme in ("light", "dark"):
            self.req(theme=theme)
            time.sleep(0.45)  # the theme cross-fade
            path = f"{base}-{theme}.png"
            try:
                self.req(shot=path)
            except Failed:
                # macOS can't capture while the screen is locked; the checks still ran.
                if not self.no_shots:
                    print("\n  ! screenshots unavailable (screen locked?); checks go on without them", end="")
                self.no_shots = True
                path = ""
            pngs.append(path)
        self.req(theme="light")
        time.sleep(0.2)
        self.steps.append((self.flow, step, *pngs))


def build():
    subprocess.run([str(ROOT / "scripts" / "trim-cache.sh")], check=True)
    print("▸ building the app (debug, UI built in)…", flush=True)
    # Its own UI folders (svelte.config.js), so a dev window running beside it isn't reloaded.
    env = dict(os.environ, CARGO_TARGET_DIR=str(TARGET), E2E_BUILD="1")
    cargo_env = Path.home() / ".cargo" / "bin"
    env["PATH"] = f"{cargo_env}:{env['PATH']}"
    r = subprocess.run(["pnpm", "tauri", "build", "--debug", "--no-bundle",
                        "--config", '{"build": {"frontendDist": "../build-e2e"}}'], cwd=ROOT, env=env,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if r.returncode:
        print(r.stdout[-4000:])
        sys.exit("build failed")
    for name in ("Duly", "duly"):
        built = TARGET / "debug" / name
        if built.exists():
            APP.mkdir(exist_ok=True)
            shutil.copy2(built, APP / name)


def binary() -> Path:
    for name in ("Duly", "duly"):
        p = APP / name
        if p.exists():
            return p
    sys.exit(f"no app binary in {APP}; run without --no-build")


def front_app() -> str:
    """The bundle id of the app that has focus (no permissions needed)."""
    r = subprocess.run(["lsappinfo", "info", "-only", "bundleid", "front"], capture_output=True, text=True)
    return r.stdout.split("=")[-1].strip().strip('"') if "=" in r.stdout else ""


def start(tmp: Path, background: bool, source: Path | None = None) -> subprocess.Popen:
    vault = tmp / "vault"
    # A copy, always: the original (the fixture, or --vault) is never touched. Its trash stays out.
    shutil.copytree(source or ROOT / "fixtures" / "vaults" / "v3-sample", vault,
                    ignore=shutil.ignore_patterns("trash"))
    (vault / "README.md").unlink(missing_ok=True)
    config = tmp / "config"
    config.mkdir()
    (config / "config.toml").write_text(f'current_vault = "{vault}"\n')
    # Passwords go to a file here, never the real keychain.
    env = dict(os.environ, AGENT_DRIVE=str(PORT), AGENT_CONFIG_DIR=str(config),
               AGENT_SECRETS=str(tmp / "secrets.json"),
               AGENT_OAUTH=OAUTH.base,
               # Agents' settings files and the `duly` command go here, never the real home.
               AGENT_HOME=str(tmp / "home"))
    if background:
        env["AGENT_BACKGROUND"] = "1"
    log = open(tmp / "app.log", "w")
    app = subprocess.Popen([str(binary())], env=env, stdout=log, stderr=subprocess.STDOUT)
    end = time.time() + 30
    while time.time() < end:
        if app.poll() is not None:
            sys.exit(f"the app exited at start; log: {tmp / 'app.log'}")
        try:
            socket.create_connection(("127.0.0.1", PORT), timeout=0.5).close()
            break
        except OSError:
            time.sleep(0.2)
    else:
        app.kill()
        sys.exit(f"the driver didn't answer on {PORT}; log: {tmp / 'app.log'}")
    return app


def report(ui: UI, results):
    rows = []
    failed = [r for r in results if r[1]]
    for name, err in failed + [r for r in results if not r[1]]:
        shots = "".join(
            f'<figure><figcaption>{html.escape(step)}</figcaption><div class="pair">'
            + "".join(f'<img src="{os.path.relpath(p, OUT)}">' if p else "<p>No screenshot (screen locked)</p>" for p in (l, d))
            + "</div></figure>"
            for flow, step, l, d in ui.steps if flow == name)
        status = f'<pre class="err">{html.escape(err)}</pre>' if err else '<p class="ok">passed</p>'
        rows.append(f"<section><h2>{html.escape(name)}</h2>{status}{shots}</section>")
    page = f"""<!doctype html><meta charset="utf-8"><title>End-to-end run</title>
<style>
body{{font:14px -apple-system,sans-serif;margin:24px;background:#f4f4f5;color:#18181b}}
h1{{font-size:20px}} h2{{font-size:16px;margin:0 0 8px}}
section{{background:#fff;border-radius:12px;padding:16px;margin:0 0 16px}}
.ok{{color:#15803d;margin:0 0 8px}} .err{{color:#b91c1c;white-space:pre-wrap;background:#fef2f2;padding:8px;border-radius:8px}}
figure{{margin:12px 0}} figcaption{{color:#52525b;margin:0 0 4px}}
.pair{{display:grid;grid-template-columns:1fr 1fr;gap:8px}} img{{width:100%;border-radius:8px;border:1px solid #e4e4e7}}
</style>
<h1>End-to-end run · {len(results) - len(failed)} of {len(results)} flows passed · {time.strftime('%Y-%m-%d %H:%M')}</h1>
{''.join(rows)}"""
    (OUT / "report.html").write_text(page)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", default="")
    ap.add_argument("--no-build", action="store_true")
    ap.add_argument("--keep", action="store_true")
    ap.add_argument("--front", action="store_true")
    ap.add_argument("--vault", type=Path, help="run on a copy of this vault instead of the sample")
    ap.add_argument("--flows", type=Path, help="a flows file to run instead of e2e/flows.py")
    args = ap.parse_args()

    if not args.no_build:
        build()
    shutil.rmtree(OUT, ignore_errors=True)
    (OUT / "shots").mkdir(parents=True)
    tmp = Path(tempfile.mkdtemp(prefix="app-e2e-"))
    sys.path.insert(0, str(ROOT / "e2e"))
    import flows
    if args.flows:
        own = importlib.util.spec_from_file_location("own_flows", args.flows)
        flows = importlib.util.module_from_spec(own)
        own.loader.exec_module(flows)

    was_front = front_app()
    app = start(tmp, background=not args.front, source=args.vault)
    ui = UI(tmp / "vault")
    results = []
    try:
        ui.req(front=True)
        ui.js("await until(() => document.querySelector('nav[aria-label=Sections]'), 15000); return true")
        # A page WebKit thinks is hidden pauses animations: menus never close, themes never finish.
        state = ui.js("return document.visibilityState")
        if state != "visible":
            raise SystemExit(f"the page is {state}: animations would stall; try --front")
        # The app remembers a collapsed sidebar (a run stopped midway may leave one): start expanded.
        ui.js("""if ([...document.querySelectorAll("button")].some((b) => b.getAttribute("aria-label") === "Expand sidebar")) {
            await click("Expand sidebar"); await wait(400);
        } return true""")
        for name, fn in flows.FLOWS:
            if args.only not in name:
                continue
            ui.flow = name
            print(f"▸ {name} ", end="", flush=True)
            try:
                ui.req(front=True)
                fn(ui)
                results.append((name, ""))
                print("✓")
            except Exception as e:  # noqa: BLE001 — a flow's failure is reported, the run goes on
                err = str(e) if isinstance(e, Failed) else traceback.format_exc()
                results.append((name, err))
                print("✗\n  " + err.replace("\n", "\n  "))
                try:
                    ui.shot("failure")
                except Exception:  # noqa: BLE001
                    pass
    finally:
        report(ui, results)
        if args.keep:
            print(f"app left open; vault: {tmp / 'vault'}")
        else:
            app.terminate()
            try:
                app.wait(10)
            except subprocess.TimeoutExpired:
                app.kill()
            shutil.rmtree(tmp, ignore_errors=True)
    if not args.front and front_app() != was_front:
        print(f"! focus moved from {was_front} to {front_app()} during the run")
    failed = sum(1 for _, e in results if e)
    print(f"{'✗' if failed else '✓'} {len(results) - failed}/{len(results)} flows passed · report: {OUT / 'report.html'}")
    sys.exit(1 if failed or not results else 0)


if __name__ == "__main__":
    main()
