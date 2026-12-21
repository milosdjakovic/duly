"""The flows of the end-to-end run (e2e/run.py), in order: they share one vault, so later flows
see what earlier ones made. Each flow is a user doing one thing, checked on screen and in the
vault's files, with screenshots of the steps worth looking at.

Add a flow for every feature a user can see. Names are short and lower-case; `--only` matches them.
JS helpers (click, fill, pick, field, button, text, until, wait): scripts/agent/drive.py.
"""
import datetime
import os
import re
import time
import json
from pathlib import Path

# The run's today (e2e/run.py pins it for the app too).
TODAY = datetime.date.fromisoformat(os.environ.get("AGENT_TODAY", datetime.date.today().isoformat()))

FLOWS = []


def flow(fn):
    FLOWS.append((fn.__name__.replace("_", " "), fn))
    return fn


def go(ui, section):
    ui.js(f"await click({json.dumps(section)}); return true")
    ui.js(f"await until(() => document.querySelector('h1')?.textContent.includes({json.dumps(section)})); return true")


@flow
def opens_the_vault(ui):
    ui.see("Invoices", "Clients", "Services", "Companies")
    ui.shot("start")


@flow
def companies(ui):
    go(ui, "Companies")
    ui.see("Acme Studio")
    ui.shot("list")
    ui.js('await click("Edit ACME STUDIO DOO"); return true')
    ui.js('await until(() => field("Name").value === "ACME STUDIO DOO"); return true')
    ui.shot("form")
    # TAX-11: one code for clients at home, one for clients abroad.
    ui.js('document.getElementById("c-tax").scrollIntoView(); await wait(300); return true')
    ui.see("Clients in Serbia", "Clients abroad", "No Serbian VAT: services to a foreign client")
    ui.shot("tax")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); return true')
    ui.see("Acme Studio")


@flow
def clients_add_and_edit(ui):
    go(ui, "Clients")
    ui.see("EXAMPLE TECHNOLOGIES LTD")
    ui.shot("list")
    # NAV-04: the ? at the top bar's right end explains the section, opening below it, off the pane.
    ui.js('document.querySelector("[aria-label=\'About clients\']").focus(); return true')
    ui.see("A client is someone you invoice")
    spot = ui.js("""const b = document.querySelector("[aria-label='About clients']").getBoundingClientRect();
        const t = document.querySelector("[data-slot=tooltip-content]").getBoundingClientRect();
        const main = document.querySelector("main"), m = main.getBoundingClientRect();
        const pane = main.parentElement.getBoundingClientRect();
        const others = [...document.querySelectorAll("[data-tauri-drag-region] button")].filter((x) => x.checkVisibility())
            .map((x) => x.getBoundingClientRect().right);
        const pad = getComputedStyle(main);
        return {below: t.top >= b.bottom, aligned: Math.abs(t.right - b.right) < 24, offPane: b.bottom <= pane.top,
                last: Math.max(...others) <= b.right + 0.5, equal: new Set([pad.paddingTop, pad.paddingRight, pad.paddingBottom, pad.paddingLeft]).size === 1}""")
    ui.check(all(spot.values()), f"the ? ends the top bar, its help opens below, off the pane, equal padding: {spot}")
    ui.shot("help")
    ui.js('document.querySelector("[aria-label=\'About clients\']").blur(); return true')
    # The bar's own look: no lifted shadow below it, as the bar's other buttons.
    look = ui.js("""const h = getComputedStyle(document.querySelector("[aria-label='About clients']"));
        const n = getComputedStyle(document.querySelector("[aria-label='New client']") || [...document.querySelectorAll("button")].find((b) => b.textContent.trim() === "New client"));
        return {h: h.boxShadow, n: n.boxShadow, hb: h.backgroundColor, nb: n.backgroundColor}""")
    ui.check(look["h"] == look["n"] and look["hb"] == look["nb"], f"the ? looks like the bar's other buttons: {look}")
    ui.js('await click("New client"); await until(() => field("Name")); return true')
    ui.js('await fill("Name", "Nordwind Čelik GmbH"); await pick("Country", "Germany"); return true')
    ui.shot("new client")
    ui.js('await click("Save"); return true')
    ui.js('await until(() => button("Save").disabled); return true')
    files = [p for p in (ui.vault / "clients").glob("*.toml") if "Nordwind" in p.read_text()]
    ui.check(len(files) == 1, f"one client file with the new name, found {[f.name for f in files]}")
    text = files[0].read_text()
    ui.check('country = "DE"' in text, f"country saved as DE:\n{text}")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); return true')
    ui.see("Nordwind Čelik GmbH", "EXAMPLE TECHNOLOGIES LTD")
    ui.shot("list with new client")


@flow
def services_add(ui):
    go(ui, "Services")
    ui.see("Software Development Services")
    ui.shot("list")
    ui.js('await click("New service"); await until(() => field("Name")); return true')
    ui.js('await fill("Name", "Code review"); await fill("Rate", "80"); await pick("Currency", "EUR"); return true')
    ui.shot("new service")
    ui.js('await click("Save"); await until(() => button("Save").disabled); return true')
    ui.check("Code review" in ui.file("services.toml"), "the service is in services.toml")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); return true')
    ui.see("Code review")


@flow
def back_and_forward(ui):
    """NAV-01, NAV-02, NAV-03: back and forward through sections and records."""
    name = "EXAMPLE TECHNOLOGIES LTD"
    go(ui, "Clients")
    ui.js(f'await click("Edit {name}"); await until(() => field("Name")?.value === "{name}"); return true')
    go(ui, "Services")
    ui.see("Software Development Services")
    # The pill looks like one button: the main button's glass and height; its halves have no
    # surface of their own and fill it to its outer edge (the pill has no border to stop them; the
    # glass rim is drawn over them); a divider between them stops short of the edges.
    size = ui.js("""await until(() => [...document.querySelectorAll("button")].find((x) => x.textContent.trim() === "New service"));
        const el = (q) => document.querySelector(q);
        const g = el("[role=group][aria-label=History]"), b = el("button[aria-label=Back]"), f = el("button[aria-label=Forward]");
        const main = [...document.querySelectorAll("button")].find((x) => x.textContent.trim() === "New service");
        const look = (e) => { const c = getComputedStyle(e), a = getComputedStyle(e, "::after");
            return [c.backgroundColor, c.boxShadow, a.backgroundImage].join(" | "); };
        const r = (e) => e.getBoundingClientRect(), d = getComputedStyle(f, "::before");
        return {pill: r(g).height, main: r(main).height, back: r(b).height, seam: r(f).left - r(b).right,
            ends: [r(b).left - r(g).left, r(g).right - r(f).right, r(b).top - r(g).top, r(g).bottom - r(b).bottom],
            group: look(g), mainLook: look(main), halfFill: getComputedStyle(b).backgroundColor,
            divider: parseFloat(d.height), dividerFill: d.backgroundColor,
            dividerLeft: d.left, dividerShift: d.translate, dividerWidth: d.width,
            // The rule that hides it while either half is hovered (hover can't be faked here).
            hides: [...document.styleSheets].flatMap((s) => { try { return [...s.cssRules]; } catch { return []; } })
                .flatMap((r) => r.cssRules ? [r, ...r.cssRules] : [r])
                .filter((r) => r.style?.opacity === "0").map((r) => r.selectorText).join(" ")}""")
    ui.check(size["pill"] == size["main"] and size["back"] == size["pill"] and size["seam"] == 0
             and all(abs(e) < 0.5 for e in size["ends"]),
             f"as tall as the main button, halves filling it to its outer edge: {size}")
    ui.check(size["group"] == size["mainLook"], f"the pill has the main button's glass look: {size}")
    ui.check(size["halfFill"] == "rgba(0, 0, 0, 0)", f"the halves have no surface of their own at rest: {size}")
    ui.check(0 < size["divider"] < size["back"] and size["dividerFill"] != "rgba(0, 0, 0, 0)",
             f"a divider between the halves, short of the top and bottom: {size}")
    ui.check(size["dividerLeft"] == "0px" and size["dividerShift"] == "-50%" and size["dividerWidth"] == "1px"
             and "> :hover + ::before" in size["hides"] and "> * + :hover::before" in size["hides"],
             f"the divider is centred on the boundary and hides while either half is hovered: {size}")
    ui.js(f'await click("Back"); await until(() => field("Name")?.value === "{name}"); return true')
    ui.shot("back to the client")
    ui.js(f'press("[", {{metaKey: true}}); await until(() => button("Edit {name}")); return true')
    ui.see(name)
    ui.js(f'press("]", {{metaKey: true}}); await until(() => field("Name")?.value === "{name}"); return true')
    # Unsaved changes are asked about before going back.
    ui.js('await fill("Name", "Changed Name"); await click("Back"); return true')
    ui.see("Save changes to this client?")
    ui.shot("asks about changes")
    ui.js(f'await click("Don\'t save"); await until(() => button("Edit {name}")); return true')
    text = next(p for p in (ui.vault / "clients").glob("*.toml") if name in p.read_text()).read_text()
    ui.check("Changed Name" not in text, "the change wasn't saved")
    # Holding Forward lists the places ahead: the client, then Services.
    ui.js("""const b = [...document.querySelectorAll("button")].find((x) => x.getAttribute("aria-label") === "Forward");
        b.dispatchEvent(new PointerEvent("pointerdown", {bubbles: true, button: 0}));
        await wait(700);
        b.dispatchEvent(new PointerEvent("pointerup", {bubbles: true, button: 0}));
        await until(() => document.querySelectorAll("[role=menuitem]").length >= 2); return true""")
    items = ui.js('return [...document.querySelectorAll("[role=menuitem]")].map((i) => i.textContent.trim())')
    ui.check(items == [name, "Services"], f"the places ahead, nearest first: {items}")
    ui.check(ui.js("""const m = document.querySelector("[role=menu]").getBoundingClientRect();
        const g = document.querySelector("[role=group][aria-label=History]").getBoundingClientRect();
        return Math.abs(m.top - g.bottom - 4) < 1.5 && Math.abs(m.left - g.left) < 1.5"""),
        "the list opens under the pill, 4 px away like every dropdown, lined up with its left edge")
    ui.shot("history list")
    ui.js('press("Escape"); await until(() => !document.querySelector("[role=menuitem]")); return true')
    # With the sidebar collapsed, the title follows the pill.
    moves = ui.js("""const g = () => document.querySelector("[role=group][aria-label=History]").getBoundingClientRect().left;
        const t = () => getComputedStyle(document.querySelector("h1")).opacity;
        const start = [g(), t()];
        await click("Collapse sidebar"); await wait(60);
        const mid = [g(), t()];
        await wait(300);
        return [start, mid, [g(), t()]]""")
    (l0, o0), (l1, o1), (l2, o2) = moves
    # The test window is hidden, where WebKit finishes animations at once, so only the ends show.
    ui.check(l0 > l2 and o0 == "0" and o2 == "1",
             f"the pill moves with the sidebar and the title shows once collapsed: {moves}")
    ui.check(ui.js("""const g = document.querySelector("[role=group][aria-label=History]").getBoundingClientRect();
        const h = document.querySelector("h1").getBoundingClientRect();
        return h.left > g.right && h.left - g.right < 24"""), "the title sits right after back and forward")
    ui.shot("rail")
    ui.js('await click("Expand sidebar"); await wait(300); return true')


@flow
def primary_label(ui):
    """NAV-14: the top bar's main button ("New invoice", "New client") never stays cut off or too wide:
    switching sections quickly, even mid-morph, it settles to its label's own width."""
    fits = ('const b = [...document.querySelectorAll("button")].find((x) => /^New /.test(x.textContent.trim()));'
            ' if (!b) return null; const box = b.querySelector("span"); const words = box.lastElementChild;'
            ' return {label: b.textContent.trim(), box: box.getBoundingClientRect().width, words: words.scrollWidth};')
    for order in (["Invoices", "Clients", "Services", "Invoices", "Companies"],
                  ["Clients", "Invoices", "Companies", "Services", "Clients"],
                  ["Services", "Clients", "Companies", "Clients", "Invoices"]):
        for section in order:
            ui.js(f"await click({json.dumps(section)}); await wait(60); return true")
        ui.js("await wait(700); return true")
        now = ui.js(fits)
        ui.check(now is not None and abs(now["box"] - now["words"]) < 1, f"the label fits it exactly: {now}")
    ui.shot("settled")


@flow
def settings_tabs(ui):
    go(ui, "Settings")
    for tab in ("Vault", "Languages", "Email", "Tax", "Country groups", "Invoice blocks", "Export", "Agents", "Appearance"):
        ui.js(f'await click({json.dumps(tab)}); await wait(250); return true')
        ui.shot(tab.lower())
    # NAV-02: with many places behind, the list keeps to 10 distinct ones and stays off the edges.
    ui.js("""const b = [...document.querySelectorAll("button")].find((x) => x.getAttribute("aria-label") === "Back");
        b.dispatchEvent(new PointerEvent("pointerdown", {bubbles: true, button: 0}));
        await wait(700);
        b.dispatchEvent(new PointerEvent("pointerup", {bubbles: true, button: 0}));
        await until(() => document.querySelectorAll("[role=menuitem]").length); await wait(200); return true""")
    got = ui.js("""const items = [...document.querySelectorAll("[role=menuitem]")].map((i) => i.textContent.trim());
        const m = document.querySelector("[role=menu]").getBoundingClientRect();
        return [items, m.top, m.bottom, m.left, m.right, innerHeight, innerWidth]""")
    items, top, bottom, left, right, height, width = got
    ui.check(len(items) <= 10 and len(set(items)) == len(items), f"at most 10 places, each once: {items}")
    ui.check(top >= 8 and bottom <= height - 8 and left >= 8 and right <= width - 8 and bottom - top <= 352,
             f"the list stays 8 px off the window's edges and at most 22rem tall: {got[1:]}")
    ui.shot("history list, many places")
    ui.js('press("Escape"); await until(() => !document.querySelector("[role=menuitem]")); return true')


@flow
def email_account(ui):
    """Adds an account on the e2e mail server, sends a test email; the password stays out."""
    go(ui, "Settings")
    ui.js('await click("Email"); await until(() => button("Add account")); return true')
    ui.shot("no accounts")
    ui.js('await click("Add account"); await until(() => field("Server")); return true')
    ui.js(
        'await pick("Provider", "Other"); await fill("Name", "Work"); '
        'await fill("Your email address", "billing@example.com"); await fill("Password", "e2e-secret-1"); '
        f'await fill("Server", "127.0.0.1"); await fill("Port", "{ui.smtp.port}"); '
        'await pick("Security", "None, for a server on this computer"); return true'
    )
    ui.shot("new account")
    ui.js('await click("Save"); await until(() => text().includes("Saved.")); return true')
    settings = ui.file("vault.toml")
    ui.check("[[email_accounts]]" in settings and 'host = "127.0.0.1"' in settings, f"account in vault.toml:\n{settings}")
    leaked = [p.name for p in ui.vault.rglob("*") if p.is_file() and b"e2e-secret-1" in p.read_bytes()]
    ui.check(not leaked, f"the password is in no vault file, found in {leaked}")
    ui.check("e2e-secret-1" in ui.secrets.read_text(), "the password is in the (test) keychain")
    ui.js('await click("Send a test email"); await until(() => text().includes("A test email went to"), 15000); return true')
    ui.shot("test email sent")
    mail = ui.smtp.mails[-1] if ui.smtp.mails else {}
    ui.check("billing@example.com" in " ".join(mail.get("to", [])), f"the test email reached the server: {mail}")
    ui.check(mail.get("auth"), "it signed in with the saved password")
    ui.js('await click("Back to email accounts"); await until(() => text().includes("billing@example.com, 127.0.0.1")); return true')
    ui.shot("accounts")


@flow
def sent_copy(ui):
    """MAIL-17, MAIL-18: the account saves a copy of what it sends to Sent, over IMAP."""
    go(ui, "Settings")
    ui.js('await click("Email"); await until(() => button("Edit Work")); await click("Edit Work");'
          ' await until(() => field("Save a copy in my Sent folder")); return true')
    ui.js('await click(field("Save a copy in my Sent folder")); await until(() => field("IMAP server"));'
          f' await fill("IMAP server", "127.0.0.1"); await fill("IMAP port", "{ui.imap.port}"); return true')
    ui.shot("save a copy to sent")
    ui.js('await click("Save"); await until(() => text().includes("Saved.")); return true')
    settings = ui.file("vault.toml")
    ui.check("save_to_sent = true" in settings and f"imap_port = {ui.imap.port}" in settings, settings)
    ui.js('await click("Send a test email"); await until(() => text().includes("its copy is in your Sent folder"), 15000); return true')
    copy = ui.imap.appended[-1] if ui.imap.appended else {}
    mail = ui.smtp.mails[-1] if ui.smtp.mails else {}
    msg_id = next((l for l in mail.get("data", "").splitlines() if l.lower().startswith("message-id:")), "?")
    ui.check(copy.get("folder") == "Sent" and copy.get("flags") == "\\Seen", f"the copy in Sent, read: {copy.get('folder')} {copy.get('flags')}")
    ui.check(msg_id in copy.get("message", ""), f"the same email as went: {msg_id}")
    ui.shot("test email and its copy")

    # MAIL-18: a folder the server hasn't: the email still goes, the copy says why it didn't.
    ui.js('await fill("Sent folder", "Gone"); await click("Save"); await until(() => text().includes("Saved.")); return true')
    before = len(ui.smtp.mails)
    ui.js('await click("Send a test email"); await until(() => document.querySelector("[role=alert]"), 15000); return true')
    ui.check(len(ui.smtp.mails) == before + 1, "the test email went")
    ui.see("its copy wasn't saved to Sent", "No such folder")
    ui.shot("copy not saved")

    # Off again: the flows after this send without copies.
    ui.js('await fill("Sent folder", ""); await click(field("Save a copy in my Sent folder")); await wait(150);'
          ' await click("Save"); await until(() => text().includes("Saved.")); return true')
    ui.check("save_to_sent" not in ui.file("vault.toml"), "off again")


