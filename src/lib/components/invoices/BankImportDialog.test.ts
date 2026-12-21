import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	pickCsv: vi.fn(),
	commands: {
		readBankStatement: vi.fn(),
		recordBankStatement: vi.fn(),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import BankImportDialog from "./BankImportDialog.svelte";
import Payments from "./Payments.svelte";

const COLUMNS = {
	header: 1,
	date: 0,
	amount: null,
	credit: 4,
	text: [2],
	payer: 1,
	currency: null,
	date_order: "dmy",
	account_currency: "EUR",
};
const row = (over: object) => ({
	line: 3,
	date: "2026-12-05",
	amount: 30000,
	currency: "EUR",
	payer: "Example Technologies Ltd",
	text: "Faktura EX 02 26",
	parts: [{ invoice: "invoices/acme/2026/ex-02-26.toml", number: "EX-02/26", pays: 30000 }],
	how: "number",
	pays_currency: "EUR",
	received: null,
	received_currency: null,
	note: null,
	already: null,
	problem: null,
	...over,
});
const EX2 = "invoices/acme/2026/ex-02-26.toml";
const EX3 = "invoices/acme/2026/ex-03-26.toml";
const BOTH = [
	{ invoice: EX2, number: "EX-02/26", pays: 30000 },
	{ invoice: EX3, number: "EX-03/26", pays: 45000 },
];
const STATEMENT = {
	name: "Statement-Dec.csv",
	headers: ["Datum", "Nalogodavac", "Svrha plaćanja", "Duguje", "Potražuje"],
	columns: COLUMNS,
	rows: [
		row({}),
		row({
			line: 4,
			date: "2026-12-06",
			amount: 45000,
			text: "Payment December",
			parts: [{ invoice: "invoices/acme/2026/ex-03-26.toml", number: "EX-03/26", pays: 45000 }],
			how: "amount",
		}),
	],
	open: [
		{ path: "invoices/acme/2026/ex-02-26.toml", number: "EX-02/26", client: "Example Tech", owed: 30000, currency: "EUR" },
		{ path: "invoices/acme/2026/ex-03-26.toml", number: "EX-03/26", client: "Example Tech", owed: 45000, currency: "EUR" },
	],
	problem: null,
};

afterEach(cleanup);
beforeEach(() => {
	vi.resetAllMocks();
	api.pickCsv.mockResolvedValue("/Users/me/Statement-Dec.csv");
	api.commands.readBankStatement.mockResolvedValue(STATEMENT);
	api.commands.recordBankStatement.mockResolvedValue({
		recorded: 1,
		proof: "payments/2026/Statement-Dec.csv",
		failed: [],
	});
});

const pick = async (field: string, name: string) => {
	await fireEvent.click(screen.getByLabelText(field));
	const option = await screen.findByRole("option", { name });
	await fireEvent.pointerUp(option, { pointerType: "mouse" });
};
const show = (onrecorded = vi.fn()) => {
	render(BankImportDialog, { props: { open: true, onrecorded } });
	return onrecorded;
};
const choose = async () => {
	await fireEvent.click(screen.getByRole("button", { name: "Choose a CSV file" }));
	return screen.findByRole("list", { name: "Payments in" });
};

describe("Payments from a bank statement", () => {
	// scenario: PAY-17
	it("shows each payment in with the invoice it pays and how it was found", async () => {
		show();
		const list = await choose();
		expect(api.commands.readBankStatement).toHaveBeenCalledWith("/Users/me/Statement-Dec.csv", null, {});
		expect(within(list).getByText("Pays 300.00 EUR, found by its number")).toBeTruthy();
		expect(within(list).getByText("Pays 450.00 EUR, found by its amount")).toBeTruthy();
		expect(screen.getByRole("status", { name: "Statement summary" }).textContent).toContain(
			"2 payments in, 2 to record",
		);
	});

	// scenario: PAY-18
	it("lets me choose a column the file doesn't name, and reads it again", async () => {
		api.commands.readBankStatement.mockResolvedValueOnce({
			...STATEMENT,
			headers: ["When", "Money", "What"],
			columns: { ...COLUMNS, header: 0, date: null, credit: null, text: [], payer: null },
			rows: [],
			problem: "Choose the columns that hold the date and the amount of money in.",
		});
		show();
		await fireEvent.click(screen.getByRole("button", { name: "Choose a CSV file" }));
		expect(await screen.findByText(/Choose the columns that hold the date/)).toBeTruthy();
		expect(screen.queryByRole("button", { name: /^Record/ })).toBeNull();
		await pick("Date", "When");
		await waitFor(() =>
			expect(api.commands.readBankStatement).toHaveBeenLastCalledWith(
				"/Users/me/Statement-Dec.csv",
				expect.objectContaining({ date: 0 }),
				{},
			),
		);
	});

	// scenario: PAY-19
	it("records the payments after I set one row to no invoice", async () => {
		const onrecorded = show();
		await choose();
		api.commands.readBankStatement.mockResolvedValueOnce({
			...STATEMENT,
			rows: [STATEMENT.rows[0], { ...STATEMENT.rows[1], parts: [], how: null }],
		});
		await pick("Line 4 pays", "No invoice");
		await waitFor(() =>
			expect(api.commands.readBankStatement).toHaveBeenLastCalledWith(
				"/Users/me/Statement-Dec.csv",
				COLUMNS,
				{ 4: [] },
			),
		);
		const record = await screen.findByRole("button", { name: "Record 1 payment" });
		await fireEvent.click(record);
		expect(api.commands.recordBankStatement).toHaveBeenCalledWith(
			"/Users/me/Statement-Dec.csv",
			COLUMNS,
			{ 4: [] },
		);
		await waitFor(() =>
			expect(onrecorded).toHaveBeenCalledWith(
				"Recorded 1 payment. The statement is kept in payments/2026/Statement-Dec.csv.",
			),
		);
	});

	// scenario: PAY-21
	it("says a row is recorded already, and doesn't count it", async () => {
		api.commands.readBankStatement.mockResolvedValue({
			...STATEMENT,
			rows: [row({ already: "EX-02/26", parts: [{ invoice: "invoices/acme/2026/ex-02-26.toml", number: "EX-02/26", pays: 0 }] })],
		});
		show();
		const list = await choose();
		expect(within(list).getByText("Already recorded on EX-02/26")).toBeTruthy();
		expect(
			screen.getByRole("button", { name: "Record 0 payments" }).hasAttribute("disabled"),
		).toBe(true);
	});

	// scenario: PAY-22
	it("shows money in another currency paying an invoice in full", async () => {
		api.commands.readBankStatement.mockResolvedValue({
			...STATEMENT,
			rows: [
				row({
					amount: 11725000,
					currency: "RSD",
					parts: [{ invoice: "invoices/acme/2026/ex-04-26.toml", number: "EX-04/26", pays: 100000 }],
					received: 11725000,
					received_currency: "RSD",
				}),
			],
		});
		show();
		const list = await choose();
		expect(within(list).getByText("Pays 1,000.00 EUR in full, found by its number")).toBeTruthy();
		expect(within(list).getByText("117,250.00 RSD arrived")).toBeTruthy();
	});

	// scenario: PAY-23
	it("shows one payment paying several invoices, and counts each", async () => {
		api.commands.readBankStatement.mockResolvedValue({
			...STATEMENT,
			rows: [row({ amount: 80000, text: "EX-02/26, EX-03/26", parts: BOTH, note: "50.00 EUR more than owed arrived; 750.00 EUR is recorded." })],
		});
		show();
		const list = await choose();
		expect(
			within(list).getByText("Pays 300.00 EUR on EX-02/26 and 450.00 EUR on EX-03/26, found by their numbers"),
		).toBeTruthy();
		expect(screen.getByRole("button", { name: "Record 2 payments" })).toBeTruthy();
	});

	// scenario: PAY-24
	it("says several invoices were found by the amount", async () => {
		api.commands.readBankStatement.mockResolvedValue({
			...STATEMENT,
			rows: [row({ amount: 75000, text: "December", how: "amount", parts: BOTH })],
		});
		show();
		const list = await choose();
		expect(
			within(list).getByText("Pays 300.00 EUR on EX-02/26 and 450.00 EUR on EX-03/26, found by their amount"),
		).toBeTruthy();
	});

	// scenario: PAY-25
	it("lets me set a payment to pay another invoice, and take it off again", async () => {
		api.commands.readBankStatement.mockResolvedValue({ ...STATEMENT, rows: [row({})] });
		show();
		await choose();
		api.commands.readBankStatement.mockResolvedValue({
			...STATEMENT,
			rows: [row({ how: "chosen", parts: [BOTH[0], { ...BOTH[1], pays: 0 }] })],
		});
		await pick("Line 3 also pays", "EX-03/26 · Example Tech · 450.00 EUR owed");
		await waitFor(() =>
			expect(api.commands.readBankStatement).toHaveBeenLastCalledWith("/Users/me/Statement-Dec.csv", COLUMNS, {
				3: [EX2, EX3],
			}),
		);
		const list = screen.getByRole("list", { name: "Payments in" });
		expect(within(list).getByText("Pays 300.00 EUR on EX-02/26 and nothing on EX-03/26, chosen")).toBeTruthy();
		await fireEvent.click(await screen.findByRole("button", { name: "Remove EX-03/26 from line 3" }));
		await waitFor(() =>
			expect(api.commands.readBankStatement).toHaveBeenLastCalledWith("/Users/me/Statement-Dec.csv", COLUMNS, {
				3: [EX2],
			}),
		);
	});
});

describe("A payment's proof", () => {
	// scenario: PAY-20
	it("shows the statement a payment was recorded from, and opens it", async () => {
		const onproof = vi.fn();
		render(Payments, {
			props: {
				payments: [
					{ date: "2026-12-05", amount: 30000, method: "bank", note: "Faktura EX 02 26", proof: "payments/2026/Statement-Dec.csv" },
				],
				owed: 0,
				currency: "EUR",
				onpay: vi.fn(),
				onremove: vi.fn(),
				onproof,
			},
		});
		const button = screen.getByRole("button", {
			name: "Show Statement-Dec.csv, the proof of the payment of 5 Dec 2026",
		});
		await fireEvent.click(button);
		expect(onproof).toHaveBeenCalledWith("payments/2026/Statement-Dec.csv");
	});
});
