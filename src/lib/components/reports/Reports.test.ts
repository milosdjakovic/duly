import { cleanup, fireEvent, render, screen, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	onVaultChanged: () => () => {},
	pickFolder: vi.fn(async () => "/tmp/out"),
	commands: {
		reportPeriods: vi.fn(),
		listClients: vi.fn(),
		listCompanies: vi.fn(),
		reportIncome: vi.fn(),
		reportUnpaid: vi.fn(),
		reportTax: vi.fn(),
		exportReportCsv: vi.fn(async () => "/tmp/out/income 2026-01-01 to 2026-12-31.csv"),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));
const shell = vi.hoisted(() => ({ showInvoices: vi.fn(), help: null }));
vi.mock("../shell.svelte", async (importOriginal) => ({
	...(await importOriginal<object>()),
	useShell: () => shell,
}));

import Reports from "./Reports.svelte";
import { forgetLists } from "../lists";

const tick = () => new Promise((r) => setTimeout(r, 0));
const choose = async (label: string, option: string) => {
	await fireEvent.click(screen.getByLabelText(label));
	await fireEvent.pointerUp(await screen.findByRole("option", { name: option }), {
		pointerType: "mouse",
	});
};
const row = (label: string, billed: number, received: number, invoices: number) => ({
	label,
	currency: "EUR",
	billed,
	received,
	invoices,
});

beforeEach(() => {
	api.commands.reportPeriods.mockResolvedValue([
		{ id: "this-year", label: "This year", from: "2026-01-01", to: "2026-12-31" },
		{ id: "last-year", label: "Last year", from: "2025-01-01", to: "2025-12-31" },
	]);
	api.commands.listClients.mockResolvedValue([
		{ slug: "example", name: "Example Ltd" },
		{ slug: "other", name: "Other Ltd" },
	]);
	api.commands.listCompanies.mockResolvedValue([
		{ slug: "acme", name: "Acme" },
		{ slug: "beta", name: "Beta" },
	]);
	api.commands.reportIncome.mockResolvedValue({
		by_month: [row("Mar 2026", 100000, 0, 1), row("Apr 2026", 0, 40000, 0)],
		by_client: [row("Example Ltd", 100000, 40000, 1)],
		totals: [row("Total", 100000, 40000, 1)],
	});
	api.commands.reportUnpaid.mockResolvedValue({
		as_of: "2026-12-14",
		groups: ["Not due yet", "1 to 30 days", "31 to 60 days", "61 to 90 days", "More than 90 days"],
		rows: [
			{
				client_name: "Example Ltd",
				client: "example",
				currency: "EUR",
				groups: [10000, 0, 20000, 0, 0],
				owed: 30000,
				invoices: 2,
			},
		],
		totals: [
			{
				client_name: "Total",
				client: null,
				currency: "EUR",
				groups: [10000, 0, 20000, 0, 0],
				owed: 30000,
				invoices: 2,
			},
		],
	});
	api.commands.reportTax.mockResolvedValue({
		rows: [
			{
				company: "acme",
				company_name: "Acme",
				currency: "EUR",
				category: "S",
				rate_bp: 2000,
				codes: ["Serbian VAT 20 %"],
				invoices: 2,
				base: 290000,
				tax: 58000,
			},
		],
	});
});
afterEach(() => {
	cleanup();
	vi.clearAllMocks();
	forgetLists();
});