@flow
def signed_in_account(ui):
    """MAIL-20, MAIL-21: an account signs in with Google instead of a password, and its test email
    goes through Gmail's API; deleted again after, so the flows that follow send as before."""
    go(ui, "Settings")
    # The flow before leaves its account open: back to the list first.
    ui.js('await click("Email"); await wait(300);'
          ' const back = document.querySelector("[aria-label=\'Back to email accounts\']"); if (back) await click(back);'
          ' await until(() => button("Add account")); await click("Add account");'
          ' await until(() => field("Provider")); await pick("Provider", "Google, signed in");'
          ' await until(() => button("Sign in with Google")); await fill("Name", "Signed in"); return true')
    asked = ui.js('return [...document.querySelectorAll("label")].map((l) => l.textContent.trim())'
                  '.filter((t) => t === "Password" || t === "Server")')
    ui.check(not asked, f"no password or server asked: {asked}")
    ui.shot("sign in")
    ui.js('await click("Sign in with Google"); await until(() => text().includes("Signed in as signed-in@example.com."), 15000);'
          ' return true')
    ui.shot("signed in")
    ui.js('await click("Save"); await until(() => text().includes("Saved.")); return true')
    settings = ui.file("vault.toml")
    ui.check('provider = "google"' in settings and 'email = "signed-in@example.com"' in settings, settings)
    leaked = [p.name for p in ui.vault.rglob("*") if p.is_file() and b"e2e-refresh" in p.read_bytes()]
    ui.check(not leaked, f"the sign-in is in no vault file, found in {leaked}")
    ui.check("google:signed-in@example.com" in ui.secrets.read_text() and "e2e-refresh" in ui.secrets.read_text(),
             "the sign-in is in the (test) keychain")
    before = len(ui.oauth.sent)
    ui.js('await click("Send a test email"); await until(() => text().includes("through Gmail"), 15000); return true')
    ui.check(len(ui.oauth.sent) == before + 1, "the test email went through Gmail's API")
    sent = ui.oauth.sent[-1] if ui.oauth.sent else {}
    ui.check(sent.get("auth") == "Bearer e2e-access", f"with a fresh access token: {sent.get('auth')}")
    ui.check("To: signed-in@example.com" in sent.get("message", ""), "to the account's own address")
    ui.shot("test email")
    ui.js('await click("Back to email accounts"); await until(() => text().includes("signed-in@example.com, signed in with Google"));'
          ' return true')
    ui.shot("accounts")
    ui.js('await click("Edit Signed in"); await until(() => button("Delete account")); await click("Delete account");' +
          in_dialog("Delete") + ' await until(() => !text().includes("signed in with Google")); return true')
    ui.check("signed-in@example.com" not in ui.file("vault.toml"), "deleted again")
    ui.check("google:signed-in@example.com" not in ui.secrets.read_text(), "signed out on this computer")


def in_dialog(button):
    """JS: clicks a button inside the open dialog (the top bar may have one with the same name),
    once it's enabled (Send waits for the PDF preview)."""
    return (
        "await until(() => document.querySelector('[role=dialog]'));"
        " const btn = await until(() => [...document.querySelectorAll('[role=dialog] button')]"
        f".find((b) => b.textContent.trim() === {json.dumps(button)} && !b.disabled), 15000);"
        " await click(btn);"
    )


@flow
def invoices_list(ui):
    go(ui, "Invoices")
    # The sample's invoice from an earlier version: numbered but not marked sent.
    ui.see("AS-37/2026", "EXAMPLE TECHNOLOGIES LTD", "300.00 EUR", "Not sent")
    ui.shot("list")


@flow
def invoice_draft(ui):
    go(ui, "Invoices")
    ui.js('await click("New invoice"); await until(() => text().includes("Draft invoice")); return true')
    # INV-21: short at first: client, lines, total; the rest under More.
    ui.js(
        'await pick("Client", "EXAMPLE TECHNOLOGIES LTD"); await wait(300);'
        ' const more = document.querySelector("[aria-controls=inv-more]");'
        ' if (more.getAttribute("aria-expanded") === "true") { more.click(); await wait(300); } return true'
    )
    ui.check(ui.js('return ![...document.querySelectorAll("label")].some((l) => l.textContent.trim() === "Issue date")'), "dates are under More")
    ui.shot("short")
    ui.js(
        'const more = document.querySelector("[aria-controls=inv-more]");'
        ' if (more.getAttribute("aria-expanded") !== "true") more.click(); await until(() => [...document.querySelectorAll("label")].some((l) => l.textContent.trim() === "Period from")); return true'
    )
    ui.js(
        ' await fill("Period from", "2026-12-01"); await fill("Period to", "2026-12-04"); await wait(300);'
        ' await pick("Add from a service", "Software Development Services"); await wait(400);'
        ' await click("Add line"); await fill("Description of line 2", "Website redesign");'
        ' await fill("Amount of line 2", "1200"); return true'
    )
    # The client's own price (250.00) and the 1,200.00 line; no VAT for a client abroad.
    ui.js('await until(() => document.querySelector("[aria-label=Total]").textContent === "1,450.00 EUR"); return true')
    # The client's terms: 21 days from today, the issue day.
    due = TODAY + datetime.timedelta(days=21)
    ui.see("No VAT (O) on 1,450.00 EUR", "VAT not charged", f"{due.day} {due:%b %Y}, from the terms")
    ui.shot("draft")
    ui.js('await click("Save"); await until(() => button("Save").disabled); return true')
    drafts = list((ui.vault / "drafts").glob("*.toml"))
    ui.check(len(drafts) == 1, f"one draft file, found {drafts}")
    text = drafts[0].read_text()
    for want in ('client = "example-tech"', 'description = "Software Development Services (01/12/2026 - 04/12/2026)"',
                 "rate = 25000", 'description = "Website redesign"', "amount = 120000"):
        ui.check(want in text, f"{want} in the draft:\n{text}")
    ui.check("number" not in text, f"a draft has no number:\n{text}")
    ui.js('document.getElementById("inv-lines").scrollIntoView(); await wait(200); return true')
    ui.shot("lines and totals")


@flow
def invoice_pdf(ui):
    # PDF-17: "Generating PDF" at once, not after a wait.
    soon = ui.js("""button("PDF").click(); await wait(60);
        const s = [...document.querySelectorAll("[role=status]")].find((e) => e.getAttribute("aria-label") === "Generating PDF");
        return s ? getComputedStyle(s).visibility : 'none'""")
    ui.check(soon == "visible", f"the spinner shows at once: {soon}")
    # PDF-02: the draft as it will print, before it has a number.
    ui.js('await until(() => document.querySelector("section[aria-label^=PDF] img"), 15000); return true')
    ui.see("PDF of this draft", "It gets its number when you send it.", "Export PDF")
    # PDF-12: the PDF on its own in the whole pane, big; no dialog, no form around it.
    big = ui.js("""const img = document.querySelector("section[aria-label^=PDF] img");
        await until(() => img.complete && img.naturalWidth > 0);
        return {width: img.getBoundingClientRect().width, dialog: !!document.querySelector("[role=dialog]"),
                form: !!document.querySelector("[aria-label='Description of line 1']")?.checkVisibility()}""")
    ui.check(big["width"] >= 700 and not big["dialog"] and not big["form"], f"the PDF fills the pane: {big}")
    # PDF-13: as wide as the pane inside its padding, by default; zoom in, out and back to fit.
    fit = ui.js("""const img = document.querySelector("section[aria-label^=PDF] img");
        const pane = document.querySelector("section[aria-label^=PDF]").getBoundingClientRect();
        return {img: img.getBoundingClientRect().width, pane: pane.width,
                zoom: document.querySelector("[aria-label='Zoom level']").textContent.trim()}""")
    ui.check(fit["zoom"] == "100%" and abs(fit["img"] - fit["pane"]) < 2, f"fits the pane: {fit}")
    # Room above the pages for their edge and shadow, and the pane's own padding under the last.
    room = ui.js("""const main = document.querySelector("main");
        const imgs = [...document.querySelectorAll("section[aria-label^=PDF] img")];
        const box = document.querySelector("[role=group][aria-label=PDF]").getBoundingClientRect();
        const above = imgs[0].getBoundingClientRect().top - box.top;
        main.scrollTop = 1e6; await wait(100);
        const under = main.getBoundingClientRect().bottom - imgs.at(-1).getBoundingClientRect().bottom;
        main.scrollTop = 0; await wait(100);
        return {above, under}""")
    ui.check(room["above"] >= 8 and abs(room["under"] - 32) < 1.5, f"room around the pages: {room}")
    # PDF-18: the pages are paper, with square corners.
    corner = ui.js('return getComputedStyle(document.querySelector("section[aria-label^=PDF] img")).borderTopLeftRadius')
    ui.check(corner == "0px", f"square corners on the page: {corner}")
    # PDF-15: opened from the invoice, Back is its details; no Details button.
    ui.check(not ui.js('return [...document.querySelectorAll("button")].some((b) => nameOf(b) === "Details")'), "no Details button when Back is the invoice")
    ui.shot("draft pdf")
    zoomed = ui.js("""await click("Zoom in"); await click("Zoom in"); await wait(200);
        const img = document.querySelector("section[aria-label^=PDF] img");
        return {img: img.getBoundingClientRect().width, zoom: document.querySelector("[aria-label='Zoom level']").textContent.trim()}""")
    ui.check(zoomed["zoom"] == "125%" and zoomed["img"] > fit["img"] * 1.2, f"zoomed in: {zoomed}")
    ui.shot("zoomed in")
    # PDF-16: the title and zoom stay at the top of the pane as the pages scroll under them.
    stuck = ui.js("""const main = document.querySelector("main"); main.scrollTop = 900; await wait(200);
        const h = document.querySelector("section[aria-label^=PDF] h2").getBoundingClientRect();
        const z = document.querySelector("[aria-label='Zoom level']").getBoundingClientRect();
        const m = main.getBoundingClientRect();
        return {scrolled: main.scrollTop, h: h.top - m.top, z: z.top - m.top}""")
    ui.check(stuck["scrolled"] > 500 and 20 <= stuck["h"] <= 48 and 0 <= stuck["z"] <= 60, f"the title bar stays on top: {stuck}")
    ui.shot("scrolled, title on top")
    ui.js('document.querySelector("main").scrollTop = 0; await wait(100); return true')
    ui.js('await click("Fit to width"); await wait(200); return true')
    ui.check(ui.js("return document.querySelector(\"[aria-label='Zoom level']\").textContent.trim()") == "100%", "back to fit")
    ui.js('await click("Back"); await until(() => !document.querySelector("section[aria-label^=PDF]")); await wait(300); return true')
    ui.see("Draft invoice")
    ui.shot("back from pdf")
    # PDF-14: the same invoice again a moment later: its pages at once, not made again.
    quick = ui.js('const t = performance.now(); await click("PDF");'
                  ' await until(() => document.querySelector("section[aria-label^=PDF] img")); return performance.now() - t')
    ui.check(quick < 300, f"the PDF came back at once: {quick:.0f} ms")
    ui.js('await click("Back"); await until(() => !document.querySelector("section[aria-label^=PDF]")); await wait(300); return true')


@flow
def invoice_send(ui):
    # MAIL-03, MAIL-05: the email from the template, sent through the e2e mail server.
    before = len(ui.smtp.mails)
    ui.js('await click("Send"); await until(() => field("Subject")?.value, 15000); return true')
    ui.see("Send this invoice", "It gets its number", "From Work, billing@example.com", "Send email", "I sent it myself")
    ui.shot("send email")
    ui.js('await click("Email preview"); await until(() => document.querySelector("iframe[title=\'Email preview\']")); await wait(300); return true')
    ui.shot("email preview")
    ui.js('await click([...document.querySelectorAll("[role=dialog] [role=tab]")].find((t) => t.textContent.trim() === "PDF"));'
          ' await until(() => document.querySelector("[role=dialog] img"), 15000); return true')
    ui.shot("send pdf")
    ui.js(in_dialog("Send email") + ' await until(() => text().includes("First AS invoice")); return true')
    ui.see("First AS invoice of 2026", "AS-1/2026")
    ui.shot("first number of the series")
    # The email was written before the number: it stops, numbered, with the number filled in.
    ui.js('await fill("Its number in the series", "38"); await wait(150);' + in_dialog("Send")
          + ' await until(() => text().includes("which the email didn\'t have yet")); await click("Email");'
          ' await until(() => field("Subject")?.value.includes("AS-38/2026")); return true')
    ui.check(len(ui.smtp.mails) == before, "no invoice email went before it had its number")
    ui.shot("number given, email filled in")
    ui.js(in_dialog("Send email") + ' await until(() => text().includes("Emailed to"), 15000); return true')
    mail = ui.smtp.mails[-1] if len(ui.smtp.mails) > before else {}
    data = mail.get("data", "")
    ui.check("accounts@example.co.uk" in " ".join(mail.get("to", [])), f"emailed to the client's contact: {mail.get('to')}")
    ui.check("AS-38/2026" in data and 'filename="as-38-2026.pdf"' in data, f"subject and the PDF in the email:\n{data[:1500]}")
    ui.see("Emailed to accounts@example.co.uk", "Its PDF is saved in output/acme-studio/2026/as-38-2026.pdf")

    # PDF-05: saved where invoices go, before it was marked sent.
    pdf = ui.vault / "output/acme-studio/2026/as-38-2026.pdf"
    ui.check(pdf.is_file() and pdf.read_bytes().startswith(b"%PDF-"), f"the PDF at {pdf}")
    issued = ui.file("invoices/acme-studio/2026/as-38-2026.toml")
    ui.see("AS-38/2026", "Sent, so it can")
    for want in ('number = "AS-38/2026"', 'status = "sent"', 'due_date = "', "seq = 38", 'event = "emailed"',
                 '[snapshot.to]', 'name = "EXAMPLE TECHNOLOGIES LTD"', "total = 145000"):
        ui.check(want in issued, f"{want} in the issued file:\n{issued}")
    ui.check(not list((ui.vault / "drafts").glob("*.toml")), "the draft moved to the year's folder")
    ui.check(ui.js('return field("Description of line 1").disabled') is True, "lines are locked")
    ui.not_see("Delete draft")
    ui.check(ui.js('return [...document.querySelectorAll("button")].some((b) => b.textContent.trim() === "Send")') is False,
             "nothing left to send")
    ui.shot("sent")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); return true')
    ui.see("AS-38/2026", "Sent", "1,450.00 EUR")
    ui.shot("list after")


@flow
def invoice_sent_pdf(ui):
    # A sent invoice's row opens its PDF; Export writes a copy into a folder (PDF-06). The native
    # folder picker can't be driven, so the export command is called as the picker's answer would.
    go(ui, "Invoices")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); await wait(200); return true')
    ui.js('await click("PDF AS-38/2026 for EXAMPLE TECHNOLOGIES LTD");'
          ' await until(() => document.querySelector("section[aria-label^=PDF] img"), 15000); return true')
    ui.see("PDF of AS-38/2026", "Saved in output/acme-studio/2026/as-38-2026.pdf", "Show the saved PDF", "Details", "Export PDF")
    ui.shot("sent pdf")
    # Back from a row's PDF goes back to the list.
    ui.js('await click("Back"); await until(() => !document.querySelector("section[aria-label^=PDF]")); await wait(300); return true')
    folder = ui.vault.parent / "exported"
    r = ui.js('return await window.__TAURI_INTERNALS__.invoke("export_invoice_pdf",'
              f' {{ path: "invoices/acme-studio/2026/as-38-2026.toml", folder: {str(folder)!r}, replace: false }})')
    ui.check(r.get("kind") == "saved", f"exported: {r}")
    out = folder / "as-38-2026.pdf"
    ui.check(out.is_file() and out.read_bytes().startswith(b"%PDF-"), f"the copy at {out}")
    again = ui.js('return await window.__TAURI_INTERNALS__.invoke("export_invoice_pdf",'
                  f' {{ path: "invoices/acme-studio/2026/as-38-2026.toml", folder: {str(folder)!r}, replace: false }})')
    ui.check(again.get("kind") == "exists", f"a file there is not replaced: {again}")


@flow
def client_statement(ui):
    # PAY-16: a client's ⋮ menu has Statement PDF. The native folder picker can't be driven, so
    # the save command is called as the picker's answer would.
    go(ui, "Clients")
    ui.js('const t = button("More for EXAMPLE TECHNOLOGIES LTD");'
          ' t.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, button: 0, pointerType: "mouse" }));'
          ' t.dispatchEvent(new PointerEvent("pointerup", { bubbles: true, button: 0, pointerType: "mouse" }));'
          ' await until(() => [...document.querySelectorAll("[role=menuitem]")].some((m) => m.textContent.includes("Statement PDF")));'
          ' return true')
    ui.shot("client menu with statement")
    ui.js('press("Escape"); await until(() => !document.querySelector("[role=menuitem]")); return true')
    owes = ui.js('return await window.__TAURI_INTERNALS__.invoke("statement_companies", { client: "example-tech" })')
    ui.check([f["identity"] for f in owes] == ["acme-studio"], f"owes to ACME: {owes}")
    folder = ui.vault.parent / "statements"
    folder.mkdir(exist_ok=True)
    path = ui.js('return await window.__TAURI_INTERNALS__.invoke("save_statement",'
                 f' {{ client: "example-tech", identity: "acme-studio", folder: {str(folder)!r} }})')
    out = Path(path)
    ui.check(out.parent == folder and out.name.startswith("statement example-tech ") and out.read_bytes().startswith(b"%PDF-"),
             f"the statement at {path}")


