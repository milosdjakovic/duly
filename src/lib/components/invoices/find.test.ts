import { describe, expect, it } from "vitest";
import type { InvoiceCard } from "$lib/api";
import { means, passes, NO_FILTERS, range } from "./find";

const card = (over: Partial<InvoiceCard> = {}): InvoiceCard =>
	({
		path: "invoices/2026/EX-01.toml",
		number: "EX-01/26",
		status: "sent",
		client_name: "Example Ltd",
		kind: null,
		credits: null,
		client: "example-ltd",
		identity: "studio",
		issue_date: "2026-02-14",
		due_date: "2026-03-14",
		period_start: null,
		period_end: null,
		total: 25000,
		currency: "EUR",
		owed: 25000,
		overdue: false,
		problem: null,
		...over,
	}) as InvoiceCard;

describe("what a word means for an invoice", () => {
	it("a month, in any common form, with or without its year", () => {
		for (const w of ["2026-02", "2026.02", "2026/02", "02/2026", "02.2026", "feb", "february", "Februar"])
			expect(means(w, card()), w).toBe(w !== "Februar");
		expect(means("march", card())).toBe(false);
		expect(means("2026-03", card())).toBe(false);
		expect(means("2026", card())).toBe(true);
		expect(means("2025", card())).toBe(false);
	});

	it("a status: unpaid or outstanding, overdue, paid, draft, sent, cancelled", () => {
		expect(means("unpaid", card())).toBe(true);
		expect(means("outstanding", card())).toBe(true);
		expect(means("paid", card())).toBe(false);
		expect(means("paid", card({ status: "paid", owed: 0 }))).toBe(true);
		expect(means("unpaid", card({ status: "paid", owed: 0 }))).toBe(false);
		expect(means("overdue", card({ overdue: true }))).toBe(true);
		expect(means("overdue", card())).toBe(false);
		expect(means("draft", card({ status: "draft", number: null, owed: 0 }))).toBe(true);
		expect(means("unpaid", card({ status: "draft", number: null, owed: 0 }))).toBe(false);
		expect(means("cancelled", card({ status: "cancelled" }))).toBe(true);
		expect(means("sent", card())).toBe(true);
	});

	it("an amount, with or without cents and thousands separators", () => {
		expect(means("250", card())).toBe(true);
		expect(means("250.00", card())).toBe(true);
		expect(means("250,00", card())).toBe(true);
		expect(means("251", card())).toBe(false);
		expect(means("1,250.50", card({ total: 125050 }))).toBe(true);
	});

	it("nothing for other words", () => {
		expect(means("example", card())).toBe(false);
	});
});

describe("the Invoices filters", () => {
	it("pass everything when empty, and combine", () => {
		expect(passes(card(), NO_FILTERS)).toBe(true);
		expect(passes(card(), { ...NO_FILTERS, client: "example-ltd", status: "outstanding" })).toBe(true);
		expect(passes(card(), { ...NO_FILTERS, client: "other" })).toBe(false);
		expect(passes(card(), { ...NO_FILTERS, company: "studio" })).toBe(true);
		expect(passes(card(), { ...NO_FILTERS, status: "paid" })).toBe(false);
	});

	it("dates from and to, inclusive, by issue date; drafts without one only when unbounded", () => {
		expect(passes(card(), { ...NO_FILTERS, from: "2026-02-14", to: "2026-02-14" })).toBe(true);
		expect(passes(card(), { ...NO_FILTERS, from: "2026-02-15" })).toBe(false);
		expect(passes(card(), { ...NO_FILTERS, to: "2026-02-13" })).toBe(false);
		expect(passes(card({ issue_date: null }), { ...NO_FILTERS, from: "2026-01-01" })).toBe(false);
	});

	it("amounts from and to, in minor units, inclusive", () => {
		expect(passes(card(), { ...NO_FILTERS, min: 25000, max: 25000 })).toBe(true);
		expect(passes(card(), { ...NO_FILTERS, min: 25001 })).toBe(false);
		expect(passes(card(), { ...NO_FILTERS, max: 24999 })).toBe(false);
	});
});

describe("date presets", () => {
	it("cover this and last month and year, by the day given", () => {
		const today = "2026-03-15";
		expect(range("this-month", today)).toEqual(["2026-03-01", "2026-03-31"]);
		expect(range("last-month", today)).toEqual(["2026-02-01", "2026-02-28"]);
		expect(range("last-month", "2026-01-10")).toEqual(["2025-12-01", "2025-12-31"]);
		expect(range("this-year", today)).toEqual(["2026-01-01", "2026-12-31"]);
		expect(range("last-year", today)).toEqual(["2025-01-01", "2025-12-31"]);
	});
});

