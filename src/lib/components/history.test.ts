import { describe, expect, it } from "vitest";
import { History, KEEP, LISTED, NEW, type Place } from "./history.svelte";

const at = (section: string, record: string | null = null, label = section): Place => ({
	section,
	record,
	label,
});

describe("History", () => {
	it("goes back and forward through the places visited, and drops what's ahead on a new visit", () => {
		const h = new History();
		h.enter(at("overview"));
		h.enter(at("clients"));
		h.visit(at("clients", "example", "Example Ltd"));
		expect([h.canBack, h.canForward]).toEqual([true, false]);
		expect(h.behind.map((p) => p.label)).toEqual(["clients", "overview"]);
		expect(h.go(-2)?.section).toBe("overview");
		expect(h.go(-1)).toBeNull();
		expect(h.ahead.map((p) => p.label)).toEqual(["clients", "Example Ltd"]);
		expect(h.go(1)?.section).toBe("clients");
		h.enter(at("services"));
		expect(h.canForward).toBe(false);
		expect(h.places.map((p) => p.section)).toEqual(["overview", "clients", "services"]);
	});

	it("doesn't record a section again when back or forward lands on one of its records", () => {
		const h = new History();
		h.enter(at("overview"));
		h.enter(at("clients"));
		h.visit(at("clients", "example", "Example Ltd"));
		h.go(-2);
		expect(h.go(2)?.record).toBe("example");
		// The shell then switches to Clients, which reports its section first.
		h.enter(at("clients"));
		expect(h.here?.record).toBe("example");
		expect(h.canBack).toBe(true);
	});

	it("renames the same place instead of adding it twice, and keeps tabs apart", () => {
		const h = new History();
		h.visit(at("clients", "example", "example"));
		h.visit(at("clients", "example", "Example Ltd"));
		expect(h.places).toEqual([at("clients", "example", "Example Ltd")]);
		h.enter({ ...at("settings"), tab: "email" });
		h.enter({ ...at("settings"), tab: "tax" });
		expect(h.places).toHaveLength(3);
	});

	it(`keeps the last ${KEEP} places`, () => {
		const h = new History();
		for (let i = 0; i < KEEP + 10; i++) h.visit(at("clients", `c${i}`));
		expect(h.places).toHaveLength(KEEP);
		expect(h.places[0].record).toBe("c10");
		expect(h.here?.record).toBe(`c${KEEP + 9}`);
	});

	it("lets a new record, once saved, take the place of its blank form", () => {
		const h = new History();
		h.enter(at("clients"));
		h.visit(at("clients", NEW, "New client"));
		h.visit(at("clients", "nordwind", "Nordwind GmbH"));
		expect(h.places.map((p) => p.label)).toEqual(["clients", "Nordwind GmbH"]);
	});

	it(`lists each place once, at its nearest visit, never the one shown, at most ${LISTED}`, () => {
		const h = new History();
		// Back and forth between sections, then many clients.
		for (const s of ["overview", "clients", "invoices", "clients", "invoices", "settings"]) h.enter(at(s));
		const back = h.list(-1);
		expect(back.map((l) => l.place.section)).toEqual(["invoices", "clients", "overview"]);
		expect(back.map((l) => l.steps)).toEqual([-1, -2, -5]);
		for (let i = 0; i < 20; i++) h.visit(at("clients", `c${i}`));
		expect(h.list(-1)).toHaveLength(LISTED);
		h.go(-25);
		expect(h.list(1)[0]).toEqual({ place: at("clients"), steps: 1 });
		expect(h.list(1).some((l) => l.place.section === "overview")).toBe(false);
		// Where I am now isn't somewhere to go back to, even if I was there before.
		const g = new History();
		for (const s of ["clients", "invoices", "clients"]) g.enter(at(s));
		expect(g.list(-1).map((l) => l.place.section)).toEqual(["invoices"]);
	});

	// scenario: NAV-16
	it("goes back up the way it went down: a place visited again closes the loop under it", () => {
		const h = new History();
		const list = at("invoices", null, "Invoices");
		const inv = at("invoices", "a.toml", "EX-01");
		const pdf = at("invoices", "a.toml#pdf", "PDF of EX-01");
		h.enter(at("overview"));
		// The list, an invoice, its PDF, the invoice, its PDF again.
		for (const p of [list, inv, pdf, inv, pdf]) h.visit(p);
		expect(h.places.map((p) => p.label)).toEqual(["overview", "Invoices", "EX-01", "PDF of EX-01"]);
		expect(h.go(-1)?.label).toBe("EX-01");
		expect(h.go(-1)?.label).toBe("Invoices");
		// Back to the list, then another invoice: Back is the list, not the first invoice.
		h.go(1);
		h.visit(list);
		h.visit(at("invoices", "b.toml", "EX-02"));
		expect(h.behind.map((p) => p.label)).toEqual(["Invoices", "overview"]);
		// Other sections, and sibling tabs, are a path of their own: visited again, they're added.
		const g = new History();
		for (const s of ["clients", "invoices", "clients"]) g.enter(at(s));
		expect(g.places).toHaveLength(3);
		g.enter({ ...at("settings"), tab: "email" });
		g.enter({ ...at("settings"), tab: "tax" });
		g.enter({ ...at("settings"), tab: "email" });
		expect(g.places).toHaveLength(6);
	});
});