def page_ratio(ui):
    """The first PDF page's width over its height, as the preview shows it."""
    return ui.js("""await until(() => document.querySelector("section[aria-label^=PDF] img"), 15000);
        const img = document.querySelector("section[aria-label^=PDF] img");
        await until(() => img.complete && img.naturalWidth > 0);
        return img.naturalWidth / img.naturalHeight""")


def company_paper(ui, label):
    """Opens ACME's form at its PDF section, picks `label` as its paper and saves."""
    go(ui, "Companies")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); return true')
    ui.js('await click("Edit ACME STUDIO DOO"); await until(() => field("Name").value === "ACME STUDIO DOO");'
          ' document.getElementById("c-pdf").scrollIntoView(); await wait(300); return true')
    ui.js(f'await pick("Paper size", {json.dumps(label)}); await wait(200);'
          ' await click("Save"); await until(() => button("Save").disabled); return true')


A4 = 210 / 297
LETTER = 8.5 / 11


@flow
def paper_size(ui):
    """COMP-22, PDF-19, PDF-20: the company on US Letter; a new draft's PDF follows, a sent one keeps A4."""
    go(ui, "Companies")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); return true')
    ui.js('await click("Edit ACME STUDIO DOO"); await until(() => field("Name").value === "ACME STUDIO DOO");'
          ' document.getElementById("c-pdf").scrollIntoView(); await wait(300); return true')
    ui.see("Paper size", "A4", "US Letter for clients in the US and Canada")
    ui.shot("paper a4")
    company_paper(ui, "US Letter")
    text = ui.file("identities/acme-studio/identity.toml")
    ui.check('paper = "us-letter"' in text, f"US Letter in the company:\n{text}")
    ui.js('document.getElementById("c-pdf").scrollIntoView(); await wait(200); return true')
    ui.shot("paper letter")

    # PDF-19: a new draft from the company is on Letter.
    go(ui, "Invoices")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); return true')
    ui.js('await click("New invoice"); await until(() => text().includes("Draft invoice"));'
          ' await pick("Client", "EXAMPLE TECHNOLOGIES LTD"); await wait(300);'
          ' await click("Add line"); await fill("Description of line 1", "Website redesign");'
          ' await fill("Amount of line 1", "1200"); await wait(600); return true')
    ui.js('await click("PDF"); return true')
    ratio = page_ratio(ui)
    ui.check(abs(ratio - LETTER) < 0.005, f"the draft is on Letter: {ratio:.4f}")
    ui.shot("draft on letter")
    ui.js('await click("Back"); await until(() => !document.querySelector("section[aria-label^=PDF]")); await wait(300);'
          ' await click("Delete draft");' + in_dialog("Delete draft") + ' await until(() => button("New invoice")); return true')

    # PDF-20: the invoice sent on A4 stays A4.
    ui.js('await click("PDF AS-38/2026 for EXAMPLE TECHNOLOGIES LTD"); return true')
    ratio = page_ratio(ui)
    ui.check(abs(ratio - A4) < 0.005, f"the sent invoice is still A4: {ratio:.4f}")
    ui.shot("sent still a4")
    ui.js('await click("Back"); await until(() => !document.querySelector("section[aria-label^=PDF]")); await wait(300); return true')

    # Back to A4: the file says nothing about paper again.
    company_paper(ui, "A4")
    text = ui.file("identities/acme-studio/identity.toml")
    ui.check("paper" not in text, f"no paper in the company:\n{text}")


def acme_tax(ui):
    """Opens ACME's form at its Tax section."""
    go(ui, "Companies")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); return true')
    ui.js('await click("Edit ACME STUDIO DOO"); await until(() => field("Name").value === "ACME STUDIO DOO");'
          ' await until(() => field("In the VAT system")); document.getElementById("c-tax").scrollIntoView(); await wait(400); return true')


def save_company(ui):
    ui.js('await click("Save"); await until(() => button("Save").disabled); await wait(300); return true')


def tax_code(ui, code):
    """The [[codes]] table of `code` in the vault's tax.toml, as text."""
    text = ui.file("tax.toml")
    start = text.index(f'id = "{code}"')
    end = text.find("[[codes]]", start)
    return text[start:end if end > 0 else None]


@flow
def vat_switch(ui):
    """TAX-20, TAX-21: In the VAT system on a Serbian company, its note edited in place."""
    acme_tax(ui)
    # The sample: home clients get Serbian VAT by the rules, clients abroad the services-abroad code.
    on = lambda: ui.js('return field("In the VAT system").getAttribute("aria-checked")') == "true"
    ui.check(on(), "the sample company is in the VAT system")
    ui.see("Note for clients abroad")
    ui.check("Article 12" in ui.js('return field("Note for clients abroad").value'), "the services-abroad note")
    ui.shot("vat on")

    # TAX-21: the reason, edited on the company, lands in the code.
    ui.js('await fill("Note for clients abroad", "VAT not charged: place of supply outside Serbia (Article 12(4)).");'
          ' await wait(200); return true')
    save_company(ui)
    ui.check("Article 12(4))." in tax_code(ui, "rs-services-abroad"), tax_code(ui, "rs-services-abroad"))

    # TAX-20: off, every client gets the not-in-VAT code; its note shows instead.
    acme_tax(ui)
    ui.js('field("In the VAT system").click(); await until(() => field("Note on invoices")); await wait(300); return true')
    ui.check(not on(), "switched off")
    ui.check(ui.js('return field("Note on invoices").value') == "Obveznik nije u sistemu PDV-a.",
             "the not-in-VAT code's note, from the vault as it was")
    ui.shot("vat off")
    ui.js('await fill("Note on invoices", ""); await wait(200); return true')
    save_company(ui)
    identity = ui.file("identities/acme-studio/identity.toml")
    ui.check('tax = "rs-not-vat-registered"' in identity and "tax_abroad" not in identity, identity)
    ui.check("note" not in tax_code(ui, "rs-not-vat-registered"), tax_code(ui, "rs-not-vat-registered"))

    # On again: VAT at home, none abroad.
    acme_tax(ui)
    ui.js('field("In the VAT system").click(); await until(() => field("Note for clients abroad")); await wait(300); return true')
    save_company(ui)
    identity = ui.file("identities/acme-studio/identity.toml")
    ui.check('tax = "rs-standard"' in identity and 'tax_abroad = "rs-services-abroad"' in identity, identity)


@flow
def client_new_invoice(ui):
    go(ui, "Clients")
    ui.shot("rows")
    ui.js('const b = button("More for EXAMPLE TECHNOLOGIES LTD");'
          ' for (const t of ["pointerdown", "pointerup"]) b.dispatchEvent(new PointerEvent(t, { bubbles: true, pointerType: "mouse", button: 0 }));'
          ' await until(() => document.querySelector("[role=menuitem]")); return true')
    ui.see("New invoice", "Show in Finder")
    ui.shot("row menu")
    ui.js('await press("Escape"); await wait(200); return true')
    ui.js('await menu("More for EXAMPLE TECHNOLOGIES LTD", "New invoice");'
          ' await until(() => text().includes("Draft invoice")); return true')
    # The draft is for that client, straight away.
    ui.check(ui.js('return field("Client").textContent') .strip().startswith("EXAMPLE TECHNOLOGIES LTD"),
             "the new draft's client")
    drafts = list((ui.vault / "drafts").glob("*.toml"))
    ui.check(len(drafts) == 1 and 'client = "example-tech"' in drafts[0].read_text(), f"one draft for the client: {drafts}")
    ui.shot("draft for the client")
    ui.js('await click("Delete draft");' + in_dialog("Delete draft") + ' await until(() => button("New invoice")); return true')


@flow
def invoice_delete_draft(ui):
    go(ui, "Invoices")
    ui.js('await click("New invoice"); await until(() => text().includes("Draft invoice")); return true')
    ui.check(len(list((ui.vault / "drafts").glob("*.toml"))) == 1, "New invoice made a draft file")
    ui.js('await click("Delete draft");' + in_dialog("Delete draft") + ' await until(() => button("New invoice")); return true')
    ui.check(not list((ui.vault / "drafts").glob("*.toml")), "the draft went to the trash")


@flow
def numbers_per_client(ui):
    go(ui, "Companies")
    ui.js('await click("Edit ACME STUDIO DOO"); await until(() => field("Name").value === "ACME STUDIO DOO"); return true')
    ui.js('await pick("Format", "EX-01/26 · per client, yearly"); return true')
    ui.see("Each client gets its own prefix")
    ui.js('document.getElementById("c-numbers").scrollIntoView(); await wait(200); return true')
    ui.shot("per-client format")
    ui.js('await click("Save"); await until(() => button("Save").disabled); return true')
    company = ui.file("identities/acme-studio/identity.toml")
    for want in ('scope = "client"', 'pattern = "{{prefix}}-{{seq}}/{{yy}}"', "seq_padding = 2", 'reset = "yearly"'):
        ui.check(want in company, f"{want} in the company file:\n{company}")

    # A draft for a client without a prefix can't be issued yet, and says where to fix it.
    go(ui, "Invoices")
    ui.js('await click("New invoice"); await until(() => text().includes("Draft invoice")); return true')
    ui.js('await pick("Client", "EXAMPLE TECHNOLOGIES LTD"); await click("Add line");'
          ' await fill("Description of line 1", "Support"); await fill("Amount of line 1", "100"); await wait(300);'
          ' await click("Save"); await until(() => button("Save").disabled);'
          ' await click("Send");' + in_dialog("I sent it myself")
          + ' await until(() => text().includes("needs a prefix")); return true')
    ui.see("EXAMPLE TECHNOLOGIES LTD needs a prefix")
    ui.shot("client needs a prefix")
    ui.js('await press("Escape"); await wait(200); return true')

    go(ui, "Clients")
    ui.js('await click("Edit EXAMPLE TECHNOLOGIES LTD"); await until(() => field("Name")); return true')
    ui.see("so this client needs a prefix before an invoice can be sent")
    ui.js('field("Their own invoice numbers").click(); await until(() => field("Prefix")); await fill("Prefix", "EX");'
          ' await click("Save"); await until(() => button("Save").disabled); return true')

    go(ui, "Invoices")
    ui.js('await click("Edit Draft for EXAMPLE TECHNOLOGIES LTD"); await until(() => text().includes("Draft invoice"));'
          ' await wait(300); await click("Send");' + in_dialog("I sent it myself")
          + ' await until(() => text().includes("First EX invoice")); return true')
    ui.see("First EX invoice of 2026")
    ui.js('await fill("Its number in the series", "1"); await wait(150);' + in_dialog("Send")
          + ' await until(() => text().includes("EX-01/26")); return true')
    ui.see("EX-01/26", "Sent, so it can")
    ui.file("invoices/acme-studio/2026/ex-01-26.toml")
    ui.shot("sent per client")


@flow
def invoice_not_sent(ui):
    # INV-20: the sample's AS-37/2026 has its number but isn't marked sent.
    go(ui, "Invoices")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); await wait(200); return true')
    ui.js('await click("Edit AS-37/2026 for EXAMPLE TECHNOLOGIES LTD"); await until(() => text().includes("Not sent")); return true')
    ui.check(ui.js('return field("Description of line 1").disabled') is False, "still editable")
    ui.js('await click("Send"); await until(() => document.querySelector("[role=dialog]")); return true')
    ui.see("Send AS-37/2026")
    ui.not_see("It gets its number")
    ui.js(in_dialog("I sent it myself") + ' await until(() => text().includes("Sent, so it can")); return true')
    text = ui.file("invoices/acme-studio/2026/as-37-2026.toml")
    ui.check('status = "sent"' in text and 'number = "AS-37/2026"' in text, f"sent with its number:\n{text}")


@flow
def email_refused(ui):
    """MAIL-06: the server refuses; the invoice keeps its number, isn't sent; Send again works."""
    go(ui, "Invoices")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); await wait(200); return true')
    ui.js('await click("New invoice"); await until(() => text().includes("Draft invoice")); return true')
    ui.js('await pick("Client", "EXAMPLE TECHNOLOGIES LTD"); await click("Add line");'
          ' await fill("Description of line 1", "Support"); await fill("Amount of line 1", "100"); await wait(300);'
          ' await click("Save"); await until(() => button("Save").disabled); return true')
    ui.smtp.refuse = True
    sent_before = len(ui.smtp.mails)
    ui.js('await click("Send"); await until(() => field("Subject")?.value.includes("EX-02/26"), 15000);'
          + in_dialog("Send email") + ' await until(() => text().includes("the email didn\'t go"), 15000); return true')
    ui.see("550", "Send EX-02/26")
    ui.shot("refused")
    text = ui.file("invoices/acme-studio/2026/ex-02-26.toml")
    ui.check('status = "issued"' in text, f"numbered, not sent:\n{text}")
    ui.smtp.refuse = False
    ui.js(in_dialog("Send email") + ' await until(() => text().includes("Emailed to"), 15000); return true')
    ui.check(len(ui.smtp.mails) == sent_before + 1, "one email went, on the second try")
    pdfs = list((ui.vault / "output/acme-studio/2026").glob("ex-02-26*.pdf"))
    ui.check(len(pdfs) == 1, f"one PDF, its own replaced: {pdfs}")
    ui.check('status = "sent"' in ui.file("invoices/acme-studio/2026/ex-02-26.toml"), "sent now")
    ui.shot("sent on the second try")


@flow
def invoice_paid(ui):
    """PAY-01, PAY-02: a sent invoice paid in two parts, from its row; the list follows."""
    go(ui, "Invoices")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); await wait(300); return true')
    ui.js('await menu("More for EX-02/26 for EXAMPLE TECHNOLOGIES LTD", "Mark as paid");'
          ' await until(() => document.querySelector("[role=dialog]")?.textContent.includes("Mark as paid"), 10000); return true')
    ui.check(ui.js('return field("Amount").value') == "100.00", "all that is owed, filled in")
    ui.js('await fill("Paid on", "2026-12-20"); await fill("Amount", "40"); await fill("Note", "Part one"); return true')
    ui.shot("mark as paid")
    ui.js('await click("Record payment"); await until(() => text().includes("60.00 EUR outstanding"), 10000); return true')
    ui.see("Partially paid", "Part one")
    text = ui.file("invoices/acme-studio/2026/ex-02-26.toml")
    for want in ('status = "partially_paid"', '[[payments]]', 'date = "2026-12-20"', "amount = 4000", 'event = "paid"'):
        ui.check(want in text, f"{want} in the invoice:\n{text}")
    ui.shot("partly paid")
    ui.js('await click("Mark as paid"); await until(() => field("Amount")?.value === "60.00", 10000);'
          ' await click("Record payment"); await until(() => text().includes("Paid in full"), 10000); return true')
    ui.check('status = "paid"' in ui.file("invoices/acme-studio/2026/ex-02-26.toml"), "paid now")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); await until(() => text().includes("Paid")); return true')
    ui.shot("list")


@flow
def invoice_import(ui):
    """IMP-01..04: last year's invoices from a CSV: checked first, then imported, paid ones paid."""
    csv = ui.vault.parent / "Invoices 2025.csv"
    csv.write_text(
        "Client,Invoice,Price,Currency,Issue Date,Paid\n"
        "EXAMPLE TECHNOLOGIES LTD,EX-02/25,300.00,EUR,12/12/2025,\n"
        "EXAMPLE TECHNOLOGIES LTD,EX-01/25,\"1,200.00\",EUR,05/12/2025,✅\n"
        "Nobody Ltd,NB-01/25,50.00,EUR,05/12/2025,\n"
    )
    go(ui, "Invoices")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); await wait(300); return true')
    ui.js(f'globalThis.__agentPick = {json.dumps(str(csv))}; return true')
    ui.js('await click("Import"); await until(() => text().includes("Import past invoices")); return true')
    ui.js('await click("Choose a CSV file"); await until(() => text().includes("come in"), 15000); return true')
    ui.see("2 invoices come in, 1 row can't.", 'Line 4: No client called "Nobody Ltd"', "EX-01/25", "EX-02/25")
    ui.no_file("invoices/acme-studio/2025/ex-01-25.toml")
    ui.shot("checked")
    ui.js('await click("Import 2 invoices"); await until(() => text().includes("Imported 2 invoices."), 15000); return true')
    one = ui.file("invoices/acme-studio/2025/ex-01-25.toml")
    for want in ('status = "paid"', 'event = "imported"', 'detail = "Invoices 2025.csv"', "amount = 120000"):
        ui.check(want in one, f"{want} in EX-01/25:\n{one}")
    ui.check('status = "sent"' in ui.file("invoices/acme-studio/2025/ex-02-25.toml"), "EX-02/25 sent, not paid")
    ui.see("EX-01/25", "EX-02/25")
    ui.js('delete globalThis.__agentPick; return true')
    ui.shot("imported")


