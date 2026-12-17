import { cleanup, fireEvent, render, screen, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	onVaultChanged: () => () => {},
	pickFolder: vi.fn(),
	onQuitRequested: () => () => {},
	commands: {
		setUnsaved: vi.fn(async () => null),
		quit: vi.fn(async () => null),
		listQuotes: vi.fn(),
		newQuote: vi.fn(),
		answerQuote: vi.fn(),
		invoiceFromQuote: vi.fn(),
		loadInvoice: vi.fn(),
		previewInvoice: vi.fn(),
		saveInvoice: vi.fn(),
		invoicePdfPages: vi.fn(),
		revealInvoice: vi.fn(),
		listClients: vi.fn(),
		loadTax: vi.fn(),
		listServices: vi.fn(),
		listBlocks: vi.fn(),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import Harness from "./test/Harness.svelte";
import { lastList } from "../lists";

const tick = () => new Promise((r) => setTimeout(r, 0));
const party = (name: string) => ({ name, address: [], ids: [], payment: [] });
const computed = {
	identity: "acme",
	client: "example",
	currency: "EUR",
	issue_date: "2026-12-10",
	supply_date: "2026-12-10",
	due_date: "2027-01-09",
	from: party("ACME STUDIO DOO"),
	to: party("Example Ltd"),
	lines: [{ description: "Website", amount: 150000 }],
	blocks: [],
	tax_summary: [],
	totals: { subtotal: 150000, tax: 0, total: 150000 },
	warnings: [],
	number: "Q-01/2026",
};
const SENT = {
	path: "quotes/2026-12-10-example.toml",
	invoice: {
		kind: "quote",
		status: "sent",
		number: "Q-01/2026",
		client: "example",
		valid_until: "2027-01-09",
		lines: [{ description: "Website", amount: 150000 }],
	},
	computed,
	revision: "r1",
	owed: 0,
	overdue: false,
	credited: 0,
};
const card = (over: object) => ({
	path: SENT.path,
	number: "Q-01/2026",
	status: "sent",
	expired: false,
	client_name: "Example Ltd",
	client: "example",
	identity: "acme",
	issue_date: "2026-12-10",
	valid_until: "2027-01-09",
	total: 150000,
	currency: "EUR",
	problem: null,
	...over,
});

afterEach(cleanup);
beforeEach(() => {
	vi.clearAllMocks();
	lastList.quotes = null;
	localStorage.clear();
	api.commands.listClients.mockResolvedValue([]);
	api.commands.loadTax.mockResolvedValue({ file: { codes: [] }, revision: "r" });
	api.commands.listServices.mockResolvedValue({ cards: [], revision: "r" });
	api.commands.listBlocks.mockResolvedValue([]);
	api.commands.previewInvoice.mockResolvedValue(computed);
	api.commands.invoicePdfPages.mockResolvedValue(["data:image/png;base64,AAAA"]);
	api.commands.loadInvoice.mockResolvedValue(SENT);
});

async function openSent() {
	render(Harness);
	const rows = await screen.findByRole("list", { name: "Quotes" });
	await fireEvent.click(within(rows).getByRole("button", { name: /More/ }));
	await fireEvent.click(await screen.findByRole("menuitem", { name: "Details" }));
	await screen.findByRole("heading", { name: "Q-01/2026", level: 2 });
	await tick();
}

describe("Quotes", () => {
	it("offers the first quote", async () => {
		api.commands.listQuotes.mockResolvedValue([]);
		render(Harness);
		expect(await screen.findByText("No quotes yet.")).toBeTruthy();
		const draft = { ...SENT, invoice: { kind: "quote", status: "draft", lines: [] } };
		api.commands.newQuote.mockResolvedValue(draft);
		api.commands.loadInvoice.mockResolvedValue(draft);
		await fireEvent.click(screen.getByRole("button", { name: "New quote" }));
		await screen.findByRole("heading", { name: "Draft quote", level: 2 });
		expect(api.commands.newQuote).toHaveBeenCalledWith(null);
	});

	it("shows a sent quote past its day as Expired, and the answered ones", async () => {
		api.commands.listQuotes.mockResolvedValue([
			card({ expired: true }),
			card({ path: "quotes/b.toml", number: "Q-02/2026", status: "accepted" }),
			card({ path: "quotes/c.toml", number: "Q-03/2026", status: "invoiced" }),
		]);
		render(Harness);
		const rows = await screen.findByRole("list", { name: "Quotes" });
		expect(within(rows).getByText("Expired")).toBeTruthy();
		expect(within(rows).getByText("Accepted")).toBeTruthy();
		expect(within(rows).getByText("Invoiced")).toBeTruthy();
		expect(within(rows).getAllByText("Until 9 Jan 2027").length).toBe(3);
	});

	it("marks a sent quote accepted, and makes the invoice from it", async () => {
		api.commands.listQuotes.mockResolvedValue([card({})]);
		await openSent();
		expect((screen.getByLabelText("Valid until") as HTMLInputElement).value).toBe("2027-01-09");
		expect(screen.queryByRole("button", { name: "Send a reminder" })).toBeNull();
		const accepted = { ...SENT, invoice: { ...SENT.invoice, status: "accepted" }, revision: "r2" };
		api.commands.answerQuote.mockResolvedValue({ kind: "saved", file: accepted });
		await fireEvent.click(screen.getByRole("button", { name: "Mark accepted" }));
		await tick();
		expect(api.commands.answerQuote).toHaveBeenCalledWith(SENT.path, "r1", true);
		expect(screen.getByRole("status", { name: "Status" }).textContent).toContain("Accepted");

		api.commands.invoiceFromQuote.mockResolvedValue({
			kind: "made",
			draft: { ...SENT, path: "drafts/2026-12-10-example.toml" },
			quote: { ...accepted, invoice: { ...accepted.invoice, status: "invoiced" } },
		});
		await fireEvent.click(screen.getByRole("button", { name: "Make invoice" }));
		await tick();
		expect(api.commands.invoiceFromQuote).toHaveBeenCalledWith(SENT.path, "r2");
		expect(await screen.findByText("Section invoices")).toBeTruthy();
	});
});