describe("Reports", () => {
	// scenario: NAV-19
	it("comes back at once with the report it showed last, at its full size", async () => {
		render(Reports);
		await screen.findByRole("region", { name: "By month" });
		cleanup();
		api.commands.reportPeriods.mockReturnValueOnce(new Promise(() => {}));
		api.commands.reportIncome.mockReturnValueOnce(new Promise(() => {}));
		render(Reports);
		await tick();
		expect(screen.getByRole("region", { name: "By month" })).toBeTruthy();
		expect(screen.getByRole("region", { name: "By client" })).toBeTruthy();
		expect(screen.getByLabelText("Company")).toBeTruthy();
		expect(screen.queryByRole("status")).toBeNull();
	});

	it("shows this year's income by month and by client, with totals", async () => {
		render(Reports);
		await tick();
		await tick();
		expect(api.commands.reportIncome).toHaveBeenLastCalledWith({
			from: "2026-01-01",
			to: "2026-12-31",
			company: null,
			client: null,
		});
		const months = screen.getByRole("region", { name: "By month" });
		const mar = within(months).getByRole("row", { name: /Mar 2026/ });
		expect(mar.textContent).toContain("1,000.00");
		expect(within(months).getByRole("row", { name: /Total/ }).textContent).toContain("400.00");
		expect(screen.getByRole("region", { name: "By client" })).toBeTruthy();
		expect(screen.getByLabelText("Company")).toBeTruthy();
	});

	it("asks again for another period or client", async () => {
		render(Reports);
		await tick();
		await tick();
		await choose("Period", "Last year");
		await tick();
		expect(api.commands.reportIncome).toHaveBeenLastCalledWith(
			expect.objectContaining({ from: "2025-01-01", to: "2025-12-31" }),
		);
		await choose("Client", "Other Ltd");
		await tick();
		expect(api.commands.reportIncome).toHaveBeenLastCalledWith(
			expect.objectContaining({ client: "other" }),
		);
	});

	it("shows what is owed by age, as of today, without a period", async () => {
		render(Reports);
		await tick();
		await fireEvent.click(screen.getByRole("tab", { name: "Unpaid" }));
		await tick();
		await tick();
		expect(screen.queryByRole("combobox", { name: "Period" })).toBeNull();
		expect(screen.getByText(/As of today, 14 Dec 2026/)).toBeTruthy();
		const r = screen.getByRole("row", { name: /Example Ltd/ });
		expect(r.textContent).toContain("100.00");
		expect(r.textContent).toContain("300.00");
		await fireEvent.click(within(r).getByRole("button", { name: "Invoices of Example Ltd" }));
		expect(shell.showInvoices).toHaveBeenLastCalledWith({
			client: "example",
			company: null,
			status: "outstanding",
		});
		// With a company picked, Invoices opens to that company's too.
		await choose("Company", "Beta");
		await tick();
		await tick();
		await fireEvent.click(screen.getByRole("button", { name: "Invoices of Example Ltd" }));
		expect(shell.showInvoices).toHaveBeenLastCalledWith(
			expect.objectContaining({ client: "example", company: "beta" }),
		);
	});

	it("shows tax per rate with its codes", async () => {
		render(Reports);
		await tick();
		await fireEvent.click(screen.getByRole("tab", { name: "Tax" }));
		await tick();
		await tick();
		const r = screen.getByRole("row", { name: /20 % \(S\)/ });
		expect(r.textContent).toContain("Serbian VAT 20 %");
		expect(r.textContent).toContain("2,900.00");
		expect(r.textContent).toContain("580.00");
	});

	it("saves the open report as CSV and says where", async () => {
		render(Reports);
		await tick();
		await tick();
		await fireEvent.click(screen.getByRole("button", { name: "Save as CSV" }));
		await tick();
		await tick();
		expect(api.commands.exportReportCsv).toHaveBeenCalledWith(
			"income",
			expect.objectContaining({ from: "2026-01-01" }),
			"/tmp/out",
		);
		expect(screen.getByRole("status").textContent).toContain("income 2026-01-01 to 2026-12-31.csv");
	});

	it("says when a period has nothing in it", async () => {
		api.commands.reportIncome.mockResolvedValue({ by_month: [], by_client: [], totals: [] });
		render(Reports);
		await tick();
		await tick();
		expect(screen.getByText("Nothing in this period.")).toBeTruthy();
		expect(screen.getByRole("button", { name: "Save as CSV" }).hasAttribute("disabled")).toBe(true);
	});

	it("never shows a result asked for another filter", async () => {
		render(Reports);
		await tick();
		await fireEvent.click(screen.getByRole("tab", { name: "Tax" }));
		await tick();
		await tick();
		expect(screen.getByRole("row", { name: /20 %/ })).toBeTruthy();
		await fireEvent.click(screen.getByRole("tab", { name: "Income" }));
		await tick();
		await choose("Client", "Other Ltd");
		await tick();
		// Tax for the new client hasn't come back yet: the old client's rows don't show meanwhile.
		api.commands.reportTax.mockReturnValue(new Promise(() => {}));
		await fireEvent.click(screen.getByRole("tab", { name: "Tax" }));
		await tick();
		expect(screen.queryByRole("row", { name: /20 %/ })).toBeNull();
		expect(screen.getByRole("button", { name: "Save as CSV" }).hasAttribute("disabled")).toBe(true);
	});

	it("tells a no-code row apart", async () => {
		api.commands.reportTax.mockResolvedValue({
			rows: [
				{
					company: "acme",
					company_name: "Acme",
					currency: "EUR",
					category: "",
					rate_bp: 0,
					codes: [],
					invoices: 1,
					base: 50000,
					tax: 0,
				},
			],
		});
		render(Reports);
		await tick();
		await fireEvent.click(screen.getByRole("tab", { name: "Tax" }));
		await tick();
		await tick();
		expect(screen.getByRole("row", { name: /No tax code/ }).textContent).toContain("500.00");
	});
});