@flow
def bank_statement(ui):
    """PAY-17, PAY-19, PAY-20, PAY-25: a bank's statement pays EX-02/25 (imported, owed) by its number;
    recorded, its payment names the statement kept in the vault. Taken back after, for the flows
    that follow."""
    csv = ui.vault.parent / "Statement-Dec.csv"
    csv.write_text(
        "Datum;Nalogodavac;Svrha plaćanja;Duguje;Potražuje\n"
        "15.12.2025;Example Technologies Ltd;Faktura EX-02/25;;300,00\n"
        "16.12.2025;Someone;Gift;;77,00\n"
        "17.12.2025;Office;Rent;120,00;\n",
        encoding="utf-8",
    )
    go(ui, "Invoices")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); await wait(300); return true')
    ui.js(f'globalThis.__agentPick = {json.dumps(str(csv))}; return true')
    ui.js('await click("Bank statement"); await until(() => text().includes("Payments from a bank statement"));'
          ' await click("Choose a CSV file"); await until(() => text().includes("payments in"), 15000); return true')
    ui.see("2 payments in, 1 to record.", "Pays 300.00 EUR, found by its number", "Faktura EX-02/25", "Not recorded")
    ui.not_see("Rent")
    ui.shot("statement")
    ui.js('await click("Columns"); await until(() => field("Money in")); await wait(200); return true')
    ui.shot("columns")
    # PAY-25: the row also pays another invoice, which gets nothing of 300.00; then taken off again.
    other = ui.js('await pick("Line 2 also pays", "EX-"); await until(() => text().includes(", chosen"), 15000);'
                  ' return text().match(/and nothing on (\\S+), chosen/)?.[1] ?? ""')
    ui.check(bool(other), "the row pays a second invoice")
    ui.see(f"Pays 300.00 EUR on EX-02/25 and nothing on {other}, chosen")
    ui.shot("several")
    ui.js(f'await click("Remove {other} from line 2");'
          ' await until(() => text().includes("Pays 300.00 EUR, chosen"), 15000); return true')
    ui.js('await click("Record 1 payment"); await until(() => text().includes("Recorded 1 payment."), 15000); return true')
    ui.see("The statement is kept in payments/2025/Statement-Dec.csv.")
    ui.js('delete globalThis.__agentPick; return true')
    text = ui.file("invoices/acme-studio/2025/ex-02-25.toml")
    for want in ('status = "paid"', 'method = "bank"', 'note = "Faktura EX-02/25"', 'proof = "payments/2025/Statement-Dec.csv"'):
        ui.check(want in text, f"{want} in EX-02/25:\n{text}")
    ui.check(ui.file("payments/2025/Statement-Dec.csv") == csv.read_text(encoding="utf-8"), "the statement is kept")
    ui.shot("recorded")
    # The payment shows its proof; then it's taken back, so EX-02/25 is owed again.
    ui.js('await menu("More for EX-02/25 for EXAMPLE TECHNOLOGIES LTD", "Details");'
          ' await until(() => text().includes("Paid in full"), 10000); return true')
    ui.see("Statement-Dec.csv")
    ui.shot("proof")
    ui.js('await click("Remove the payment of 15 Dec 2025");' + in_dialog("Remove") +
          ' await until(() => text().includes("300.00 EUR outstanding"), 10000); return true')
    ui.check('status = "sent"' in ui.file("invoices/acme-studio/2025/ex-02-25.toml"), "owed again")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); return true')


@flow
def schedule_weekly(ui):
    """SCHED-04, SCHED-08: a weekly schedule shows the weeks not billed yet and makes their drafts."""
    go(ui, "Schedules")
    # The sample vault's monthly retainer is billed up to the end of November.
    ui.see("Example Technologies, retainer", "Every month")
    ui.shot("start")
    ui.js('await click("New schedule"); await until(() => text().includes("New schedule")); return true')
    ui.js(
        'await pick("Client", "EXAMPLE TECHNOLOGIES LTD"); await fill("First period starts", "2026-11-16");'
        ' await pick("Service", "Software Development Services"); await wait(200); return true'
    )
    ui.shot("form")
    ui.js('await click("Save"); await until(() => !document.querySelector("[aria-label=\'Unsaved changes\']")); return true')
    text = ui.file("schedules/example-tech-weekly.toml")
    for want in ('client = "example-tech"', 'cadence = "weekly"', 'starts_on = "2026-11-16"', 'service = "software-development"'):
        ui.check(want in text, f"{want} in the schedule:\n{text}")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); await until(() => text().includes("to bill")); return true')
    ui.see("3 weeks to bill")
    ui.shot("list")
    ui.js('await click("Bill 3 weeks"); await until(() => text().includes("Make 3 drafts")); return true')
    ui.see("16 Nov 2026 to 20 Nov 2026", "30 Nov 2026 to 4 Dec 2026")
    ui.shot("bill")
    ui.js('await click("Make 3 drafts"); await until(() => text().includes("3 drafts made"), 15000); return true')
    drafts = [p.read_text() for p in (ui.vault / "drafts").rglob("*.toml")]
    made = [d for d in drafts if 'schedule = "example-tech-weekly"' in d]
    ui.check(len(made) == 3, f"3 drafts from the schedule, found {len(made)}")
    ui.check(any('start = "2026-11-30"' in d and 'end = "2026-12-04"' in d for d in made), "a draft for 30 Nov to 4 Dec")
    ui.check('last_billed_until = "2026-12-06"' in ui.file("schedules/example-tech-weekly.toml"), "billed up to 6 Dec")
    ui.see("Next: 7 Dec 2026 to 11 Dec 2026")
    ui.shot("made")
    ui.js('await click("Open Invoices"); await until(() => document.querySelector("h1")?.textContent.includes("Invoices")); await wait(300); return true')
    ui.see("16 Nov to 20 Nov 2026", "23 Nov to 27 Nov 2026", "30 Nov to 4 Dec 2026")
    ui.shot("invoices")
    # SCHED-10: the three weeks in one email (other drafts left out).
    ui.js('await click("Send drafts"); await until(() => document.querySelector("[aria-label=\'Drafts to send\']")); return true')
    ui.js(
        'for (const li of document.querySelectorAll("[aria-label=\'Drafts to send\'] li")) {'
        '  const box = li.querySelector("button[role=checkbox]");'
        '  const ours = / Nov to | Nov 2026 to /.test(li.textContent);'
        '  if ((box.getAttribute("aria-checked") === "true") !== ours) box.click();'
        '} await wait(300); await until(() => field("Subject")?.value.startsWith("Invoices from"), 10000); return true'
    )
    ui.see("Send 3 in one email")
    subject = ui.js('return field("Subject").value')
    ui.check("16 Nov 2026 to 4 Dec 2026" in subject or "16/11/2026 to 04/12/2026" in subject, f"the subject names the weeks: {subject}")
    ui.shot("send together")
    before = len(ui.smtp.mails)
    ui.js('await click("Send 3 in one email"); await until(() => text().includes("3 of 3 sent."), 30000); return true')
    ui.shot("sent together")
    ui.check(len(ui.smtp.mails) == before + 1, f"one email went, {len(ui.smtp.mails) - before} did")
    data = ui.smtp.mails[-1].get("data", "") if ui.smtp.mails else ""
    ui.check(data.count("application/pdf") >= 3, "the email carries three PDFs")
    sent = [p.read_text() for p in (ui.vault / "invoices").rglob("*.toml")]
    ui.check(
        sum('schedule = "example-tech-weekly"' in t and 'status = "sent"' in t for t in sent) == 3,
        "the three are sent",
    )
    ui.js('await click("Close"); await wait(300); return true')


@flow
def overview(ui):
    """DASH-03: the first screen after the flows above: what to do, who owes what, the year."""
    go(ui, "Overview")
    ui.see("Outstanding", "Overdue", "Received in", "Month by month", "Outstanding by client", "EXAMPLE TECHNOLOGIES LTD")
    ui.shot("overview")
    ui.js(
        'const m = [...document.querySelectorAll("[aria-label=Months] li")].pop();'
        ' m.dispatchEvent(new MouseEvent("mouseover", {bubbles: true})); await wait(200);'
        ' return m.getAttribute("aria-label")'
    )
    ui.js('await click("Show as a table"); await until(() => text().includes("Show as a chart")); return true')
    ui.see("December")
    ui.shot("table")
    ui.js('await click("Show as a chart"); return true')


@flow
def invoice_correct(ui):
    """PAY-09, PAY-07: unlock a sent invoice to fix it, and cancel another, each saying why."""
    go(ui, "Invoices")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); await wait(300); return true')
    path = "invoices/acme-studio/2026/ex-04-26.toml"
    ui.check('status = "sent"' in ui.file(path), "EX-04/26 is sent")
    ui.js('await click("PDF EX-04/26 for EXAMPLE TECHNOLOGIES LTD");'
          ' await until(() => document.querySelector("section[aria-label^=PDF] img"), 15000); await click("Details");'
          ' await until(() => !document.querySelector("section[aria-label^=PDF]") && document.querySelector("h2")?.textContent.includes("EX-04/26")); await wait(300); return true')
    ui.js('await click("Unlock to fix it"); await until(() => text().includes("Unlock EX-04/26?")); return true')
    ui.js('await fill("Why", "Wrong hours"); return true')
    ui.shot("unlock")
    ui.js('await click("Unlock"); await until(() => text().includes("Not sent")); await wait(300); return true')
    text = ui.file(path)
    for want in ('status = "issued"', 'event = "unlocked"', 'detail = "Wrong hours"', 'number = "EX-04/26"'):
        ui.check(want in text, f"{want} in the invoice:\n{text}")
    ui.shot("unlocked")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); await wait(300);'
          ' await click("PDF EX-05/26 for EXAMPLE TECHNOLOGIES LTD");'
          ' await until(() => document.querySelector("section[aria-label^=PDF] img"), 15000); await click("Details");'
          ' await until(() => !document.querySelector("section[aria-label^=PDF]") && document.querySelector("h2")?.textContent.includes("EX-05/26")); await wait(300); return true')
    ui.js('await click("Cancel invoice"); await until(() => text().includes("Cancel EX-05/26?"));'
          ' await fill("Why", "Sent twice"); return true')
    ui.shot("cancel")
    ui.js('const d = document.querySelector("[role=dialog]");'
          ' [...d.querySelectorAll("button")].find((b) => b.textContent.trim() === "Cancel invoice").click();'
          ' await until(() => document.querySelector("[aria-label=Status]")?.textContent.includes("Cancelled")); return true')
    text = ui.file("invoices/acme-studio/2026/ex-05-26.toml")
    for want in ('status = "cancelled"', 'event = "cancelled"', 'detail = "Sent twice"'):
        ui.check(want in text, f"{want} in the invoice:\n{text}")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); await until(() => text().includes("Cancelled")); return true')
    ui.shot("list")


@flow
def credit_note(ui):
    """PAY-10, PAY-11: a credit note from a sent invoice, sent, lowers what it's owed."""
    go(ui, "Invoices")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); await wait(300); return true')
    ui.js('await click("PDF EX-03/26 for EXAMPLE TECHNOLOGIES LTD");'
          ' await until(() => document.querySelector("section[aria-label^=PDF] img"), 15000); await click("Details");'
          ' await until(() => !document.querySelector("section[aria-label^=PDF]") && document.querySelector("h2")?.textContent.includes("EX-03/26")); await wait(300); return true')
    ui.js('await click("Make a credit note"); await until(() => text().includes("Draft credit note")); await wait(300); return true')
    ui.see("Corrects EX-03/26")
    ui.js('await fill("Amount of line 1", "100"); await wait(400);'
          ' await click("Save"); await until(() => button("Save").disabled); return true')
    ui.shot("draft")
    ui.js('await click("Send");' + in_dialog("I sent it myself")
          + ' await until(() => document.querySelector("[aria-label=Status]")?.textContent.includes("Sent"), 15000); await wait(300); return true')
    text = ui.file("invoices/acme-studio/2026/ex-06-26.toml")
    for want in ('kind = "credit_note"', 'credits = "EX-03/26"', 'number = "EX-06/26"', 'status = "sent"', "amount = 10000"):
        ui.check(want in text, f"{want} in the credit note:\n{text}")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); await until(() => text().includes("Credit note")); return true')
    ui.see("−100.00 EUR", "150.00 EUR outstanding")
    ui.shot("list")


@flow
def quotes(ui):
    """QUOTE-02, QUOTE-04 to QUOTE-07: a quote is made, emailed with its own template and number,
    accepted, and turned into an invoice draft that opens in Invoices."""
    before = len(ui.smtp.mails)
    go(ui, "Quotes")
    ui.see("No quotes yet.")
    ui.shot("no quotes")
    ui.js('await click("New quote"); await until(() => text().includes("Draft quote")); return true')
    ui.js('await pick("Client", "EXAMPLE TECHNOLOGIES LTD"); await wait(300);'
          ' await click("Add line"); await fill("Description of line 1", "Website redesign");'
          ' await fill("Amount of line 1", "1500");'
          ' await until(() => document.querySelector("[aria-label=Total]").textContent === "1,500.00 EUR"); return true')
    ui.js('const more = document.querySelector("[aria-controls=inv-more]");'
          ' if (more.getAttribute("aria-expanded") !== "true") more.click();'
          ' await until(() => field("Valid until")); return true')
    valid = TODAY + datetime.timedelta(days=30)
    ui.see("Draft quote", f"{valid.day} {valid:%b %Y}, 30 days on")
    ui.not_see("Due date")
    ui.shot("draft quote")
    ui.js('await click("Save"); await until(() => button("Save").disabled); return true')
    ui.js('await click("Send"); await until(() => field("Subject")?.value, 15000); return true')
    ui.see("Send Q-01/2026", "saved with your quotes")
    ui.check(ui.js('return field("Subject").value') == "Quote Q-01/2026 from ACME STUDIO DOO",
             ui.js('return field("Subject").value'))
    ui.shot("send quote")
    ui.js(in_dialog("Send email") + ' await until(() => text().includes("Emailed to"), 15000); return true')
    mail = ui.smtp.mails[-1] if len(ui.smtp.mails) > before else {}
    data = mail.get("data", "")
    ui.check('filename="q-01-2026.pdf"' in data and "valid until" in data, f"the quote and its PDF:\n{data[:1500]}")
    files = list((ui.vault / "quotes").glob("*.toml"))
    listing = sorted(str(f.relative_to(ui.vault)) for f in ui.vault.rglob("*.toml"))
    ui.check(len(files) == 1, f"one quote file: {files}; the vault has {listing}")
    text = files[0].read_text()
    for want in ('kind = "quote"', 'number = "Q-01/2026"', 'status = "sent"', f'valid_until = "{valid}"'):
        ui.check(want in text, f"{want} in the quote:\n{text}")
    pdf = ui.vault / "output/acme-studio/quotes/2026/q-01-2026.pdf"
    ui.check(pdf.is_file() and pdf.read_bytes().startswith(b"%PDF-"), f"the PDF at {pdf}")
    ui.see("Q-01/2026", "Sent, so it can't be changed", "Mark accepted", "Mark declined")
    ui.not_see("Mark as paid", "Send a reminder", "Make a credit note")
    ui.shot("sent quote")
    ui.js('await click("PDF"); await until(() => document.querySelector("section[aria-label^=PDF] img"), 15000); return true')
    ui.shot("quote pdf")
    ui.js('await click("Back"); await until(() => !document.querySelector("section[aria-label^=PDF]")); await wait(300); return true')
    ui.js('await click("Mark accepted"); await until(() => document.querySelector("[aria-label=Status]").textContent.includes("Accepted")); return true')
    ui.check('status = "accepted"' in files[0].read_text(), "accepted in the file")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(400); return true')
    ui.see("Q-01/2026", "EXAMPLE TECHNOLOGIES LTD", "1,500.00 EUR", "Accepted", f"Until {valid.day} {valid:%b %Y}")
    ui.shot("quotes list")
    # QUOTE-06: Make invoice opens the invoice draft in Invoices.
    ui.js('if (!text().includes("Mark declined")) {'
          '  const t = button("More for Q-01/2026 for EXAMPLE TECHNOLOGIES LTD");'
          '  t.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, button: 0, pointerType: "mouse" }));'
          '  t.dispatchEvent(new PointerEvent("pointerup", { bubbles: true, button: 0, pointerType: "mouse" }));'
          '  const item = await until(() => [...document.querySelectorAll("[role=menuitem]")].find((m) => m.textContent.includes("Details")));'
          '  await click(item); }'
          ' await until(() => text().includes("Mark declined")); return true')
    ui.js('await click("Make invoice"); await until(() => text().includes("From quote Q-01/2026"), 15000); return true')
    ui.see("Draft invoice", "From quote Q-01/2026", "1,500.00 EUR")
    ui.shot("invoice from quote")
    drafts = [p for p in (ui.vault / "drafts").glob("*.toml") if 'quote = "Q-01/2026"' in p.read_text()]
    ui.check(len(drafts) == 1, "the draft names its quote")
    quote = files[0].read_text()
    ui.check('status = "invoiced"' in quote and 'event = "invoiced"' in quote, quote)
    # Leave the vault as the flows after this expect it: no extra draft.
    ui.js('return await window.__TAURI_INTERNALS__.invoke("delete_invoice_draft",'
          f' {{ path: "drafts/{drafts[0].name}" }})')
    go(ui, "Overview")

@flow
def client_language(ui):
    """LANG-01, LANG-07: a client gets Serbian and their own formats in the client form, which shows
    how they print; their invoice's PDF is then in Serbian. Put back after, for the flows that follow."""
    nordwind = next(p for p in (ui.vault / "clients").glob("*.toml") if "Nordwind" in p.read_text())

    def edit():
        go(ui, "Clients")
        ui.js('await click("Edit Nordwind Čelik GmbH"); await until(() => field("Name"));'
              ' const d = document.querySelector("main details"); if (!d.open) d.querySelector("summary").click();'
              ' await wait(300); return true')

    edit()
    ui.js('await pick("Language", "Serbian (Latin)"); await fill("Date format", "DD.MM.YYYY.");'
          ' await fill("Number format", "1.234,56");'
          ' await until(() => text().includes("Prints 1.450,00 EUR")); return true')
    ui.see(f"Prints {TODAY:%d.%m.%Y}.")
    ui.js('document.querySelector("[aria-label=\'Language\']")?.scrollIntoView({block: "center"}); await wait(200); return true')
    ui.shot("client language")
    ui.js('await fill("Number format", "12,34"); await until(() => text().includes("Not a number format")); return true')
    ui.shot("number format mistake")
    ui.js('await fill("Number format", "1.234,56"); await wait(300);'
          ' await click("Save"); await until(() => button("Save").disabled); return true')
    text = nordwind.read_text()
    for want in ('language = "sr"', 'date_format = "DD.MM.YYYY."', 'number_format = "1.234,56"'):
        ui.check(want in text, f"{want} in the client:\n{text}")

    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(400); return true')
    ui.js('await menu("More for Nordwind Čelik GmbH", "New invoice");'
          ' await until(() => text().includes("Draft invoice")); await click("Add line");'
          ' await fill("Description of line 1", "Konsultacije"); await fill("Amount of line 1", "1450");'
          ' await wait(400); await click("Save"); await until(() => button("Save").disabled); return true')
    ui.js('await click("PDF"); await until(() => document.querySelector("section[aria-label^=PDF] img"), 15000);'
          ' const img = document.querySelector("section[aria-label^=PDF] img"); await until(() => img.complete && img.naturalWidth > 0);'
          ' return true')
    ui.shot("serbian pdf")
    ui.js('await click("Back"); await until(() => !document.querySelector("section[aria-label^=PDF]")); await wait(300); return true')
    ui.js('await click("Delete draft");' + in_dialog("Delete draft") + ' await until(() => button("New invoice")); return true')

    edit()
    ui.js('await pick("Language", "Your default"); await fill("Date format", ""); await fill("Number format", "");'
          ' await wait(300); await click("Save"); await until(() => button("Save").disabled); return true')
    ui.check("language" not in nordwind.read_text(), nordwind.read_text())
    go(ui, "Overview")


