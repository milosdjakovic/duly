import { cleanup, fireEvent, render, screen, within } from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	onVaultChanged: () => () => {},
	commands: {
		dashboard: vi.fn(),
		conflictTexts: vi.fn(),
		resolveConflict: vi.fn(async () => null),
		schedulePeriods: vi.fn(),
		batchEmail: vi.fn(async () => ({
			to: [],
			cc: [],
			bcc: [],
			subject: "",
			body: "",
			account: null,
		})),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import Overview from "./Overview.svelte";
import { forgetLists } from "../lists";
import { heights, monthsShown } from "./chart";

const tick = () => new Promise((r) => setTimeout(r, 0));
const card = (over: object) => ({
	path: "invoices/a.toml",
	number: "AS-12/2026",
	status: "sent",
	client_name: "Example Ltd",
	client: "example",
	identity: "acme",
	issue_date: "2026-09-01",
	due_date: "2026-10-05",
	period_start: "2026-09-07",
	period_end: "2026-09-11",
	total: 120000,
	owed: 120000,
	currency: "EUR",
	overdue: true,
	problem: null,
	asks: [],
	...over,
});
const months = (pairs: Record<number, number>) =>
	Array.from({ length: 12 }, (_, i) => pairs[i] ?? 0);
const full = {
	year: 2026,
	to_bill: [
		{
			slug: "example-weekly",
			name: "Example Ltd, weekly",
			client: "example",
			client_name: "Example Ltd",
			cadence: "weekly",
			active: true,
			last_billed_until: "2026-11-15",
			to_bill: [
				{
					start: "2026-11-16",
					end: "2026-11-22",
					shown_start: "2026-11-16",
					shown_end: "2026-11-20",
				},
				{
					start: "2026-11-23",
					end: "2026-11-29",
					shown_start: "2026-11-23",
					shown_end: "2026-11-27",
				},
			],
			next: null,
			problem: null,
			asks: [],
		},
	],
	drafts: [
		card({
			path: "drafts/d.toml",
			number: null,
			status: "draft",
			total: 30000,
			owed: 0,
			overdue: false,
		}),
	],
	late: [{ card: card({}), days: 64 }],
	due_soon: [
		{ card: card({ path: "invoices/b.toml", number: "AS-20/2026", overdue: false }), days: 1 },
		{ card: card({ path: "invoices/c.toml", number: "AS-21/2026", overdue: false }), days: 6 },
	],
	unpaid: [
		{ client_name: "Example Ltd", currency: "EUR", owed: 170000, count: 2, overdue: 120000 },
		{ client_name: "Other Ltd", currency: "EUR", owed: 40000, count: 1, overdue: 0 },
	],
	totals: [
		{
			currency: "EUR",
			billed: 500000,
			received: 290000,
			open: 210000,
			overdue: 120000,
			billed_by_month: months({ 8: 120000, 10: 380000 }),
			received_by_month: months({ 10: 290000 }),
		},
	],
	vat_limits: [],
	conflicts: [],
	duplicate_numbers: [],
};

const limit = (over: object = {}) => ({
	company: "acme",
	name: "ACME STUDIO DOO",
	amount: 800000000,
	currency: "RSD",
	from: "2025-12-10",
	to: "2026-12-09",
	window: "rolling",
	months: 12,
	counted: 124000000,
	invoices: 4,
	not_counted: 0,
	not_counted_invoices: 0,
	share_bp: 1550,
	level: "ok",
	other_currencies: [],
	label: null,
	basis: "supplied",
	missing: [],
	...over,
});

afterEach(() => {
	cleanup();
	vi.clearAllMocks();
	forgetLists();
});

describe("Overview", () => {
	// scenario: NAV-19
	it("comes back at once with what it showed last, and updates underneath", async () => {
		api.commands.dashboard.mockResolvedValue(full);
		render(Overview);
		await screen.findByRole("region", { name: "Numbers in EUR" });
		cleanup();
		let got: (d: object) => void = () => {};
		api.commands.dashboard.mockReturnValueOnce(new Promise((r) => (got = r)));
		render(Overview);
		// Still asking: last time's numbers, no blank pane or spinner.
		expect(screen.getByRole("region", { name: "Numbers in EUR" })).toBeTruthy();
		expect(screen.queryByRole("status")).toBeNull();
		got({ ...full, to_bill: [], drafts: [] });
		await tick();
		await tick();
		expect(screen.queryByRole("button", { name: "Bill 2 weeks" })).toBeNull();
	});

	// scenario: DASH-03
	it("shows what to do, what's late, who owes what and the year's numbers", async () => {
		api.commands.dashboard.mockResolvedValue(full);
		render(Overview);
		await tick();
		const eur = screen.getByRole("region", { name: "Numbers in EUR" });
		const tile = (label: string) =>
			within(eur).getByText(label).nextElementSibling?.textContent?.trim();
		expect(tile("Outstanding")).toMatch(/2,100\.00/);
		expect(tile("Overdue")).toMatch(/1,200\.00/);
		expect(tile("Invoiced in 2026")).toMatch(/5,000\.00/);
		expect(tile("Received in 2026")).toMatch(/2,900\.00/);

		expect(screen.getByText("2 weeks to bill", { exact: false })).toBeTruthy();
		expect(screen.getByRole("button", { name: "Bill 2 weeks" })).toBeTruthy();
		expect(screen.getByText(/1 draft, .*300\.00/)).toBeTruthy();
		expect(screen.getByText("64 days overdue")).toBeTruthy();
		const soon = screen.getByRole("region", { name: "Due soon" });
		expect(
			within(soon)
				.getAllByRole("listitem")
				.map((li) => li.textContent),
		).toEqual([
			expect.stringMatching(/AS-20\/2026.*Due tomorrow/),
			expect.stringMatching(/AS-21\/2026.*Due in 6 days/),
		]);

		const rows = within(screen.getByRole("table")).getAllByRole("row");
		expect(rows[1].textContent).toMatch(/Example Ltd2 invoices.*1,700\.00.*1,200\.00/);
		expect(rows[2].textContent).toMatch(/Other Ltd1 invoice.*400\.00 EURNone/);

		// Each month says its amounts; the table view lists them.
		const bars = within(screen.getByRole("list", { name: "Months" })).getAllByRole("listitem");
		expect(bars[10].getAttribute("aria-label")).toMatch(
			"November: invoiced 3,800.00 EUR, received 2,900.00 EUR",
		);
		await fireEvent.click(screen.getByRole("button", { name: "Show as a table" }));
		expect(screen.getByRole("cell", { name: "November" })).toBeTruthy();
	});

	// scenario: EXP-04
	it("shows a sync conflict, both texts, and keeps the one I choose", async () => {
		const conflict = {
			original: "clients/example.toml",
			copy: "clients/example 2.toml",
		};
		api.commands.dashboard.mockResolvedValue({ ...full, conflicts: [conflict] });
		api.commands.conflictTexts.mockResolvedValue({
			original: 'name = "Example Ltd"',
			copy: 'name = "Example Limited"',
		});
		render(Overview);
		await tick();
		const box = screen.getByRole("region", { name: "Sync conflicts" });
		expect(within(box).getByText("clients/example.toml")).toBeTruthy();
		await fireEvent.click(
			within(box).getByRole("button", { name: "Compare clients/example.toml" }),
		);
		const dialog = await screen.findByRole("dialog", {
			name: "Two versions of clients/example.toml",
		});
		await vi.waitFor(() =>
			expect((within(dialog).getByLabelText("The copy") as HTMLTextAreaElement).value).toBe(
				'name = "Example Limited"',
			),
		);
		expect((within(dialog).getByLabelText("This file") as HTMLTextAreaElement).value).toBe(
			'name = "Example Ltd"',
		);
		api.commands.dashboard.mockResolvedValue(full);
		await fireEvent.click(within(dialog).getByRole("button", { name: "Keep the copy" }));
		await tick();
		expect(api.commands.resolveConflict).toHaveBeenCalledWith(conflict, true);
		await vi.waitFor(() =>
			expect(screen.queryByRole("region", { name: "Sync conflicts" })).toBeNull(),
		);
	});

	// scenario: EXP-05
	it("warns about two invoices with one number", async () => {
		api.commands.dashboard.mockResolvedValue({
			...full,
			duplicate_numbers: [
				{ company: "acme", number: "AS-12/2026", paths: ["invoices/a.toml", "invoices/b.toml"] },
			],
		});
		render(Overview);
		await tick();
		expect(screen.getByRole("alert", { name: "Duplicate numbers" }).textContent).toContain(
			"AS-12/2026 is on 2 invoices: invoices/a.toml, invoices/b.toml.",
		);
	});

	it("bills a schedule's weeks from here", async () => {
		api.commands.dashboard.mockResolvedValue(full);
		api.commands.schedulePeriods.mockResolvedValue([]);
		render(Overview);
		await tick();
		await fireEvent.click(screen.getByRole("button", { name: "Bill 2 weeks" }));
		const list = await screen.findByRole("list", { name: "Periods to bill" });
		expect(within(list).getAllByRole("checkbox")).toHaveLength(2);
	});

	it("shows To do only when there's something to bill or send", async () => {
		api.commands.dashboard.mockResolvedValue({ ...full, to_bill: [], drafts: [] });
		render(Overview);
		await tick();
		expect(screen.queryByRole("heading", { name: "To do" })).toBeNull();
		expect(screen.getByRole("heading", { name: "Overdue" })).toBeTruthy();
		expect(screen.queryByText(/All caught up/)).toBeNull();
	});

	// scenario: TAX-16, TAX-17
	it("names each limit, says what it counts, and lists payments missing what arrived", async () => {
		api.commands.dashboard.mockResolvedValue({
			...full,
			vat_limits: [
				limit({
					label: "Last 12 months",
					basis: "paid",
					missing: [
						{
							number: "EX-07/26",
							path: "invoices/acme/2026/ex-07-26.toml",
							date: "2026-06-01",
							amount: 200000,
							currency: "EUR",
						},
					],
				}),
				limit({
					label: "Last year",
					window: "previous-year",
					months: null,
					from: "2025-01-01",
					to: "2025-12-31",
				}),
			],
		});
		render(Overview);
		await tick();
		const paid = screen.getByRole("region", { name: "VAT threshold, Last 12 months" });
		expect(paid.textContent).toContain("payments received");
		expect(paid.textContent?.replace(/\s+/g, " ")).toContain(
			"Not in the total: 1 payment in EUR without what arrived in RSD",
		);
		expect(within(paid).getByRole("button", { name: "Open EX-07/26" })).toBeTruthy();
		const last = screen.getByRole("region", { name: "VAT threshold, Last year" });
		expect(last.textContent).toContain("2025");
		expect(last.textContent).toContain("invoices supplied");
	});

	// scenario: TAX-13
	it("shows each company's VAT threshold, what isn't counted, and warns near and over", async () => {
		api.commands.dashboard.mockResolvedValue({
			...full,
			vat_limits: [
				limit({
					not_counted: 4500000,
					not_counted_invoices: 37,
					other_currencies: [{ currency: "EUR", counted: 120000, invoices: 2 }],
				}),
			],
		});
		render(Overview);
		await tick();
		const card = screen.getByRole("region", { name: "VAT threshold" });
		const text = card.textContent?.replace(/\s+/g, " ") ?? "";
		expect(text).toContain("1,240,000.00 RSD");
		expect(text).toContain("of 8,000,000.00 RSD");
		expect(text).toContain("15 %");
		expect(text).toContain("Last 12 months, 10 Dec 2025 to 9 Dec 2026");
		expect(text).toContain(
			"Not counted: 37 invoices whose tax doesn't count, like services abroad.",
		);
		expect(text).toContain("Not in the total: 1,200.00 EUR on 2 invoices in EUR");
		const meter = within(card).getByRole("meter");
		expect(meter.getAttribute("aria-valuenow")).toBe("1550");
		expect(within(card).queryByRole("status")).toBeNull();
		cleanup();

		api.commands.dashboard.mockResolvedValue({
			...full,
			vat_limits: [limit({ counted: 650000000, share_bp: 8125, level: "near" })],
		});
		render(Overview);
		await tick();
		expect(screen.getByRole("status").textContent).toContain(
			"Near the limit: 1,500,000.00 RSD left",
		);
		cleanup();

		api.commands.dashboard.mockResolvedValue({
			...full,
			vat_limits: [
				limit({ counted: 810000000, share_bp: 10125, level: "over", window: "calendar-year" }),
				limit({ company: "llc", name: "Example LLC", currency: "USD" }),
			],
		});
		render(Overview);
		await tick();
		const over = screen.getByRole("region", { name: "VAT threshold, ACME STUDIO DOO" });
		expect(within(over).getByRole("alert").textContent).toContain("Over the threshold");
		expect(over.textContent).toContain("2026 so far");
		expect(screen.getByRole("region", { name: "VAT threshold, Example LLC" })).toBeTruthy();
	});

	// scenario: DASH-04
	it("says what it will show in a vault with no invoices yet", async () => {
		api.commands.dashboard.mockResolvedValue({
			year: 2026,
			to_bill: [],
			drafts: [],
			late: [],
			due_soon: [],
			unpaid: [],
			totals: [],
			vat_limits: [],
			conflicts: [],
			duplicate_numbers: [],
		});
		render(Overview);
		await tick();
		expect(screen.getByText(/Once you send invoices/)).toBeTruthy();
		expect(screen.queryByRole("heading", { name: "To do" })).toBeNull();
	});
});

describe("the year chart", () => {
	it("shows January to now this year, and whole past years", () => {
		expect(monthsShown(2026, "2026-12-09")).toBe(12);
		expect(monthsShown(2026, "2026-03-01")).toBe(3);
		expect(monthsShown(2025, "2026-03-01")).toBe(12);
	});

	it("scales bars to the tallest month, and nothing to nothing", () => {
		const t = full.totals[0];
		const h = heights(t as never, 12);
		expect(h[10]).toEqual({ billed: 1, received: 290000 / 380000 });
		expect(h[0]).toEqual({ billed: 0, received: 0 });
		// A month when more came in than was billed sets the scale.
		const paid = {
			...t,
			billed_by_month: months({ 0: 100 }),
			received_by_month: months({ 0: 400 }),
		};
		expect(heights(paid as never, 1)).toEqual([{ billed: 0.25, received: 1 }]);
		const none = { ...t, billed_by_month: months({}), received_by_month: months({}) };
		expect(heights(none as never, 3)).toEqual([0, 1, 2].map(() => ({ billed: 0, received: 0 })));
	});
});