@flow
def language_settings(ui):
    """LANG-08 to LANG-10: Settings → Languages sets the vault's number format, changes an English
    word (the PDF prints it), adds German, then puts everything back for the flows that follow."""
    go(ui, "Settings")
    ui.js('await click("Languages"); await until(() => field("Number format")); return true')
    ui.see("Defaults", "English", "Serbian (Latin)", "Built in")
    ui.js('await fill("Number format", "1.234,56"); await until(() => text().includes("Prints 1.450,00 EUR")); return true')
    ui.shot("defaults")
    ui.js('await click("Save"); await until(() => ![...document.querySelectorAll("button")].some((b) => nameOf(b) === "Save")); return true')
    ui.check('number_format = "1.234,56"' in ui.file("vault.toml"), ui.file("vault.toml"))
    ui.js('await fill("Number format", "1,234.56"); await wait(300);'
          ' await click("Save"); await until(() => ![...document.querySelectorAll("button")].some((b) => nameOf(b) === "Save")); return true')

    # LANG-09: a built-in word; a blank one keeps the built-in, shown as its placeholder.
    ui.js('await click("Edit words English"); await until(() => field("To (the client)")); return true')
    ui.see("Invoice, quote and credit note", "Statement", "Prints in capitals.")
    ui.js('await fill("To (the client)", "Bill to"); await wait(200); return true')
    ui.shot("english words")
    ui.js('await click("Save"); await until(() => button("Add language")); return true')
    ui.check(ui.file("templates/pdf/labels/en.toml") == 'to = "Bill to"\n', ui.file("templates/pdf/labels/en.toml"))
    ui.see("Built in, words changed in en.toml")

    # LANG-10: a language of the user's own.
    ui.js('await click("Add language"); await until(() => field("Language code"));'
          ' await fill("Language code", "Deutsch!");' + in_dialog("Add") +
          ' await until(() => text().includes("isn\'t a language code")); return true')
    ui.shot("bad code")
    ui.js('await fill("Language code", "de");' + in_dialog("Add") +
          ' await until(() => field("Invoice title")); await fill("Invoice title", "RECHNUNG"); await wait(200);'
          ' await click("Save"); await until(() => button("Add language")); return true')
    ui.check(ui.file("templates/pdf/labels/de.toml") == 'invoice = "RECHNUNG"\n', ui.file("templates/pdf/labels/de.toml"))
    ui.see("German", "Words from de.toml")
    ui.shot("languages")

    # Back as they were: German deleted, English's own words again.
    ui.js('await click("Edit words German"); await until(() => button("Delete language"));'
          ' await click("Delete language");' + in_dialog("Delete") + ' await until(() => button("Add language")); return true')
    ui.js('await click("Edit words English"); await until(() => button("Use built-in words"));'
          ' await click("Use built-in words");' + in_dialog("Use built-in words") +
          ' await until(() => button("Add language")); return true')
    for name in ("en", "de"):
        ui.check(not (ui.vault / f"templates/pdf/labels/{name}.toml").exists(), f"{name}.toml is gone")
    ui.not_see("German")
    go(ui, "Overview")


@flow
def vat_limit(ui):
    """TAX-08, TAX-16, TAX-18, TAX-19: Serbia's limit from the company (payments received, last 12 months),
    then on Overview, with an EUR payment's RSD added from the invoice."""
    go(ui, "Companies")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); await wait(300); return true')
    ui.js('await click("Edit ACME STUDIO DOO"); await until(() => field("Name").value === "ACME STUDIO DOO");'
          ' document.getElementById("c-tax").scrollIntoView(); await wait(300); return true')
    # TAX-19: optional; none watched until one is added, and the form says so.
    ui.see("Use the limit for Serbia", "8,000,000.00 RSD, last 12 months, payments received", "No VAT limit watched")
    ui.shot("no limit yet")
    ui.js('await click("Use the limit for Serbia"); await until(() => field("Amount")?.value); await wait(200); return true')
    ui.not_see("No VAT limit watched")
    ui.shot("company limits")
    ui.js('await click("Save"); await until(() => button("Save").disabled); return true')
    text = ui.file("identities/acme-studio/identity.toml")
    for want in ("[[tax_thresholds]]", "amount = 800000000", 'currency = "RSD"', 'window = "rolling"', 'basis = "paid"'):
        ui.check(want in text, f"{want} in the company:\n{text}")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); return true')
    go(ui, "Overview")
    ui.see("VAT threshold", "of 8,000,000.00 RSD", "Last 12 months", "payments received")
    ui.shot("overview")
    # Services abroad don't count here (their code says so), so nothing is missing. What arrived
    # can still be added to an EUR payment: from the paid invoice's payments.
    ui.js('await press("o", {metaKey: true}, window); await until(() => document.querySelector("[data-palette] [role=combobox]"));'
          ' await fill(document.querySelector("[data-palette] [role=combobox]"), "EX-02/26"); await wait(300);'
          ' await press("Enter", {}, document.querySelector("[data-palette] [role=combobox]"));'
          ' await until(() => text().includes("Paid in full"), 10000); return true')
    ui.js('[...document.querySelectorAll("button")].find((b) => b.textContent.trim() === "Add what arrived").click();'
          ' await until(() => field("Arrived in RSD")); await fill("Arrived in RSD", "4685.50");'
          ' await click("Save"); await until(() => text().includes("4,685.50 RSD arrived"), 10000); return true')
    ui.shot("payment arrived")
    text = ui.file("invoices/acme-studio/2026/ex-02-26.toml")
    for want in ("received = 468550", 'received_currency = "RSD"', 'event = "received"'):
        ui.check(want in text, f"{want} in the invoice:\n{text}")


@flow
def email_templates(ui):
    """MAIL-11, MAIL-12, PH-09, PH-10: the invoice email changed in Settings with placeholders from
    "/" and from the label's list, previewed from the latest invoice, saved to the vault."""
    # MAIL-16: the palette's "Email templates" opens the Email tab at its Templates section.
    ui.js('await press("k", {metaKey: true}, window); const q = await until(() => document.querySelector("[data-palette] [role=combobox]"));'
          ' await fill(q, "Email templates"); await wait(300); await press("Enter", {}, q);'
          ' await until(() => button("Edit Invoice email")); await wait(400); return true')
    at = ui.js('const h = [...document.querySelectorAll("h3")].find((e) => e.textContent.trim() === "Templates");'
               ' const tab = document.querySelector("[role=tab][aria-selected=true]")?.textContent.trim();'
               ' const r = h?.getBoundingClientRect(); return {tab, top: r ? Math.round(r.top) : null, h: innerHeight,'
               ' accounts: !!document.querySelector("#email-accounts")}')
    ui.check(at["tab"] == "Email" and at["top"] is not None and 0 <= at["top"] < at["h"] and at["accounts"],
             f"Email templates opens the Email tab with Templates in view, Accounts above: {at}")
    ui.shot("list")
    ui.js('await click("Edit Invoice email"); await until(() => field("Subject")); return true')
    ui.js('const s = field("Subject"); s.focus(); s.setSelectionRange(s.value.length, s.value.length);'
          ' await type(s, " for /client.n"); await until(() => document.querySelector("[role=listbox]")); return true')
    ui.shot("slash")
    ui.js('await press("Enter", {}, field("Subject")); await until(() => !document.querySelector("[role=listbox]")); return true')
    ui.check(ui.js('return field("Subject").value').endswith("for {{client.name}}"), "/ put {{client.name}} in the subject")
    # Space keeps the text: "07/09" stays as typed.
    ui.js('const m = field("Message"); m.focus(); m.setSelectionRange(m.value.length, m.value.length);'
          ' await type(m, " Paid by 07/09 "); return true')
    ui.check(ui.js('return !document.querySelector("[role=listbox]") && field("Message").value.endsWith("Paid by 07/09 ")'),
             "a date with a slash stays as typed")
    # The list opens at the "/", under its line, like an editor's autocomplete: here after "Hello,".
    at = ui.js("""const m = field("Message"); const i = m.value.indexOf("\\n"); m.focus(); m.setSelectionRange(i, i);
        await type(m, "/"); await until(() => document.querySelector("[role=listbox]")); await wait(200);
        const f = m.getBoundingClientRect(), l = document.querySelector("[role=listbox]").closest("[data-slot=popover-content]").getBoundingClientRect();
        const lh = parseFloat(getComputedStyle(m).lineHeight), pt = parseFloat(getComputedStyle(m).paddingTop);
        return {fromLeft: l.left - f.left, belowLine: l.top - (f.top + pt + lh), fieldBottom: f.bottom - l.top}""")
    ui.check(40 < at["fromLeft"] < 90 and -2 <= at["belowLine"] <= 12 and at["fieldBottom"] > 20,
             f"the list opens at the slash, under its line, not under the field: {at}")
    ui.shot("at the caret")
    ui.js('await press("Escape", {}, field("Message")); const m = field("Message"); const i = m.value.indexOf("/\\n");'
          ' m.setRangeText("", i, i + 1); m.dispatchEvent(new Event("input", {bubbles: true}));'
          ' m.setSelectionRange(m.value.length, m.value.length); await wait(100); return true')
    ui.js('await click("Add a placeholder to Message"); await until(() => document.querySelector("[data-slot=command-input]"));'
          ' await fill(document.querySelector("[data-slot=command-input]"), "due"); await wait(200);'
          ' await click([...document.querySelectorAll("[data-slot=command-item]")].find((o) => o.textContent.includes("invoice.due_date")));'
          ' await until(() => field("Message").value.includes("07/09 {{invoice.due_date}}")); return true')
    ui.js('await until(() => text().includes("Filled in from"), 10000); return true')
    ui.see("Preview", "Subject:", "for EXAMPLE TECHNOLOGIES LTD")
    ui.shot("edited")
    ui.js('await click("Save"); await until(() => text().includes("Saved. The next emails use it.")); return true')
    saved = ui.file("templates/email/default.md")
    for want in ('subject = "Invoice {{invoice.number}} from {{identity.name}} for {{client.name}}"',
                 "Paid by 07/09 {{invoice.due_date}}"):
        ui.check(want in saved, f"{want} in the template:\n{saved}")
    ui.see("Use the app's")



@flow
def email_signature(ui):
    """MAIL-15: the company's email signature in Markdown, the logo put on a line of it with "/",
    and the email has the logo there, under the message, not at the top."""
    import struct, zlib
    def png(w, h, rgb):
        rows = b"".join(b"\0" + bytes(rgb) * w for _ in range(h))
        chunk = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
        return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))
    folder = ui.vault / "identities" / "acme-studio"
    (folder / "logo.png").write_bytes(png(120, 32, (40, 90, 200)))
    company = folder / "identity.toml"
    text = company.read_text()
    if "\nlogo = " not in text:
        company.write_text(text.replace('display_name = "Acme Studio"\n', 'display_name = "Acme Studio"\nlogo = "logo.png"\n', 1))
    go(ui, "Companies")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); return true')
    ui.js('await click("Edit ACME STUDIO DOO"); await until(() => field("Email signature")); return true')
    ui.js('const s = field("Email signature"); s.scrollIntoView({block: "center"}); s.focus();'
          ' await fill(s, "**Jane Doe**\\nAcme Studio\\n"); s.setSelectionRange(s.value.length, s.value.length);'
          ' await type(s, "/lo"); await until(() => document.querySelector("[role=listbox]")); await wait(200); return true')
    ui.see("{{logo}}", "The logo")
    ui.shot("signature")
    ui.js('await press("Enter", {}, field("Email signature")); await until(() => field("Email signature").value.endsWith("{{logo}}")); return true')
    ui.js('await click("Save"); await until(() => button("Save").disabled); return true')
    saved = company.read_text()
    ui.check("{{logo}}" in saved and "**Jane Doe**" in saved, f"the signature in the company:\n{saved}")
    html = ui.js('return (await window.__TAURI_INTERNALS__.invoke("email_template_preview",'
                 ' {draft: {subject: "Invoice", body: "Hello there"}, invoice: null})).html')
    logo, hello = html.find("<img"), html.find("Hello there")
    ui.check(hello >= 0 and logo > hello and html.count("<img") == 1 and "<strong>Jane Doe</strong>" in html,
             f"the logo in the signature, under the message, once: {html[:600]}")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); return true')
    go(ui, "Settings")
    ui.js('await click("Email"); await until(() => button("Edit Invoice email")); await click("Edit Invoice email");'
          ' await until(() => text().includes("Filled in from"), 10000); await wait(500); return true')
    ui.shot("preview")

@flow
def appearance(ui):
    """APP-01: dark from Settings applies at once and is kept in this computer's config."""
    go(ui, "Settings")
    ui.js('await click("Appearance"); await until(() => field("Theme")); return true')
    ui.js('await pick("Theme", "Dark");'
          ' await until(() => document.documentElement.classList.contains("dark")); return true')
    ui.check('appearance = "dark"' in ui.config(), "dark in the app config")
    ui.js('await pick("Theme", "Light");'
          ' await until(() => !document.documentElement.classList.contains("dark")); return true')
    ui.js('await pick("Theme", "System"); await wait(300); return true')
    ui.check("appearance" not in ui.config(), "system is the default, not written")


@flow
def schedule_ask(ui):
    """SCHED-12: a quantity asked when billing: the next week made with the quantity typed."""
    name = "EXAMPLE TECHNOLOGIES LTD, weekly"
    go(ui, "Schedules")
    ui.js(f'await click("Edit {name}"); await until(() => field("Quantity")); return true')
    ui.js('await click(field("Ask when billing")); await wait(200);'
          ' await click("Save"); await until(() => !document.querySelector("[aria-label=\'Unsaved changes\']")); return true')
    ui.check('quantity = "ask"' in ui.file("schedules/example-tech-weekly.toml"), "ask in the schedule")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); await wait(300); return true')
    ui.js(f'await menu("More for {name}", "Make the next one now");'
          ' await until(() => text().includes("Make 1 draft")); return true')
    ui.js('const f = document.querySelector("[aria-label^=\'Software Development Services, \']");'
          ' f.focus(); f.value = "2"; f.dispatchEvent(new Event("input", { bubbles: true })); await wait(200); return true')
    ui.shot("bill")
    # One draft opens straight away.
    ui.js('await click("Make 1 draft"); await until(() => text().includes("Draft invoice"), 15000); await wait(300); return true')
    ui.shot("draft")
    drafts = [p.read_text() for p in (ui.vault / "drafts").rglob("*.toml")]
    week = [d for d in drafts if 'start = "2026-12-07"' in d and 'schedule = "example-tech-weekly"' in d]
    ui.check(len(week) == 1 and "quantity = 2" in week[0], f"the week of 7 Dec with quantity 2: {week}")


@flow
def reminder(ui):
    """REMIND-01, REMIND-02: a reminder about a late invoice goes with its PDF and is in its history."""
    go(ui, "Invoices")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); await wait(200); return true')
    ui.js('await click("PDF AS-37/2026 for EXAMPLE TECHNOLOGIES LTD");'
          ' await until(() => document.querySelector("section[aria-label^=PDF] img"), 15000);'
          ' await click("Details"); await until(() => !document.querySelector("section[aria-label^=PDF]")); await wait(300); return true')
    ui.js('await click("Send a reminder"); await until(() => field("Subject")?.value.startsWith("Reminder:"), 15000); return true')
    ui.see("Remind about AS-37/2026", "Send reminder")
    ui.shot("dialog")
    before = len(ui.smtp.mails)
    ui.js('await click("Send reminder"); await until(() => text().includes("1 reminder sent"), 30000); return true')
    ui.see("Reminder sent to")
    ui.shot("sent")
    ui.check(len(ui.smtp.mails) == before + 1, "one email went")
    data = ui.smtp.mails[-1].get("data", "") if ui.smtp.mails else ""
    ui.check("Reminder: invoice AS-37/2026" in data and "application/pdf" in data, "the reminder with the PDF")
    text = ui.file("invoices/acme-studio/2026/as-37-2026.toml")
    ui.check('event = "reminded"' in text and "Reminder 1. To " in text, f"in the history:\n{text}")


@flow
def sync_conflict(ui):
    """EXP-04: a copy a sync service left beside a client, compared and resolved from Overview."""
    original = ui.vault / "clients/example-tech.toml"
    mine = original.read_text()
    (ui.vault / "clients/example-tech 2.toml").write_text(mine.replace("EXAMPLE TECHNOLOGIES LTD", "EXAMPLE TECH LTD"))
    go(ui, "Overview")
    ui.js('await until(() => text().includes("Sync conflicts"), 10000); return true')
    ui.shot("overview")
    ui.js('await click("Compare clients/example-tech.toml"); await until(() => field("The copy")?.value.includes("EXAMPLE TECH LTD"), 10000); return true')
    ui.shot("compare")
    ui.js('await click("Keep this file"); await until(() => !text().includes("Sync conflicts"), 10000); return true')
    ui.check(not (ui.vault / "clients/example-tech 2.toml").exists(), "the copy went to the trash")
    ui.check(original.read_text() == mine, "this file kept as it was")


@flow
def backup_restore(ui):
    """EXP-01, EXP-03: invoices as CSV, a backup, and the backup restored and opened as the vault."""
    out = ui.vault.parent / "exports"
    out.mkdir(exist_ok=True)
    csv = ui.js('return await window.__TAURI_INTERNALS__.invoke("export_invoices_csv",'
                f' {{ from: "2026-01-01", to: "2026-12-31", folder: {str(out)!r} }})')
    rows = open(csv, encoding="utf-8").read().splitlines()
    ui.check(rows[0].startswith("number,kind,company,client") and any("AS-37/2026" in r for r in rows), f"the CSV: {rows[:3]}")
    zip_path = ui.js(f'return await window.__TAURI_INTERNALS__.invoke("backup_vault", {{ folder: {str(out)!r} }})')
    import zipfile
    names = zipfile.ZipFile(zip_path).namelist()
    ui.check("vault.toml" in names and not any(n.startswith(".duly") for n in names), f"the backup: {names[:5]}")
    into = ui.vault.parent / "restored"
    r = ui.js('return await window.__TAURI_INTERNALS__.invoke("restore_backup",'
              f' {{ zip: {zip_path!r}, folder: {str(into)!r} }})')
    ui.check(r.get("result") == "ready", f"restored and opened: {r}")
    ui.check((into / "clients/example-tech.toml").read_text() == (ui.vault / "clients/example-tech.toml").read_text(), "same client")
    go(ui, "Settings")
    ui.js('await click("Export"); await wait(300); return true')
    ui.shot("export")


@flow
def agents(ui):
    """AGENT-01..08: agents turned on for the open vault, the command installed, Claude Code
    connected; the command prepares a draft and Settings lists it under recent activity. The
    guard hook asks before an edit in the vault, once per session; the switch removes it; a vault
    agents may edit isn't asked about."""
    import os
    import subprocess
    from pathlib import Path
    tmp = ui.vault.parent
    home = tmp / "home"
    go(ui, "Settings")
    ui.js('await click("Agents"); await until(() => field("MCP server")); return true')
    ui.shot("off")
    view = ui.js('return await window.__TAURI_INTERNALS__.invoke("agents_settings")')
    vault = view["vaults"][0]
    ui.js('await click(field("MCP server"));'
          f' await until(() => !field({json.dumps(vault["name"])}).disabled); return true')
    ui.js(f'await pick({json.dumps(vault["name"])}, "Read and prepare drafts"); await wait(300); return true')
    ui.check("enabled = true" in ui.config() and 'access = "drafts"' in ui.config(), "on, with drafts, in the app config")
    # The command sits under Advanced, closed until opened.
    ui.check(ui.js('return document.querySelector("details")?.open') is False, "Advanced starts closed")
    ui.js('await click("Advanced"); await wait(200); return true')
    ui.js('await click("Install the command"); await until(() => text().includes("Installed at")); return true')
    link = home / ".local/bin/duly"
    ui.check(link.is_symlink() and Path(os.path.realpath(link)).name in ("Duly", "duly"), "the command runs this app")
    ui.js('await click("Connect Claude Code"); await until(() => button("Disconnect Claude Code")); return true')
    claude = json.loads((home / ".claude.json").read_text())
    ui.check(claude["mcpServers"]["duly"]["args"] == ["mcp"], "Claude Code's entry")
    env = dict(os.environ, AGENT_CONFIG_DIR=str(tmp / "config"))
    out = subprocess.run([str(link), "create-draft", "--client", "example-tech", "--lines",
                          '[{"description": "Code review", "quantity": 2, "rate": 6000}]'],
                         env=env, capture_output=True, text=True, timeout=30)
    ui.check(out.returncode == 0, f"the command made a draft: {out.stderr}")
    path = json.loads(out.stdout)["path"]
    ui.check("Code review" in (Path(vault["path"]) / path).read_text(), "the draft in the vault")
    ui.js('await click("Appearance"); await wait(200); await click("Agents");'
          ' await until(() => text().includes("Prepared a draft for example-tech")); return true')
    ui.js('document.querySelector("[aria-label=\'Recent agent activity\']").scrollIntoView(); await wait(300); return true')
    ui.shot("on")

    # AGENT-05..08: connecting added the guard hook; the real command answers it.
    settings = json.loads((home / ".claude/settings.json").read_text())
    hook = settings["hooks"]["PreToolUse"][-1]["hooks"][0]["command"]
    ui.check(hook.endswith(" guard claude"), f"Claude Code's guard hook: {hook}")
    def guard(event, file, session="e2e"):
        data = json.dumps({"hook_event_name": event, "session_id": session, "tool_name": "Write",
                           "cwd": vault["path"], "tool_input": {"file_path": file}})
        r = subprocess.run([str(link), "guard", "claude"], input=data, env=env,
                           capture_output=True, text=True, timeout=30)
        ui.check(r.returncode == 0, f"the guard never fails: {r.stderr}")
        return r.stdout.strip()
    target = str(Path(vault["path"]) / "clients/new.toml")
    asked = guard("PreToolUse", target)
    ui.check('"ask"' in asked and vault["name"] in asked, f"asked before editing the vault: {asked}")
    ui.check(guard("PreToolUse", str(tmp / "elsewhere.txt")) == "", "other folders aren't asked about")
    guard("PostToolUse", target)
    ui.check(guard("PreToolUse", target) == "", "allowed once, not asked again in the session")
    ui.check('"ask"' in guard("PreToolUse", target, "other"), "another session is asked")
    ui.js('await click("Appearance"); await wait(200); await click("Agents");'
          ' await until(() => text().includes("You allowed Claude Code")); return true')
    ui.check(ui.js('return field("Ask before Claude Code edits vault files").getAttribute("aria-checked")') == "true",
             "the switch shows the hook")
    ui.check("Never edit the vault" in ui.js('return field("What agents are told").value'), "what agents are told")
    ui.js('field("Ask before Claude Code edits vault files").scrollIntoView({block: "center"}); await wait(300); return true')
    ui.shot("guard")
    ui.js('await click(field("Ask before Claude Code edits vault files"));'
          ' await until(() => field("Ask before Claude Code edits vault files").getAttribute("aria-checked") === "false");'
          ' return true')
    after = json.loads((home / ".claude/settings.json").read_text())
    ui.check("hooks" not in after, f"the switch removed the hook: {after}")
    ui.js(f'await pick({json.dumps(vault["name"])}, "Read, drafts and edit files"); await wait(300); return true')
    ui.check('access = "files"' in ui.config(), "edit files, in the app config")
    ui.check(guard("PreToolUse", target, "fourth") == "", "a vault agents may edit isn't asked about")

    # AGENT-09: the terminal command. Granting refuses without a person; taking away doesn't ask,
    # and the running app keeps the change when it saves its own settings and shows it.
    def duly(*args):
        return subprocess.run([str(link), *args], env=env, capture_output=True, text=True,
                              timeout=30, stdin=subprocess.DEVNULL)
    refused = duly("agents", "allow", str(tmp / "elsewhere"), "--access", "drafts")
    ui.check(refused.returncode == 1, f"allowing from a pipe is refused: {refused.stderr}")
    gone = duly("agents", "remove", vault["path"])
    ui.check(gone.returncode == 0 and 'access = "files"' not in ui.config(), f"removed from the terminal: {gone.stdout}")
    ui.js('await click("Appearance"); await until(() => field("Theme")); await pick("Theme", "Dark"); await wait(300); return true')
    ui.check('access = "files"' not in ui.config() and 'appearance = "dark"' in ui.config(),
             f"the app's own save keeps the terminal's change: {ui.config()}")
    ui.js('await pick("Theme", "System"); await wait(300); await click("Agents"); await wait(300); return true')
    ui.check(ui.js(f'return field({json.dumps(vault["name"])}).textContent.trim()') == "Not allowed",
             f"Settings shows it: {ui.js(f'return field({json.dumps(vault["name"])}).textContent.trim()')}")

    # AGENT-11: a duly installed on its own (here a stand-in answering --version) is shown, and
    # the app offers no install over it.
    link.unlink()
    link.write_text("#!/bin/sh\necho 'duly 9.9.9'\n")
    link.chmod(0o755)
    ui.js('await click("Appearance"); await wait(200); await click("Agents"); await until(() => field("MCP server"));'
          ' await until(() => document.querySelector("details"));'
          ' if (!document.querySelector("details").open) await click("Advanced");'
          ' await until(() => text().includes("installed on its own")); return true')
    ui.check("duly 9.9.9, installed on its own" in ui.text() and not ui.js('return [...document.querySelectorAll("button")].some((b) => b.textContent.trim() === "Install the command")'),
             "Settings shows the standalone duly, with no install over it")
    ui.js('[...document.querySelectorAll("h3")].find((h) => h.textContent.trim() === "The duly command")'
          '.scrollIntoView({block: "center"}); await wait(300); return true')
    ui.shot("standalone")
    # Left as the next flows expect it: the vault allowed to edit files.
    ui.js(f'await pick({json.dumps(vault["name"])}, "Read, drafts and edit files"); await wait(300); return true')
    for _ in range(50):  # written when the save lands, sometimes after a busy moment
        if 'access = "files"' in ui.config():
            break
        __import__("time").sleep(0.1)
    ui.check('access = "files"' in ui.config(), "allowed again for the next flows")


@flow
def history(ui):
    """HIST-01..05: history kept for the open vault, outside it; a change in the app and one by
    hand, each in words; pushed to a repository named; stopping asks to keep or delete."""
    import subprocess
    from pathlib import Path
    tmp = ui.vault.parent
    vault = Path(ui.js('return (await window.__TAURI_INTERNALS__.invoke("agents_settings")).vaults[0].path'))
    go(ui, "Settings")
    ui.js('await click("Vault"); await until(() => button("Keep history")); return true')
    ui.js('await click("Keep history"); await until(() => text().includes("History started")); return true')
    ui.check(not (vault / ".git").exists(), "no .git in the vault")
    ui.check(any((tmp / "config" / "history").glob("*.git")), "the history is in the app's folder")
    # A change in the app.
    go(ui, "Services")
    ui.js('await click("New service"); await until(() => field("Name")); return true')
    ui.js('await fill("Name", "Hosting"); await fill("Rate", "20"); await pick("Currency", "EUR"); return true')
    ui.js('await click("Save"); await until(() => button("Save").disabled); return true')
    # A change by hand.
    client = vault / "clients/example-tech.toml"
    client.write_text(client.read_text() + "\n# agreed by phone\n")
    go(ui, "Settings")
    ui.js('await click("Vault");'
          ' await until(() => text().includes("Changed outside the app: Client example-tech changed"), 8000);'
          ' return true')
    ui.see("Services changed")
    remote = tmp / "remote.git"
    subprocess.run(["git", "init", "--bare", "--quiet", str(remote)], check=True)
    ui.js(f'await fill("Push to", {json.dumps(str(remote))}); await click("Save repository");'
          ' await until(() => !button("Push now").disabled); await click("Push now");'
          ' await until(() => text().includes("Pushed 20")); return true')
    log = subprocess.run(["git", "--git-dir", str(remote), "log", "--format=%s", "main"],
                         capture_output=True, text=True).stdout
    ui.check("History started" in log and "Services changed" in log, f"pushed: {log}")
    ui.js('document.querySelector("[aria-label=\'Recent changes\']").scrollIntoView({ block: "center" }); await wait(300); return true')
    ui.shot("kept")
    ui.js('await click("Stop keeping history"); await until(() => button("Delete it")); return true')
    ui.shot("stop")
    ui.js('await click("Delete it"); await until(() => button("Keep history")); return true')
    ui.check(not any((tmp / "config" / "history").glob("*.git")), "deleted")



@flow
def agent_import(ui):
    """IMP-07, IMP-08: an agent adds a client, checks an export turned into the import CSV and
    imports it with the command; each step is one entry in the vault's history."""
    import os
    import subprocess
    from pathlib import Path
    tmp = ui.vault.parent
    vault = Path(ui.js('return (await window.__TAURI_INTERNALS__.invoke("agents_settings")).vaults[0].path'))
    app = Path(__file__).resolve().parent.parent / "src-tauri" / "target" / "e2e-app" / "Duly"
    env = dict(os.environ, AGENT_CONFIG_DIR=str(tmp / "config"))
    run = lambda *args: subprocess.run([str(app), *args], env=env, capture_output=True, text=True, timeout=60)
    go(ui, "Settings")
    ui.js('await click("Vault"); await until(() => button("Keep history") || button("Stop keeping history")); return true')
    if ui.js('return !!button("Keep history")'):
        ui.js('await click("Keep history"); await until(() => text().includes("History started")); return true')
    ui.check("enabled = true" in ui.config() and 'access = "files"' in ui.config(), "agents may edit this vault")

    out = run("import-guide")
    ui.check(out.returncode == 0 and "check_import" in out.stdout, f"the guide: {out.stderr}")
    out = run("create-client", "--name", "Northwind Example GmbH", "--country", "DE", "--currency", "EUR",
              "--prefix", "NW")
    ui.check(out.returncode == 0, f"a client added: {out.stderr}")
    export = tmp / "Old app export.csv"
    export.write_text("Client,Invoice,Price,Currency,Issue Date,Paid,Description\n"
                      "Northwind Example GmbH,,1200.00,EUR,2026-03-02,2026-03-20,Workshop\n"
                      "Northwind Example GmbH,,850.50,EUR,2026-04-01,,Support, April\n"
                      "\"Northwind Example GmbH\",,99.00,EUR,2026-04-15,yes,\"Licence, one seat\"\n")
    out = run("check-import", "--file", str(export))
    ui.check(out.returncode == 0, f"checked: {out.stderr}")
    summary = json.loads(out.stdout)["summary"]
    ui.check(summary["invoices"] == 2 and summary["left_out"][0]["line"] == 3
             and "needs quotes" in summary["left_out"][0]["problem"], f"an unquoted comma is caught: {summary}")
    export.write_text(export.read_text().replace("Support, April", "\"Support, April\""))
    summary = json.loads(run("check-import", "--file", str(export)).stdout)["summary"]
    ui.check(summary["invoices"] == 3 and summary["paid"] == 2
             and summary["totals"] == [{"currency": "EUR", "total": "2149.50", "invoices": 3}],
             f"totals that match the export: {summary}")
    out = run("import-invoices", "--file", str(export))
    ui.check(out.returncode == 0, f"imported: {out.stderr}")

    ui.js('await click("Agents"); await wait(200); await click("Vault");'
          ' await until(() => text().includes("Agent: Imported 3 invoices from Old app export.csv"), 8000); return true')
    ui.see("Agent: Added client northwind-example-gmbh")
    ui.js('document.querySelector("[aria-label=\'Recent changes\']").scrollIntoView({ block: "center" }); await wait(300); return true')
    ui.shot("history")
    go(ui, "Invoices")
    ui.js('await pick("Client", "Northwind Example GmbH"); await until(() => text().includes("NW-")); return true')
    ui.see("1,200.00 EUR", "850.50 EUR", "99.00 EUR", "Paid")
    ui.shot("invoices")


@flow
def screen_spacing(ui):
    """NAV-18: in every section the space above the first block is the space between blocks."""
    measure = """const main = document.querySelector("main");
        const flow = (k) => { const s = getComputedStyle(k); const r = k.getBoundingClientRect();
            return s.position !== "absolute" && s.position !== "fixed" && r.height > 0; };
        // The screen's blocks: the children of the innermost gap-content wrapper (the page's wrapper
        // holds the screen's root, which holds its blocks).
        const el = [...main.querySelectorAll(".gap-content")].find((g) => !g.querySelector(".gap-content")) ?? main;
        const kids = [...el.children].filter(flow);
        const top = main.getBoundingClientRect().top + main.clientTop;
        const r = kids.map((k) => k.getBoundingClientRect());
        return {first: r[0].top - top, gaps: r.slice(1).map((x, i) => x.top - r[i].bottom),
                in: el.tagName + "." + el.className.split(" ").slice(0, 4).join("."),
                blocks: kids.map((k) => k.tagName + "[" + (k.getAttribute("aria-label") ?? "") + "]")}"""
    for section in ["Overview", "Invoices", "Schedules", "Clients", "Services", "Companies", "Reports"]:
        go(ui, section)
        ui.js("await wait(300); return true")
        m = ui.js(measure)
        ui.check(abs(m["first"] - 32) < 1 and all(abs(g - 32) < 1 for g in m["gaps"]),
                 f"{section}: 32 px above the first block and between blocks: {m}")
        # And under the last one, scrolled to the end: the same 32 px, ? in the corner or not.
        end = ui.js(measure.replace("const top =", "main.scrollTop = 1e6; const top =")
                    .replace("return {first", "const bottom = main.getBoundingClientRect().bottom - main.clientTop;"
                             " return {scrolls: main.scrollHeight > main.clientHeight,"
                             " bottom: bottom - Math.max(...r.map((x) => x.bottom)), first"))
        ui.check(not end["scrolls"] or abs(end["bottom"] - 32) < 1, f"{section}: 32 px under the last block: {end['bottom']}")
        ui.js('document.querySelector("main").scrollTop = 0; return true')
    go(ui, "Invoices")
    ui.shot("invoices")
    # NAV-19: back to a section seen before (or fetched ahead), it draws on the next frame: no
    # blank pane, no spinner.
    for section in ["Overview", "Reports", "Schedules", "Clients", "Invoices"]:
        f = ui.js(f"""button({section!r}).click();
            await new Promise((r) => requestAnimationFrame(() => setTimeout(r, 0)));
            const main = document.querySelector("main");
            return {{text: main.innerText.trim().length, spinner: !!main.querySelector("[role=status]")}}""")
        ui.check(f["text"] > 20 and not f["spinner"], f"{section} draws at once: {f}")
        ui.js("await wait(300); return true")


@flow
def dropdowns(ui):
    """NAV-15: every kind of dropdown starts at its trigger's left edge, at least as wide as it; the
    history pill's halves fill it edge to edge."""
    measure = """const t = TRIGGER; t.scrollIntoView({block: "center"}); await wait(200);
        if (t.getAttribute("aria-haspopup") === "menu") for (const e of ["pointerdown", "pointerup"]) t.dispatchEvent(new PointerEvent(e, {bubbles: true, pointerType: "mouse", button: 0}));
        else await click(t);
        await until(() => document.querySelector(CONTENT)); await wait(300);
        const a = t.getBoundingClientRect(), c = document.querySelector(CONTENT).getBoundingClientRect();
        const s = getComputedStyle(document.querySelector(CONTENT));
        const out = {left: Math.round(c.left - a.left), wider: Math.round(c.width - a.width), pushed: c.right > innerWidth - 12,
                     blur: s.backdropFilter || s.webkitBackdropFilter, fill: s.backgroundColor};
        await press("Escape", {}, document.activeElement); await wait(250); return out"""
    def check(name, trigger, content):
        m = ui.js(measure.replace("TRIGGER", trigger).replace("CONTENT", json.dumps(content)))
        ui.check((abs(m["left"]) <= 1 or m["pushed"]) and m["wider"] >= -1, f"{name} lines up with its trigger: {m}")
        # NAV-20: frosted glass, see-through over a blur.
        see_through = "/ 0." in m["fill"] or m["fill"].startswith("rgba") or m["fill"].startswith("color(")
        ui.check("blur" in (m["blur"] or "") and see_through, f"{name} is glass: {m['blur']}, {m['fill']}")
    # The history pill (a ButtonGroup): each half fills its part to the pill's edge, so its hover
    # highlight does too. A part with its own border or padding-clipped fill leaves a gap.
    pill = ui.js("""const g = document.querySelector("[role=group][aria-label=History]"), gb = g.getBoundingClientRect();
        return [...g.children].map((c) => { const b = c.getBoundingClientRect(), s = getComputedStyle(c);
            return {border: s.borderTopWidth, clip: s.backgroundClip, top: b.top - gb.top, bottom: gb.bottom - b.bottom}; })""")
    ui.check(len(pill) == 2 and all(p["border"] == "0px" and p["clip"] == "border-box" and abs(p["top"]) < 0.5 and abs(p["bottom"]) < 0.5 for p in pill),
             f"back and forward fill the pill, highlight edge to edge: {pill}")
    go(ui, "Invoices")
    check("a Select", 'field("Status")', "[data-slot=select-content]")
    # NAV-22: the highlighted item's fill stands apart from the glass, in both themes. Compared by
    # the OKLCH lightness each fill resolves to.
    lightness = """const probe = (c) => { const d = document.createElement("div"); d.style.color = c; document.body.append(d);
            const v = getComputedStyle(d).color; d.remove(); return v; };
        const L = (c) => { const m = /oklch\\(([\\d.]+)/.exec(probe(c)); return m ? +m[1] : null; };
        const s = getComputedStyle(document.documentElement);
        return {glass: L(s.getPropertyValue("--glass")), item: L(s.getPropertyValue("--menu-highlight") || s.getPropertyValue("--accent"))}"""
    for theme in ("light", "dark"):
        ui.req(theme=theme)
        time.sleep(0.45)
        m = ui.js(lightness)
        ui.check(m["glass"] is not None and m["item"] is not None and abs(m["glass"] - m["item"]) >= 0.1,
                 f"the highlighted item stands out from the glass in {theme}: {m}")
    ui.req(theme="light")
    time.sleep(0.2)
    ui.js('const t = field("Status"); t.scrollIntoView({block: "center"}); await click(t);'
          ' await until(() => document.querySelector("[data-slot=select-content]")); await wait(300);'
          ' await press("ArrowDown", {}, document.activeElement); await wait(200); return true')
    ui.shot("select open, item highlighted")
    ui.js('await press("Escape", {}, document.activeElement); await wait(250); return true')
    check("a ⋮ menu", '[...document.querySelectorAll("button")].find((b) => b.getAttribute("aria-label")?.startsWith("More for"))',
          "[data-slot=dropdown-menu-content]")
    ui.shot("menu")
    # Open over the list, to see the glass in both themes.
    ui.js('const t = [...document.querySelectorAll("button")].find((b) => b.getAttribute("aria-label")?.startsWith("More for"));'
          ' for (const e of ["pointerdown", "pointerup"]) t.dispatchEvent(new PointerEvent(e, {bubbles: true, pointerType: "mouse", button: 0}));'
          ' await until(() => document.querySelector("[data-slot=dropdown-menu-content]")); await wait(300); return true')
    ui.shot("menu open, glass")
    ui.js('await press("Escape", {}, document.activeElement); await wait(250); return true')
    ui.js('await click("Search"); await wait(400); return true')
    ui.shot("palette open, glass")
    ui.js('await press("Escape", {}, document.activeElement); await wait(400); return true')
    go(ui, "Settings")
    ui.js('await click("Email"); await until(() => button("Edit Invoice email")); await click("Edit Invoice email");'
          ' await until(() => field("Subject")); return true')
    check("the Placeholder list", 'button("Add a placeholder to Subject")', "[data-slot=popover-content]")


@flow
def command_palette(ui):
    """NAV-05, NAV-06, NAV-07, NAV-08, NAV-14: ⌘K finds records, places and actions; > actions; ⌘O records."""
    name = "EXAMPLE TECHNOLOGIES LTD"
    opts = 'return [...document.querySelectorAll("[data-palette] [role=option]")].map((o) => o.textContent.replace(/\\s+/g, " ").trim())'
    palette = lambda k: ui.js(f'await press("{k}", {{metaKey: true}}, window); await until(() => document.querySelector("[data-palette] [role=combobox]")); return true')
    typed = lambda text: ui.js(f'await fill(document.querySelector("[data-palette] [role=combobox]"), {json.dumps(text)}); return true')
    go(ui, "Services")
    go(ui, "Overview")
    palette("k")
    ui.check(ui.js('return document.activeElement?.getAttribute("role") === "combobox"'), "the search field has the focus")
    ui.check(ui.js('return [...document.querySelectorAll("[data-palette] [data-command-group-heading]")].map((h) => h.textContent)')
             == ["Recent", "Go to", "Actions"], "recent places, then places, then actions")
    box = ui.js("""await wait(700);
        const f = document.querySelector("[data-palette] [role=combobox]").closest(".tab").getBoundingClientRect();
        const l = document.querySelector("[data-palette] [role=listbox]").closest(".top-full").getBoundingClientRect();
        const lead = document.querySelector("[role=group][aria-label=History]").parentElement;
        return {width: f.width, centre: Math.abs(f.left + f.width / 2 - innerWidth / 2), gap: l.top - f.bottom,
            sameWidth: Math.abs(l.width - f.width), bottom: innerHeight - l.bottom,
            barStays: getComputedStyle(lead).opacity === "1" && getComputedStyle(lead).pointerEvents !== "none",
            landed: f.top - (document.querySelector("main").getBoundingClientRect().top + 32),
            lifted: getComputedStyle(document.querySelector("[data-palette] [role=combobox]").closest(".tab")).boxShadow.includes("48px")
                || getComputedStyle(document.querySelector("[data-palette] [role=combobox]").closest(".tab")).boxShadow.includes("56px")}""")
    ui.check(abs(box["width"] - 576) < 1 and box["centre"] < 1, f"the field grew, centred on the window: {box}")
    ui.check(abs(box["gap"] - 4) < 1 and box["sameWidth"] < 1 and box["bottom"] >= 8,
             f"the results drop down 4 px below the field, as wide as it, clear of the window's edge: {box}")
    # NAV-21: dropped over the content, the content space below the pane's top edge, lifted by the
    # wider shadow; the bar stays as it is.
    ui.check(box["barStays"], f"the rest of the bar stays: {box}")
    ui.check(abs(box["landed"]) < 1.5 and box["lifted"], f"the field lands 32 px into the pane, lifted: {box}")
    ui.shot("nothing typed")
    # A Settings tab says where it is, at the row's right end.
    typed("tax")
    ui.js('await until(() => document.querySelector("[data-palette] [role=option]")?.textContent.includes("Settings")); return true')
    end = ui.js("""const o = document.querySelector("[data-palette] [role=option]"), spans = o.querySelectorAll("span");
        return o.getBoundingClientRect().right - spans[spans.length - 1].getBoundingClientRect().right""")
    ui.check(end <= 16, f"the hint ends the row: {end} px from its right edge")
    typed("example tech")
    ui.js(f'await until(() => document.querySelector("[data-palette] [role=option]")?.textContent.includes({json.dumps(name)})); return true')
    ui.check(ui.js(opts)[0] == name and ui.js('return document.querySelector("[data-palette] [data-command-group-heading]").textContent') == "Clients",
             f"the client first, under Clients: {ui.js(opts)}")
    gap = ui.js("""const o = document.querySelector("[data-palette] [role=option]"), spans = o.querySelectorAll("span");
        return o.getBoundingClientRect().right - spans[spans.length - 1].getBoundingClientRect().right""")
    ui.check(gap > 100, f"no hint repeats the heading: the name is the row's last text ({gap} px left)")
    ui.shot("a client found")
    ui.js(f'await press("Enter", {{}}, document.querySelector("[data-palette] [role=combobox]")); await until(() => field("Name")?.value === {json.dumps(name)}); return true')
    ui.js('await press("[", {metaKey: true}); await until(() => document.querySelector("h1")?.textContent.includes("Overview")); return true')
    # From the Search button: the opened form keeps the focus in its first field, even after the
    # palette's closing animation (which hands focus back to whatever opened it).
    ui.js('const b = [...document.querySelectorAll("button")].find((x) => x.textContent.trim().startsWith("Search")); b.focus(); await click(b); await until(() => document.querySelector("[data-palette] [role=combobox]")); return true')
    typed("example tech")
    ui.js(f'await until(() => document.querySelector("[data-palette] [role=option]")?.textContent.includes({json.dumps(name)})); return true')
    ui.js(f'await press("Enter", {{}}, document.querySelector("[data-palette] [role=combobox]")); await until(() => field("Name")?.value === {json.dumps(name)}); await wait(500); return true')
    ui.check(ui.js('return document.activeElement === field("Name")'),
             f"the form's first field has the focus: {ui.js('return document.activeElement?.outerHTML.slice(0, 120)')}")
    ui.js('await press("[", {metaKey: true}); await until(() => document.querySelector("h1")?.textContent.includes("Overview")); return true')
    # > : only actions.
    palette("k")
    typed(">")
    ui.js('await until(() => document.querySelector("[data-palette] [role=option]")); return true')
    found = ui.js(opts)
    ui.check("New invoice ⌘N" in found and not any(name in o for o in found) and "Clients ⌘4" not in found,
             f"only actions: {found}")
    ui.shot("actions")
    # The vault the app has open (an earlier flow may have opened a restored copy).
    vault = Path(ui.js('return (await window.__TAURI_INTERNALS__.invoke("app_status")).vault.path'))
    before = sorted(p.name for p in (vault / "drafts").glob("*.toml"))
    typed(">new invoice")
    ui.js('await until(() => document.querySelector("[data-palette] [role=option]")?.textContent.trim().startsWith("New invoice")); return true')
    ui.js('await press("Enter", {}, document.querySelector("[data-palette] [role=combobox]")); await until(() => [...document.querySelectorAll("h2")].some((h) => h.textContent.trim() === "Draft invoice")); return true')
    after = sorted(p.name for p in (vault / "drafts").glob("*.toml"))
    ui.check(len(after) == len(before) + 1, f"New invoice made a draft: {before} then {after}")
    # ⌘O: only records, found by a tag or the country's name.
    ui.js('await click("Invoices"); return true')
    palette("o")
    typed("retainer")
    ui.js(f'await until(() => document.querySelector("[data-palette] [role=option]")); return true')
    found = ui.js(opts)
    heads = ui.js('return [...document.querySelectorAll("[data-palette] [data-command-group-heading]")].map((h) => h.textContent)')
    ui.check(name in found and set(heads) <= {"Clients", "Invoices", "Schedules", "Services", "Companies"},
             f"records only, the client among them by its tag: {found} under {heads}")
    typed("united kingdom")
    ui.js(f'await until(() => document.querySelector("[data-palette] [role=option]")?.textContent.includes({json.dumps(name)})); return true')
    ui.shot("records only")
    ui.js('await press("Escape", {}, document.querySelector("[data-palette] [role=combobox]")); await until(() => !document.querySelector("[data-palette] [role=combobox]")); return true')

    # The menu bar's File ▸ New ▸ Client sends `menu-picked`; the same event, sent here, opens a
    # new client form (the native menu itself can't be clicked from the page).
    ui.js('await window.__TAURI_INTERNALS__.invoke("plugin:event|emit", {event: "menu-picked", payload: {action: "new-client"}}); await until(() => field("Name") && field("Name").value === ""); return true')
    ui.check(ui.js('return document.querySelector("nav [aria-current=page]")?.textContent.trim()') == "Clients",
             "File ▸ New ▸ Client opens Clients with a new form")
    ui.js('await press("[", {metaKey: true}); await wait(300); return true')
    # The results open like every dropdown: fade, zoom from 95 % and slide down from above;
    # they close with a fade and zoom.
    motion = ui.js('const frame = () => new Promise((r) => requestAnimationFrame(r)); '
                   'const anim = (el) => { const c = getComputedStyle(el); return [c.animationName, c.animationDuration, '
                   'c.getPropertyValue(c.animationName === "exit" ? "--tw-exit-scale" : "--tw-enter-scale"), c.getPropertyValue("--tw-enter-translate-y")]; }; '
                   'await press("k", {metaKey: true}); for (let i = 0; i < 30 && !document.querySelector("[data-palette] .top-full"); i++) await frame(); '
                   'const list = document.querySelector("[data-palette] .top-full"); const opening = anim(list); '
                   'document.querySelector("[data-palette] [role=combobox]").dispatchEvent(new KeyboardEvent("keydown", {key: "Escape", bubbles: true})); await frame(); '
                   'const closing = list.isConnected ? anim(list) : ["gone at once"]; await wait(300); '
                   'return {opening, closing, gone: !list.isConnected}')
    ui.check(motion["opening"][:3] == ["enter", "0.24s", ".95"] and "-1" in motion["opening"][3]
             and motion["closing"][:3] == ["exit", "0.24s", ".95"] and motion["gone"],
             f"the results zoom and slide in, zoom out, then go, at the field's pace (240 ms): {motion}")
    # Closing moves as one, frame by frame: the results fade while the field shrinks and goes back
    # up, the list always as wide as the field, the bar shown throughout (NAV-21); then the field
    # is the button again. Never the field and the button at once.
    frames = ui.js('const frame = () => new Promise((r) => requestAnimationFrame(r)); '
                   'await press("k", {metaKey: true}); await until(() => document.querySelector("[data-palette] .top-full")); await wait(300); '
                   'const lead = document.querySelector("[role=group][aria-label=History]").parentElement; '
                   'document.querySelector("[data-palette] [role=combobox]").dispatchEvent(new KeyboardEvent("keydown", {key: "Escape", bubbles: true})); '
                   'const out = []; for (let i = 0; i < 40; i++) { await frame(); '
                   'const list = document.querySelector("[data-palette] .top-full"); const field = document.querySelector("[data-palette] [role=combobox]"); '
                   'out.push({list: list ? list.offsetWidth : 0, '
                   'box: Math.round(document.querySelector("[data-palette]").getBoundingClientRect().width), '
                   'field: !!field, button: !!document.querySelector("[data-palette] > button, [data-palette] button[title]"), '
                   'bar: +getComputedStyle(lead).opacity, '
                   'top: document.querySelector("[data-palette]").getBoundingClientRect().top, '
                   'centre: (() => { const b = document.querySelector("[data-palette]").getBoundingClientRect(); return Math.abs(b.left + b.width / 2 - innerWidth / 2); })()}); } return out')
    with_list = [f for f in frames if f["list"]]
    ui.check(len(with_list) > 1 and all(abs(f["box"] - f["list"]) <= 1 for f in with_list)
             and with_list[-1]["box"] < with_list[0]["box"]
             and all(f["bar"] == 1 for f in frames)
             and with_list[-1]["top"] < with_list[0]["top"]
             and all(f["centre"] < 1 for f in frames),
             f"the results fade as the field shrinks and rises, as wide as it, the bar shown throughout: {with_list[:3]} ({len(with_list)} frames)")
    ui.check(not any(f["field"] and f["button"] for f in frames), "never the field and the button at once")
    ui.check(frames[-1]["box"] == 256 and frames[-1]["button"] and frames[-1]["bar"] == 1,
             f"then it is the Search button again, with the bar back: {frames[-1]}")
    # Opening keeps the height; the field moves down into the pane (NAV-21), the button's place
    # being where it comes back to.
    sizes = ui.js('const r = (e) => { const b = e.getBoundingClientRect(); return [b.top, b.height]; }; '
                  'const closed = r(document.querySelector("[data-palette] button")); await press("k", {metaKey: true}); '
                  'await until(() => document.querySelector("[data-palette] [role=combobox]")); await wait(400); '
                  'const open = r(document.querySelector("[data-palette] [role=combobox]").closest(".tab")); '
                  'await press("Escape", {}, document.querySelector("[data-palette] [role=combobox]")); '
                  'await until(() => !document.querySelector("[data-palette] [role=combobox]")); return {closed, open}')
    ui.check(sizes["closed"][1] == sizes["open"][1] and sizes["open"][0] > sizes["closed"][0] + 40,
             f"the field is as tall as the button, moved down into the pane: {sizes}")
    # NAV-21: opening goes straight down, centred on the window on every frame (no swing sideways).
    path = ui.js('const frame = () => new Promise((r) => requestAnimationFrame(r)); await press("k", {metaKey: true}); '
                 'const out = []; for (let i = 0; i < 30; i++) { await frame(); const b = document.querySelector("[data-palette]").getBoundingClientRect(); '
                 'out.push(Math.round(Math.abs(b.left + b.width / 2 - innerWidth / 2) * 10) / 10); } '
                 'await press("Escape", {}, document.querySelector("[data-palette] [role=combobox]")); '
                 'await until(() => !document.querySelector("[data-palette] [role=combobox]")); return out')
    ui.check(max(path) < 1, f"opening stays centred on the window, every frame: {path}")
    # The button morphs into the field: "Search" stays where it was, the hint fades in and the
    # shortcut out while the field grows, and the reverse while it closes; reopened, it's empty.
    morph = ui.js('const frame = () => new Promise((r) => setTimeout(r, 16)); '
                  'const word = () => document.querySelector("[data-palette] [data-morph] span"); '
                  'const hint = () => [...document.querySelectorAll("[data-palette] [data-morph] span")].pop(); '
                  'const keys = () => document.querySelector("[data-palette] .tab span[data-state] kbd")?.closest("span[data-state]"); '
                  'const o = (e) => e ? +getComputedStyle(e).opacity : -1; '
                  'const btn = document.querySelector("[data-palette] button"); '
                  'const range = document.createRange(); range.selectNodeContents(btn); '
                  'const label = [...btn.childNodes].find((n) => n.nodeType === 3 && n.textContent.trim()); '
                  'if (label) range.selectNode(label); '
                  'const before = label ? range.getBoundingClientRect().left - btn.getBoundingClientRect().left : null; '
                  'window.dispatchEvent(new KeyboardEvent("keydown", {key: "k", metaKey: true, bubbles: true})); '
                  'for (let i = 0; i < 100 && !hint(); i++) await frame(); '
                  'if (!hint()) return {stuck: document.querySelector("[data-palette]").outerHTML.slice(0, 400), active: document.activeElement?.outerHTML.slice(0, 100)}; '
                  'const opening = []; for (let i = 0; i < 20; i++) { opening.push([o(hint()), o(keys())]); await frame(); } '
                  'const at = word().getBoundingClientRect().left - word().closest(".tab").getBoundingClientRect().left; '
                  'await fill(document.querySelector("[data-palette] [role=combobox]"), "exam"); '
                  'await press("Escape", {}, document.querySelector("[data-palette] [role=combobox]")); await frame(); '
                  'const closing = []; for (let i = 0; i < 20 && hint(); i++) { closing.push([o(hint()), o(keys())]); await frame(); } '
                  'await until(() => !document.querySelector("[data-palette] [role=combobox]")); '
                  'await click([...document.querySelectorAll("[data-palette] button")].find((b) => b.textContent.trim().startsWith("Search"))); '
                  'await until(() => document.querySelector("[data-palette] [role=combobox]")); '
                  'const value = document.querySelector("[data-palette] [role=combobox]").value; '
                  'await press("Escape", {}, document.querySelector("[data-palette] [role=combobox]")); '
                  'await until(() => !document.querySelector("[data-palette] [role=combobox]")); '
                  'return {before, at, opening, closing, value}')
    ui.check("stuck" not in morph, f"the palette opens from ⌘K: {morph}")
    op, cl = morph.get("opening", [[0, 0]]), morph.get("closing", [])
    ui.check(op[0][0] < 0.5 < op[-1][0] and op[0][1] > 0.5 > op[-1][1] and len({round(h, 2) for h, _ in op}) > 3,
             f"opening, the hint fades in and the shortcut out, over several frames: {op[:3]} to {op[-1]}")
    ui.check(len(cl) > 2 and cl[0][0] > cl[-1][0] and cl[0][1] < cl[-1][1],
             f"closing, the hint fades out and the shortcut back in: {cl[:2]} to {cl[-1:]}")
    ui.check(morph["before"] is not None and abs(morph["before"] - morph["at"]) < 1,
             f"the word Search keeps its place in the pill, as on the button: {morph['before']} and {morph['at']}")
    ui.check(morph["value"] == "", f"reopened from the button, the field is empty: {morph['value']!r}")
    # Esc and ⌘K again close it and leave nothing focused (no ring on the Search button).
    for how in ['await press("Escape", {}, document.querySelector("[data-palette] [role=combobox]"))',
                'await press("k", {metaKey: true})']:
        where = ui.js('document.body.focus(); await press("k", {metaKey: true}); '
                      'await until(() => document.activeElement?.getAttribute("role") === "combobox"); '
                      + how + '; await until(() => !document.querySelector("[data-palette] [role=combobox]")); await wait(150); '
                      'return document.activeElement === document.body ? "nothing" : document.activeElement.outerHTML.slice(0, 80)')
        ui.check(where == "nothing", f"closing leaves nothing focused: {where}")
    # Shortcuts are keycaps, one per key.
    ui.js('await press("k", {metaKey: true}); await until(() => document.querySelector("[data-palette] [role=combobox]")); return true')
    caps = ui.js('return [...document.querySelectorAll("[data-palette] [role=option] kbd kbd")].slice(0, 2).map((k) => k.textContent.trim())')
    ui.check(caps == ["⌘", "1"], f"the first shortcut shows as two keycaps: {caps}")
    ui.shot("keycaps")
    ui.js('await press("Escape", {}, document.querySelector("[data-palette] [role=combobox]")); return true')
    # NAV-14: closing fades out once and stays gone; no frame shows the results again. Sampled every
    # frame: an opacity going back up after the fade began is a flash.
    # Esc is sent here, not with press(), which waits 150 ms after the key.
    fade = """(@CLOSE@).dispatchEvent(new KeyboardEvent("keydown", {key: "Escape", bubbles: true, cancelable: true}));
        const seen = []; const t0 = performance.now();
        while (performance.now() - t0 < 700) {
            await new Promise((r) => setTimeout(r, 5));
            const e = @SHOWN@; if (!e) { seen.push("gone"); break; }
            seen.push(Math.round(+getComputedStyle(e).opacity * 100) / 100);
        }
        return seen;"""
    def flashed(seen):
        shown = [x for x in seen if x != "gone"]
        return seen[-1] != "gone" or any(b > a + 0.2 for a, b in zip(shown, shown[1:]))
    results = 'document.querySelector("[data-palette] .top-full")'
    for _ in range(3):
        seen = ui.js('await press("k", {metaKey: true}); await until(() => document.querySelector("[data-palette] [role=option]")); await wait(250); '
                     + fade.replace("@SHOWN@", results).replace("@CLOSE@", 'document.querySelector("[data-palette] [role=combobox]")'))
        ui.check(not flashed(seen), f"the palette's results fade out once and go: {seen}")
    # The results and the field move as one: the field has clearly started shrinking while the
    # results are still well visible (it used to wait for them: shrinking only at opacity 0), and
    # the results stay as wide as it. Opacity is read live but the width only changes when a frame
    # is drawn (rare in a window in the background), so it's the first narrower frame that counts:
    # seen as late as opacity 0.24 under load; waiting for the results would mean none before 0.
    mid = ui.js('await press("k", {metaKey: true}); await until(() => document.querySelector("[data-palette] [role=option]")); await wait(400); '
                'const box = document.querySelector("[data-palette]"), r = () => document.querySelector("[data-palette] .top-full"); '
                'const full = box.getBoundingClientRect().width; '
                'document.querySelector("[data-palette] [role=combobox]").dispatchEvent(new KeyboardEvent("keydown", {key: "Escape", bubbles: true, cancelable: true})); '
                'for (;;) { await new Promise((ok) => setTimeout(ok, 5)); const e = r(); if (!e) return null; '
                'const now = box.getBoundingClientRect().width; if (now < full - 20) return {opacity: +getComputedStyle(e).opacity, full, now, '
                'results: e.offsetWidth}; }')
    ui.check(mid is not None and mid["opacity"] > 0.1 and abs(mid["results"] - mid["now"]) < 2,
             f"the field shrinks with the results, as wide as each other: {mid}")
    # Opened again while still closing: it opens fully, and closes as cleanly.
    seen = ui.js('await press("k", {metaKey: true}); await until(() => document.querySelector("[data-palette] [role=option]")); await wait(250); '
                 'await press("Escape", {}, document.querySelector("[data-palette] [role=combobox]")); await wait(40); '
                 'await press("k", {metaKey: true}); await wait(300); '
                 f'const o = +getComputedStyle({results}).opacity; '
                 'return [o, ...(await (async () => {' + fade.replace("@SHOWN@", results).replace(
                     "@CLOSE@", 'document.querySelector("[data-palette] [role=combobox]")') + '})())]')
    ui.check(seen[0] == 1 and not flashed(seen[1:]), f"reopened mid-close, it shows fully, then closes cleanly: {seen}")
    # Every other dropdown closes the same way (a Select here).
    ui.js('await click("Invoices"); await until(() => field("Status")); return true')
    for _ in range(3):
        seen = ui.js('await click(field("Status")); await until(() => document.querySelector("[data-slot=select-content]")); await wait(250); '
                     + fade.replace("@SHOWN@", 'document.querySelector("[data-slot=select-content]")').replace(
                         "@CLOSE@", 'document.querySelector("[data-slot=select-content]")'))
        ui.check(not flashed(seen), f"a Select's list fades out once and goes: {seen}")


@flow
def invoice_filters(ui):
    """INV-23, NAV-12: the Invoices filter row, and invoices found by month, status and amount."""
    go(ui, "Invoices")
    ui.js('document.querySelector("nav [aria-current=page]").click(); await wait(300); return true')
    rows = lambda: ui.js('return document.querySelectorAll("[aria-label=Invoices] > li").length')
    total = rows()
    ui.check(total > 2 and ui.js('return !document.querySelector("main input[type=search]")'),
             f"the list has no search box, and {total} invoices")
    ui.check(ui.js('const r = [...document.querySelectorAll("[role=group][aria-label=Filters] > *")].map((e) => Math.round(e.getBoundingClientRect().top)); return new Set(r).size') == 1,
             "the filters fit on one row")
    ui.shot("filters")
    ui.js('await pick("Status", "Paid"); await wait(300); return true')
    paid = rows()
    ui.check(0 < paid < total, f"Status Paid narrows the list: {paid} of {total}")
    ui.shot("filtered")
    ui.js('await click("Clear filters"); await wait(300); return true')
    ui.check(rows() == total, "Clear filters shows them all again")
    ui.js('await pick("Date", "Custom range"); await until(() => field("Issued from")); await wait(200); return true')
    ui.shot("custom dates")
    ui.js('await click("Clear filters"); await wait(300); return true')
    # The palette: this month's invoices by "YYYY-MM", and by "paid".
    month = TODAY.strftime("%Y-%m")
    found = ui.js('await press("o", {metaKey: true}); await until(() => document.querySelector("[data-palette] [role=combobox]")); '
                  f'const f = document.querySelector("[data-palette] [role=combobox]"); f.value = {json.dumps(month)}; f.dispatchEvent(new Event("input", {{bubbles: true}})); '
                  'await wait(400); return [...document.querySelectorAll("[data-palette] [role=option]")].map((o) => o.textContent.trim())')
    ui.check(len(found) > 0, f"{month} finds this month's invoices: {found}")
    ui.shot("palette month")
    ui.js('await press("Escape", {}, document.querySelector("[data-palette] [role=combobox]")); await wait(300); return true')


@flow
def reports(ui):
    """REPORT-01, REPORT-04, REPORT-05, REPORT-06, REPORT-08: Reports in the running app."""
    go(ui, "Reports")
    ui.see("Income", "Unpaid", "Tax", "By month", "By client", "Total")
    ui.check(ui.js('const r = [...document.querySelectorAll("[role=group][aria-label=Filters] > *")].map((e) => Math.round(e.getBoundingClientRect().top)); return new Set(r).size') == 1,
             "the filters fit on one row")
    # REPORT-04: this year's billed and received agree with Overview, per currency.
    dash = ui.js('return await window.__TAURI_INTERNALS__.invoke("dashboard")')
    year = f"{TODAY.year}"
    inc = ui.js('return await window.__TAURI_INTERNALS__.invoke("report_income",'
                f' {{ filter: {{ from: "{year}-01-01", to: "{year}-12-31" }} }})')
    for t in dash["totals"]:
        mine = [m for m in inc["by_month"] if m["currency"] == t["currency"]]
        ui.check([m["billed"] for m in mine] == t["billed_by_month"] and [m["received"] for m in mine] == t["received_by_month"],
                 f"{t['currency']}: Reports and Overview agree month by month")
    ui.check(len(dash["totals"]) > 0, "the vault has invoices to report")
    ui.shot("income")

    ui.js('await click("Unpaid"); await until(() => text().includes("As of today")); await wait(300); return true')
    ui.check(not ui.js('return !!document.querySelector("[aria-label=Period]")'), "Unpaid has no period")
    gap = ui.js('const t = [...document.querySelectorAll("#report-panel thead th")].map((th) => { const r = document.createRange(); r.selectNodeContents(th); return r.getBoundingClientRect(); }).filter((r) => r.width > 0); '
                'return Math.min(...t.slice(1).map((r, i) => r.left - t[i].right))')
    ui.check(gap >= 8, f"Unpaid's column headings keep apart: {gap}px")
    broken = ui.js('return [...document.querySelectorAll("#report-panel td")].filter((td) => /EUR|RSD|USD/.test(td.textContent)).filter((td) => { const r = document.createRange(); r.selectNodeContents(td); return new Set([...r.getClientRects()].map((x) => Math.round(x.top))).size > 1; }).map((td) => td.textContent.trim())')
    ui.check(broken == [], f"amounts stay on one line: {broken}")
    owed = ui.js('const b = document.querySelector("button[aria-label^=\'Invoices of\']"); return b ? b.getAttribute("aria-label") : null')
    ui.check(owed is not None or "Nothing is owed." in ui.js("return text()"), f"Unpaid shows who owes, or nothing: {owed}")
    ui.shot("unpaid")
    if owed:
        # The row's Invoices opens that client's outstanding invoices.
        ui.js(f'document.querySelector("button[aria-label=\'{owed}\']").click(); '
              "await until(() => document.querySelector('h1')?.textContent.includes('Invoices')); await wait(400); return true")
        status = ui.js('return document.querySelector("[aria-label=Status]")?.textContent.trim()')
        ui.check(status == "Outstanding", f"Invoices opens filtered to what is outstanding: {status}")
        ui.shot("unpaid invoices")
        go(ui, "Reports")

    ui.js('await click("Tax"); await until(() => text().includes("Tax codes") || text().includes("Nothing in this period")); await wait(300); return true')
    ui.shot("tax")

    # REPORT-08: the CSV (the folder picker can't be driven, so the command is called as its answer would).
    out = ui.vault.parent / "reports"
    out.mkdir(exist_ok=True)
    path = ui.js('return await window.__TAURI_INTERNALS__.invoke("export_report_csv",'
                 f' {{ kind: "income", filter: {{ from: "{year}-01-01", to: "{year}-12-31" }}, folder: {str(out)!r} }})')
    rows = open(path, encoding="utf-8").read().splitlines()
    ui.check(rows[0] == "section,label,currency,billed,received,invoices" and any(r.startswith("total,Total,") for r in rows),
             f"the income CSV: {rows[:2]}")


@flow
def this_computer(ui):
    """NOTIFY-01, NOTIFY-04: the menu bar icon, opening at login and the daily notification, each
    off at first; the e2e app logs what it would do (background.log) and never touches the OS."""
    log = ui.vault.parent / "config" / "background.log"
    # Something due, whichever flows ran before: a draft to send.
    (ui.vault / "drafts").mkdir(exist_ok=True)
    (ui.vault / "drafts" / "e2e-notify.toml").write_text(
        'format_version = 6\nkind = "invoice"\nstatus = "draft"\nidentity = "acme-studio"\n'
        'client = "example-tech"\ncurrency = "EUR"\n\n[[lines]]\ndescription = "Work"\namount = 1000\n')
    vault_before = ui.file("vault.toml")
    go(ui, "Settings")
    ui.js('await click("This computer"); await until(() => field("Open at login")); return true')
    states = ui.js('return ["Show Duly in the menu bar", "Open at login", "Notify me once a day about what\'s due"]'
                   '.map((n) => field(n)?.getAttribute("aria-checked"))')
    ui.check(states == ["false", "false", "false"], f"all off at first: {states}")
    ui.shot("this computer, all off")
    ui.js('await click(field("Notify me once a day about what\'s due"));'
          ' await until(() => field("Notify me once a day about what\'s due").getAttribute("aria-checked") === "true"); return true')
    end = time.time() + 10
    while time.time() < end and "notified:" not in (log.read_text() if log.exists() else ""):
        time.sleep(0.2)
    text = log.read_text() if log.exists() else ""
    ui.check("tray off, at login off, daily on" in text, f"applied at once:\n{text}")
    notified = [l for l in text.splitlines() if l.startswith("notified:")]
    ui.check(len(notified) == 1 and "to send" in notified[0], f"one notification, saying what's due:\n{text}")
    config = (ui.vault.parent / "config" / "config.toml").read_text()
    ui.check("daily = true" in config and 'notified_on = "2026-12-12"' in config, config)
    ui.check(ui.file("vault.toml") == vault_before, "the vault doesn't change")
    ui.js('await click(field("Show Duly in the menu bar")); await wait(300); return true')
    ui.shot("this computer, two on")
    # Off again; once a day, so turning it on again the same day says nothing new.
    ui.js('await click(field("Show Duly in the menu bar")); await wait(150);'
          ' await click(field("Notify me once a day about what\'s due")); await wait(300);'
          ' await click(field("Notify me once a day about what\'s due")); await wait(1000); return true')
    again = [l for l in log.read_text().splitlines() if l.startswith("notified:")]
    ui.check(len(again) == 1, f"still one today: {again}")
    ui.js('await click(field("Notify me once a day about what\'s due")); await wait(300); return true')
    (ui.vault / "drafts" / "e2e-notify.toml").unlink()

