import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import type { Line } from "$lib/api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	onVaultChanged: () => () => {},
	pickFolder: vi.fn(),
	pickCsv: vi.fn(),
	onQuitRequested: () => () => {},
	commands: {
		setUnsaved: vi.fn(async () => null),
		quit: vi.fn(async () => null),
		listInvoices: vi.fn(),
		newInvoice: vi.fn(),
		loadInvoice: vi.fn(),
		previewInvoice: vi.fn(),
		saveInvoice: vi.fn(),
		sendInvoice: vi.fn(),
		deleteInvoiceDraft: vi.fn(),
		invoiceLineFromService: vi.fn(),
		invoicePdfPages: vi.fn(),
		exportFolder: vi.fn(),
		exportInvoicePdf: vi.fn(),
		revealInvoicePdf: vi.fn(),
		invoiceEmail: vi.fn(),
		invoiceEmailPreview: vi.fn(),
		sendInvoiceEmail: vi.fn(),
		prepareInvoiceEmail: vi.fn(),
		reminderEmail: vi.fn(),
		sendReminder: vi.fn(),
		remindByHand: vi.fn(),
		recordPayment: vi.fn(),
		checkImport: vi.fn(),
		runImport: vi.fn(),
		batchEmail: vi.fn(),
		sendTogether: vi.fn(),
		sendEach: vi.fn(),
		removePayment: vi.fn(),
		setPaymentReceived: vi.fn(),
		cancelInvoice: vi.fn(),
		makeCreditNote: vi.fn(),
		unlockInvoice: vi.fn(),
		listClients: vi.fn(),
		loadTax: vi.fn(),
		listServices: vi.fn(),
		listBlocks: vi.fn(),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import { helpText } from "../record/help";
import Harness from "./test/Harness.svelte";
import { lastList } from "../lists";
import { forgetPdfs } from "./pdfCache";

const tick = () => new Promise((r) => setTimeout(r, 0));
const party = (name: string) => ({ name, address: [], ids: [], payment: [] });
const computed = (over: object = {}) => ({
	identity: "acme",
	client: "example",
	currency: "EUR",
	issue_date: "2026-12-08",
	supply_date: "2026-12-04",
	due_date: "2026-12-29",
	from: party("ACME STUDIO DOO"),
	to: party("Example Ltd"),
	lines: [
		{ description: "Website", amount: 120000, tax: { code: "abroad", category: "O", rate_bp: 0 } },
	],
	blocks: [],
	tax_summary: [{ category: "O", rate_bp: 0, base: 120000, tax: 0, note: "VAT not charged." }],
	totals: { subtotal: 120000, tax: 0, total: 120000 },
	warnings: [],
	...over,
});
const DRAFT = {
	path: "drafts/2026-12-08-example.toml",
	invoice: {
		status: "draft",
		client: "example",
		lines: [{ description: "Website", amount: 120000 }],
	},
	computed: computed(),
	revision: "r1",
	owed: 0,
	overdue: false,
};
const card = (over: object) => ({
	path: "drafts/a.toml",
	number: null,
	status: "draft",
	client_name: "Example Ltd",
	client: "example",
	identity: "acme",
	issue_date: null,
	due_date: null,
	period_start: null,
	period_end: null,
	total: 120000,
	currency: "EUR",
	owed: 0,
	overdue: false,
	problem: null,
	...over,
});

afterEach(cleanup);
beforeEach(() => {
	forgetPdfs();
	vi.clearAllMocks();
	// The list remembered from the test before mustn't show first.
	lastList.invoices = null;
	// More starts closed.
	localStorage.clear();
	api.commands.listClients.mockResolvedValue([
		{
			slug: "example",
			name: "Example Ltd",
			country: "GB",
			currency: null,
			tags: [],
			problem: null,
		},
	]);
	api.commands.loadTax.mockResolvedValue({
		file: { codes: [{ id: "abroad", label: "No VAT: abroad" }] },
		revision: "r",
	});
	api.commands.listServices.mockResolvedValue({ cards: [], revision: "r" });
	api.commands.listBlocks.mockResolvedValue([]);
	api.commands.previewInvoice.mockResolvedValue(computed());
	api.commands.invoicePdfPages.mockResolvedValue(["data:image/png;base64,AAAA"]);
	api.commands.exportFolder.mockResolvedValue(null);
	api.commands.invoiceEmail.mockResolvedValue(EMAIL);
	api.commands.invoiceEmailPreview.mockResolvedValue("<p>Hello</p>");
});

const EMAIL = {
	to: ["accounts@example.com"],
	cc: [],
	bcc: [],
	subject: "Invoice EX-01/26 from Acme",
	body: "Please find attached invoice EX-01/26.",
	account: {
		id: "work",
		name: "Work",
		email: "me@example.com",
		bcc_self: false,
		has_password: true,
	},
	template: "default",
	warnings: [],
};

/** Opens a sent invoice from its row's More menu, like a user who wants to change it. */
async function openSent(over: object = {}, file: object = {}) {
	const sent = {
		...DRAFT,
		...file,
		path: "invoices/a/2026/x.toml",
		invoice: { ...DRAFT.invoice, status: "sent", number: "EX-01/26", ...over },
	};
	api.commands.listInvoices.mockResolvedValue([
		card({ path: sent.path, number: "EX-01/26", status: "sent" }),
	]);
	api.commands.loadInvoice.mockResolvedValue(sent);
	render(Harness);
	await fireEvent.click(
		await screen.findByRole("button", { name: "PDF EX-01/26 for Example Ltd" }),
	);
	await screen.findByRole("region", { name: "PDF of EX-01/26" });
	await fireEvent.click(screen.getByRole("button", { name: "Details" }));
	await screen.findByRole("heading", { name: "EX-01/26", level: 2 });
	await tick();
	return sent;
}

async function openDraft(file: object = DRAFT) {
	api.commands.listInvoices.mockResolvedValue([card({ path: DRAFT.path })]);
	api.commands.loadInvoice.mockResolvedValue(file);
	render(Harness);
	await fireEvent.click(await screen.findByRole("button", { name: "Edit Draft for Example Ltd" }));
	await screen.findByRole("heading", { name: "Draft invoice", level: 2 });
	await tick();
}

/** Presses Send, checks the dialog's PDF, and presses `button` (by default I sent it myself). */
async function send(title: string, button = "I sent it myself") {
	await fireEvent.click(screen.getByRole("button", { name: "Send" }));
	const dialog = await screen.findByRole("dialog", { name: title });
	await fireEvent.click(within(dialog).getByRole("tab", { name: "PDF" }));
	await within(dialog).findByRole("img", { name: "Page 1 of 1" });
	const text = dialog.cloneNode(true) as HTMLElement;
	await fireEvent.click(within(dialog).getByRole("button", { name: button }));
	await tick();
	return text;
}

describe("Invoices", () => {
	it("explains invoices and offers the first one", async () => {
		api.commands.listInvoices.mockResolvedValue([]);
		render(Harness);
		expect(await screen.findByText("No invoices yet.")).toBeTruthy();
		expect(await helpText("About invoices")).toContain("It gets its number when it's sent");
		expect(screen.getByRole("button", { name: "New invoice" })).toBeTruthy();
	});

	// scenario: SCHED-10
	it("sends several drafts in one email I can edit, and says how each went", async () => {
		api.commands.listInvoices.mockResolvedValue([
			card({ period_start: "2026-11-16", period_end: "2026-11-20" }),
			card({ path: "drafts/b.toml", period_start: "2026-11-23", period_end: "2026-11-27" }),
		]);
		api.commands.batchEmail.mockResolvedValue({
			to: ["accounts@example.co.uk"],
			cc: [],
			subject: "Invoices from ACME for 16/11/2026 to 27/11/2026",
			body: "Hello",
			bcc: ["books@example.com"],
			account: {
				id: "w",
				name: "Work",
				email: "me@example.com",
				bcc_self: false,
				has_password: true,
			},
			template: "default",
			warnings: [],
		});
		api.commands.sendTogether.mockResolvedValue([
			{ path: "invoices/a.toml", number: "EX-01/26", problem: null },
			{ path: "invoices/b.toml", number: "EX-02/26", problem: null },
		]);
		render(Harness);
		await fireEvent.click(await screen.findByRole("button", { name: "Send drafts" }));
		const list = await screen.findByRole("list", { name: "Drafts to send" });
		// Nothing is ticked until I choose: other drafts in the vault aren't sent by accident.
		const boxes = within(list).getAllByRole("checkbox");
		expect(boxes.map((b) => b.getAttribute("aria-checked"))).toEqual(["false", "false"]);
		expect(
			screen.getByRole("button", { name: "Send 0 in one email" }).hasAttribute("disabled"),
		).toBe(true);
		await fireEvent.click(boxes[0]);
		await fireEvent.click(boxes[1]);
		await tick();
		expect(api.commands.batchEmail).toHaveBeenLastCalledWith(["drafts/a.toml", "drafts/b.toml"]);
		const subject = screen.getByLabelText("Subject") as HTMLInputElement;
		expect(subject.value).toBe("Invoices from ACME for 16/11/2026 to 27/11/2026");
		await fireEvent.input(subject, { target: { value: "Weeks 47 and 48" } });
		// Changing the choice fills the email in again, but keeps what I wrote.
		await fireEvent.click(boxes[1]);
		await fireEvent.click(boxes[1]);
		await tick();
		expect(subject.value).toBe("Weeks 47 and 48");
		await fireEvent.click(screen.getByRole("button", { name: "Send 2 in one email" }));
		await tick();
		expect(api.commands.sendTogether).toHaveBeenCalledWith(["drafts/a.toml", "drafts/b.toml"], {
			to: ["accounts@example.co.uk"],
			cc: [],
			bcc: ["books@example.com"],
			subject: "Weeks 47 and 48",
			body: "Hello",
		});
		const done = screen.getByRole("list", { name: "How each went" });
		expect(within(done).getByText("EX-02/26")).toBeTruthy();
		expect(screen.getByText("2 of 2 sent.")).toBeTruthy();
	});

	// scenario: SCHED-11
	it("drafts for different clients or companies go one email each", async () => {
		api.commands.listInvoices.mockResolvedValue([
			card({}),
			// Same name, billed by another company: still its own email.
			card({ path: "drafts/b.toml", identity: "other-co" }),
		]);
		api.commands.sendEach.mockResolvedValue([
			{ path: "invoices/a.toml", number: "EX-01/26", problem: null },
			{ path: "drafts/b.toml", number: null, problem: "It needs a first number." },
		]);
		render(Harness);
		await fireEvent.click(await screen.findByRole("button", { name: "Send drafts" }));
		const list = await screen.findByRole("list", { name: "Drafts to send" });
		for (const box of within(list).getAllByRole("checkbox")) await fireEvent.click(box);
		expect(screen.queryByLabelText("Subject")).toBeNull();
		await fireEvent.click(screen.getByRole("button", { name: "Send 2 emails" }));
		await tick();
		expect(api.commands.sendEach).toHaveBeenCalledWith(["drafts/a.toml", "drafts/b.toml"]);
		expect(api.commands.sendTogether).not.toHaveBeenCalled();
		expect(screen.getByText("It needs a first number.")).toBeTruthy();
		expect(screen.getByText("1 of 2 sent.")).toBeTruthy();
	});

	// scenario: SCHED-09
	it("tells drafts apart by their period", async () => {
		api.commands.listInvoices.mockResolvedValue([
			card({ period_start: "2026-11-16", period_end: "2026-11-20" }),
			card({ path: "drafts/b.toml", period_start: "2026-11-30", period_end: "2026-12-04" }),
		]);
		render(Harness);
		const list = await screen.findByRole("list", { name: "Invoices" });
		const rows = within(list)
			.getAllByRole("listitem")
			.map((r) => r.textContent?.replace(/\s+/g, " ").replace(/Sept/g, "Sep").trim());
		expect(rows).toEqual([
			"Draft Example Ltd 16 Nov to 20 Nov 2026 1,200.00 EUR Draft Edit",
			"Draft Example Ltd 30 Nov to 4 Dec 2026 1,200.00 EUR Draft Edit",
		]);
	});

	it("lists drafts and issued invoices with their client, date, total and status", async () => {
		api.commands.listInvoices.mockResolvedValue([
			card({}),
			card({
				path: "invoices/a/2026/ex-01-26.toml",
				number: "EX-01/26",
				status: "sent",
				issue_date: "2026-12-01",
				total: 30000,
			}),
		]);
		render(Harness);
		const list = await screen.findByRole("list", { name: "Invoices" });
		const rows = within(list)
			.getAllByRole("listitem")
			.map((r) => r.textContent?.replace(/\s+/g, " ").trim());
		expect(rows).toEqual([
			"Draft Example Ltd 1,200.00 EUR Draft Edit",
			"EX-01/26 Example Ltd 1 Dec 2026 300.00 EUR Sent PDF",
		]);
		// A sent invoice's PDF is its main action, not editing; the row itself does nothing.
		expect(within(list).getByRole("button", { name: "PDF EX-01/26 for Example Ltd" })).toBeTruthy();
		expect(
			within(list).getByRole("button", { name: "More for EX-01/26 for Example Ltd" }),
		).toBeTruthy();
		expect(within(list).getAllByRole("listitem")[0].closest("button")).toBeNull();
	});

	it("makes a draft and opens it from New invoice", async () => {
		api.commands.listInvoices.mockResolvedValue([card({})]);
		api.commands.newInvoice.mockResolvedValue(DRAFT);
		api.commands.loadInvoice.mockResolvedValue(DRAFT);
		render(Harness);
		await fireEvent.click(await screen.findByRole("button", { name: "New invoice" }));
		expect(await screen.findByRole("heading", { name: "Draft invoice", level: 2 })).toBeTruthy();
		expect(api.commands.newInvoice).toHaveBeenCalledWith(null);
		expect(api.commands.loadInvoice).toHaveBeenCalledWith(DRAFT.path);
	});

	// scenario: NAV-06
	it("New invoice and Import invoices from the command palette", async () => {
		api.commands.listInvoices.mockResolvedValue([card({})]);
		api.commands.newInvoice.mockResolvedValue(DRAFT);
		api.commands.loadInvoice.mockResolvedValue(DRAFT);
		render(Harness);
		await screen.findByRole("button", { name: "New invoice" });
		const palette = async (text: string) => {
			await fireEvent.keyDown(window, { key: "k", metaKey: true });
			const field = screen.getByRole("combobox", { name: "Go to or do" });
			await fireEvent.input(field, { target: { value: text } });
			await waitFor(() =>
				expect(screen.getAllByRole("option")[0].textContent).toContain(text.slice(1)),
			);
			await fireEvent.keyDown(field, { key: "Enter" });
		};
		await palette(">Import invoices");
		expect(await screen.findByRole("dialog", { name: "Import past invoices" })).toBeTruthy();
		await fireEvent.keyDown(document.activeElement ?? document.body, { key: "Escape" });
		await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
		await palette(">New invoice");
		expect(await screen.findByRole("heading", { name: "Draft invoice", level: 2 })).toBeTruthy();
		expect(api.commands.newInvoice).toHaveBeenCalledWith(null);
	});

	// scenario: INV-21
	it("opens short: client, description and amount, total; the rest under More", async () => {
		await openDraft({
			...DRAFT,
			invoice: {
				...DRAFT.invoice,
				lines: [{ description: "Week 37", quantity: 1, unit: "week", rate: 30000, amount: 30000 }],
			},
			computed: computed({ due_date: "2026-12-30" }),
		});
		expect(screen.getByLabelText("Client")).toBeTruthy();
		expect(screen.getByLabelText("Description of line 1")).toBeTruthy();
		expect(screen.queryByLabelText("Quantity of line 1")).toBeNull();
		expect(screen.queryByLabelText("Issue date")).toBeNull();
		expect(screen.queryByRole("group", { name: "From" })).toBeNull();
		const more = screen.getByRole("button", { name: /^More/ });
		expect(more.getAttribute("aria-expanded")).toBe("false");
		expect(screen.getByText("Due 30 Dec 2026")).toBeTruthy();

		// Quantity 1 and a rate: the amount typed is the rate.
		const amount = screen.getByLabelText("Amount of line 1") as HTMLInputElement;
		expect(amount.value).toBe("300.00");
		await fireEvent.input(amount, { target: { value: "350" } });
		await new Promise((r) => setTimeout(r, 400));
		const sent = api.commands.previewInvoice.mock.calls.at(-1)?.[0] as { lines: Line[] };
		expect(sent.lines[0]).toMatchObject({ quantity: 1, rate: 35000 });

		await fireEvent.click(more);
		expect(screen.getByLabelText("Issue date")).toBeTruthy();
		expect(screen.getByRole("textbox", { name: "Notes" })).toBeTruthy();
		expect(screen.getByRole("group", { name: "From" })).toBeTruthy();
		expect(localStorage.getItem("invoice.more")).toBe("open");
	});

	// scenario: TAX-12
	it("sets one tax code for the whole invoice under More", async () => {
		await openDraft();
		await fireEvent.click(screen.getByRole("button", { name: /^More/ }));
		await fireEvent.click(screen.getByLabelText("Tax for this invoice"));
		const option = await screen.findByRole("option", { name: "No VAT: abroad" });
		await fireEvent.pointerUp(option, { pointerType: "mouse" });
		await waitFor(() =>
			expect((api.commands.previewInvoice.mock.calls.at(-1)?.[0] as { tax?: string }).tax).toBe(
				"abroad",
			),
		);
		// Closed, More still says it.
		await fireEvent.click(screen.getByRole("button", { name: /^Less/ }));
		expect(screen.getByText(/No VAT: abroad for every line/)).toBeTruthy();
	});

	it("keeps the whole-invoice code to drafts: a numbered invoice's lines keep their tax", async () => {
		await openSent({ status: "issued" });
		await fireEvent.click(screen.getByRole("button", { name: /^More/ }));
		expect((screen.getByLabelText("Tax for this invoice") as HTMLButtonElement).disabled).toBe(
			true,
		);
	});

	// scenario: REMIND-02
	it("sends a reminder about a sent invoice still owed, and says how many went", async () => {
		api.commands.invoicePdfPages.mockResolvedValue(["data:image/png;base64,AA"]);
		api.commands.reminderEmail.mockResolvedValue({
			...EMAIL,
			subject: "Reminder: invoice EX-01/26",
			template: "reminder-1",
		});
		const sent = await openSent({}, { owed: 30000 });
		const reminded = {
			...sent,
			invoice: {
				...sent.invoice,
				history: [{ at: "2026-12-30T10:00:00+01:00", event: "reminded", detail: "Reminder 1." }],
			},
			owed: 30000,
		};
		api.commands.sendReminder.mockResolvedValue({ file: reminded, copy_problem: null });
		await fireEvent.click(screen.getByRole("button", { name: "Send a reminder" }));
		const dialog = await screen.findByRole("dialog", { name: "Remind about EX-01/26" });
		await vi.waitFor(() =>
			expect((within(dialog).getByLabelText("Subject") as HTMLInputElement).value).toBe(
				"Reminder: invoice EX-01/26",
			),
		);
		expect(api.commands.reminderEmail).toHaveBeenCalledWith("invoices/a/2026/x.toml");
		await fireEvent.click(within(dialog).getByRole("button", { name: "Send reminder" }));
		await tick();
		expect(api.commands.sendReminder).toHaveBeenCalledWith(
			"invoices/a/2026/x.toml",
			expect.objectContaining({ subject: "Reminder: invoice EX-01/26" }),
		);
		expect(await screen.findByText("1 reminder sent")).toBeTruthy();
		expect(screen.getByText(/Reminder sent to accounts@example.com/)).toBeTruthy();
	});

	// scenario: MAIL-18
	it("says when a reminder went but its copy in Sent didn't save", async () => {
		api.commands.reminderEmail.mockResolvedValue({ ...EMAIL, template: "reminder-1" });
		const sent = await openSent({}, { owed: 30000 });
		api.commands.sendReminder.mockResolvedValue({
			file: sent,
			copy_problem: "The email went, but its copy wasn't saved to Sent: no such folder",
		});
		await fireEvent.click(screen.getByRole("button", { name: "Send a reminder" }));
		const dialog = await screen.findByRole("dialog", { name: "Remind about EX-01/26" });
		await vi.waitFor(() =>
			expect((within(dialog).getByLabelText("Subject") as HTMLInputElement).value).not.toBe(""),
		);
		await fireEvent.click(within(dialog).getByRole("button", { name: "Send reminder" }));
		expect(await screen.findByText(/its copy wasn't saved to Sent: no such folder/)).toBeTruthy();
	});

	it("offers no reminder for a paid invoice or a draft", async () => {
		await openSent({ status: "paid" }, { owed: 0 });
		expect(screen.queryByRole("button", { name: "Send a reminder" })).toBeNull();
	});

	// scenario: INV-22
	it("opens a line with a quantity or its own tax whole, and any line on request", async () => {
		await openDraft({
			...DRAFT,
			invoice: {
				...DRAFT.invoice,
				lines: [
					{ description: "Hours", quantity: 8, rate: 5000, amount: 40000 },
					{ description: "Setup", amount: 10000, tax: { code: "abroad" } },
					{ description: "Website", amount: 120000 },
				],
			},
		});
		expect(screen.getByLabelText("Quantity of line 1")).toBeTruthy();
		expect(screen.getByLabelText("Tax of line 2")).toBeTruthy();
		expect(screen.queryByLabelText("Quantity of line 3")).toBeNull();
		await fireEvent.click(screen.getByRole("button", { name: "Quantity, rate and tax of line 3" }));
		expect(screen.getByLabelText("Quantity of line 3")).toBeTruthy();

		// Typing 12 over the 8 goes through 1 (and nothing): the line stays open meanwhile.
		const qty = screen.getByLabelText("Quantity of line 1");
		for (const v of ["", "1", "12"]) await fireEvent.input(qty, { target: { value: v } });
		expect(screen.getByLabelText("Quantity of line 1")).toBe(qty);
	});

	it("keeps a short line's amount field while I clear and retype it", async () => {
		await openDraft({
			...DRAFT,
			invoice: {
				...DRAFT.invoice,
				lines: [{ description: "Week", quantity: 1, unit: "week", rate: 30000, amount: 30000 }],
			},
		});
		const amount = screen.getByLabelText("Amount of line 1") as HTMLInputElement;
		await fireEvent.input(amount, { target: { value: "" } });
		expect(screen.getByLabelText("Amount of line 1")).toBe(amount);
		await fireEvent.input(amount, { target: { value: "350" } });
		await new Promise((r) => setTimeout(r, 400));
		const sent = api.commands.previewInvoice.mock.calls.at(-1)?.[0] as { lines: Line[] };
		expect(sent.lines[0]).toMatchObject({ quantity: 1, unit: "week", rate: 35000 });
	});

	// scenario: INV-10
	it("shows the parties, tax and total Rust works out for the draft", async () => {
		await openDraft();
		await fireEvent.click(screen.getByRole("button", { name: /^More/ }));
		expect(
			within(screen.getByRole("group", { name: "From" })).getByText("ACME STUDIO DOO"),
		).toBeTruthy();
		expect(within(screen.getByRole("group", { name: "To" })).getByText("Example Ltd")).toBeTruthy();
		expect(screen.getByLabelText("Total").textContent).toBe("1,200.00 EUR");
		expect(screen.getByText("VAT not charged.")).toBeTruthy();
		expect(screen.getByRole("button", { name: "Send" })).toBeTruthy();
	});

	it("keeps a typed amount when the currency changes to one with other decimals", async () => {
		await openDraft();
		// The client turns out to pay in yen: Rust now says JPY.
		api.commands.previewInvoice.mockResolvedValue(computed({ currency: "JPY" }));
		const amount = screen.getByLabelText("Amount of line 1") as HTMLInputElement;
		await fireEvent.input(amount, { target: { value: "100.00" } });
		await new Promise((r) => setTimeout(r, 400));
		const last = api.commands.previewInvoice.mock.calls.at(-1)?.[0] as {
			lines: { amount: number }[];
		};
		expect(last.lines[0].amount).toBe(100);
		expect((screen.getByLabelText("Amount of line 1") as HTMLInputElement).value).toBe("100");

		// And to dinars with three decimals.
		api.commands.previewInvoice.mockResolvedValue(computed({ currency: "KWD" }));
		await fireEvent.input(screen.getByLabelText("Amount of line 1"), {
			target: { value: "2" },
		});
		await new Promise((r) => setTimeout(r, 400));
		const kwd = api.commands.previewInvoice.mock.calls.at(-1)?.[0] as {
			lines: { amount: number }[];
		};
		expect(kwd.lines[0].amount).toBe(2000);
	});

	// scenario: INV-14
	it("asks where a new series starts, then sends with the answer", async () => {
		await openDraft({ ...DRAFT, computed: computed({ number: null }) });
		api.commands.sendInvoice.mockResolvedValueOnce({
			kind: "needs",
			need: {
				kind: "first",
				prefix: "XT",
				year: 2026,
				formats: [
					{ pattern: "{{prefix}}-{{seq}}/{{yy}}", seq_padding: 2, example: "XT-01/26" },
					{ pattern: "{{prefix}}-{{seq}}/{{year}}", seq_padding: 2, example: "XT-01/2026" },
				],
			},
		});
		await send("Send this invoice");
		const dialog = await screen.findByRole("dialog", { name: "First XT invoice of 2026" });
		expect(api.commands.sendInvoice).toHaveBeenCalledWith(DRAFT.path, "r1", null);

		await fireEvent.input(within(dialog).getByLabelText("Its number in the series"), {
			target: { value: "37" },
		});
		const sent = {
			...DRAFT,
			path: "invoices/acme/2026/xt-37-2026.toml",
			invoice: { ...DRAFT.invoice, status: "sent", number: "XT-37/2026" },
			revision: "r2",
		};
		api.commands.sendInvoice.mockResolvedValueOnce({ kind: "issued", file: sent });
		await fireEvent.click(within(dialog).getByRole("button", { name: "Send" }));
		await screen.findByRole("heading", { name: "XT-37/2026", level: 2 });
		expect(api.commands.sendInvoice).toHaveBeenLastCalledWith(DRAFT.path, "r1", {
			seq: 37,
			pattern: "{{prefix}}-{{seq}}/{{yy}}",
			seq_padding: 2,
		});
		// Sent: nothing left to do in the top bar.
		expect(screen.queryByRole("button", { name: "Send" })).toBeNull();
	});

	// scenario: INV-19
	it("says why a first-number pattern was refused", async () => {
		await openDraft({ ...DRAFT, computed: computed({ number: null }) });
		api.commands.sendInvoice.mockResolvedValueOnce({
			kind: "needs",
			need: {
				kind: "first",
				prefix: "XT",
				year: 2026,
				formats: [{ pattern: "{{prefix}}-{{seq}}/{{yy}}", seq_padding: 2, example: "XT-01/26" }],
				problem: "The pattern needs {{seq}}, the counting number.",
			},
		});
		await send("Send this invoice");
		const dialog = await screen.findByRole("dialog", { name: "First XT invoice of 2026" });
		expect(within(dialog).getByRole("alert").textContent).toBe(
			"The pattern needs {{seq}}, the counting number.",
		);
	});

	// scenario: PDF-02
	it("shows a draft's PDF with the number it will get", async () => {
		await openDraft({ ...DRAFT, computed: computed({ number: "EX-02/26" }) });
		await fireEvent.click(screen.getByRole("button", { name: "PDF" }));
		const pdf = await screen.findByRole("region", { name: "PDF of EX-02/26" });
		expect(within(pdf).getByText(/It gets EX-02\/26 when you send it/)).toBeTruthy();
		expect(await within(pdf).findByRole("img", { name: "Page 1 of 1" })).toBeTruthy();
		// What is in the editor now, saved or not.
		expect(api.commands.invoicePdfPages).toHaveBeenCalledWith(
			expect.objectContaining({ client: "example" }),
		);
	});

	// scenario: PDF-12
	it("shows the PDF alone in the whole pane, Export on top, and Back closes it", async () => {
		await openDraft({ ...DRAFT, computed: computed({ number: "EX-02/26" }) });
		// An edit not saved yet: the PDF shows it, and it's still there after.
		await fireEvent.input(screen.getByLabelText("Description of line 1"), {
			target: { value: "Design work" },
		});
		await fireEvent.click(screen.getByRole("button", { name: "PDF" }));
		const pdf = await screen.findByRole("region", { name: "PDF of EX-02/26" });
		expect(await within(pdf).findByRole("img", { name: "Page 1 of 1" })).toBeTruthy();
		// No box in a box: not a dialog, and the form isn't around it.
		expect(screen.queryByRole("dialog")).toBeNull();
		expect(screen.queryByRole("heading", { name: "Draft invoice", level: 2 })).toBeNull();
		expect(screen.getByRole("button", { name: "Export PDF" })).toBeTruthy();
		expect(api.commands.invoicePdfPages).toHaveBeenCalledWith(
			expect.objectContaining({
				lines: [expect.objectContaining({ description: "Design work" })],
			}),
		);
		await fireEvent.click(screen.getByRole("button", { name: "Back" }));
		await screen.findByRole("heading", { name: "Draft invoice", level: 2 });
		expect(screen.queryByRole("region", { name: /PDF of/ })).toBeNull();
		expect((screen.getByLabelText("Description of line 1") as HTMLInputElement).value).toBe(
			"Design work",
		);
		// Forward opens it again.
		await fireEvent.click(screen.getByRole("button", { name: "Forward" }));
		expect(await screen.findByRole("region", { name: "PDF of EX-02/26" })).toBeTruthy();
	});

	// scenario: PDF-12
	it("a row's PDF opens just the PDF, and Back goes back to the list", async () => {
		api.commands.listInvoices.mockResolvedValue([
			card({ path: "invoices/a/2026/x.toml", number: "EX-01/26", status: "sent" }),
		]);
		api.commands.loadInvoice.mockResolvedValue({
			...DRAFT,
			path: "invoices/a/2026/x.toml",
			invoice: { ...DRAFT.invoice, status: "sent", number: "EX-01/26" },
		});
		render(Harness);
		await fireEvent.click(
			await screen.findByRole("button", { name: "PDF EX-01/26 for Example Ltd" }),
		);
		await screen.findByRole("region", { name: "PDF of EX-01/26" });
		expect(screen.queryByRole("heading", { name: "EX-01/26", level: 2 })).toBeNull();
		await fireEvent.click(screen.getByRole("button", { name: "Back" }));
		expect(
			await screen.findByRole("button", { name: "PDF EX-01/26 for Example Ltd" }),
		).toBeTruthy();
		expect(screen.queryByRole("region", { name: /PDF of/ })).toBeNull();
	});

	// scenario: PDF-13
	it("fits the PDF to the pane, and zooms in steps, back to fit, and by pinching, within limits", async () => {
		await openDraft();
		await fireEvent.click(screen.getByRole("button", { name: "PDF" }));
		const pdf = await screen.findByRole("region", { name: /PDF of/ });
		await within(pdf).findByRole("img", { name: "Page 1 of 1" });
		const zoom = () => screen.getByLabelText("Zoom level").textContent?.trim();
		const pages = () => within(pdf).getByRole("group", { name: "PDF" }).firstElementChild as HTMLElement;
		// As wide as the pane, by default.
		expect(zoom()).toBe("100%");
		expect(pages().style.width).toBe("100%");
		await fireEvent.click(screen.getByRole("button", { name: "Zoom in" }));
		expect(zoom()).toBe("110%");
		expect(pages().style.width).toBe("110%");
		await fireEvent.click(screen.getByRole("button", { name: "Fit to width" }));
		expect(zoom()).toBe("100%");
		// No further than the limits.
		for (let i = 0; i < 20; i++) await fireEvent.click(screen.getByRole("button", { name: "Zoom out" }));
		expect(zoom()).toBe("50%");
		expect(screen.getByRole("button", { name: "Zoom out" }).hasAttribute("disabled")).toBe(true);
		for (let i = 0; i < 30; i++) await fireEvent.click(screen.getByRole("button", { name: "Zoom in" }));
		expect(zoom()).toBe("300%");
		expect(screen.getByRole("button", { name: "Zoom in" }).hasAttribute("disabled")).toBe(true);
		// A pinch on the trackpad (a wheel with ctrl) zooms smoothly, within the same limits.
		await fireEvent.click(screen.getByRole("button", { name: "Fit to width" }));
		await fireEvent.wheel(pages(), { ctrlKey: true, deltaY: -20 });
		expect(Number(zoom()?.replace("%", ""))).toBeGreaterThan(100);
		await fireEvent.wheel(pages(), { ctrlKey: true, deltaY: 5000 });
		expect(zoom()).toBe("50%");
	});

	// scenario: PDF-16
	it("keeps the PDF's title and zoom at the top, and shows no stand-in text while it opens", async () => {
		const sent = {
			...DRAFT,
			path: "invoices/a/2026/x.toml",
			invoice: { ...DRAFT.invoice, status: "sent", number: "EX-01/26" },
		};
		api.commands.listInvoices.mockResolvedValue([
			card({ path: sent.path, number: "EX-01/26", status: "sent" }),
		]);
		let read: (f: object) => void = () => {};
		api.commands.loadInvoice.mockReturnValueOnce(new Promise((r) => (read = r)));
		render(Harness);
		await fireEvent.click(
			await screen.findByRole("button", { name: "PDF EX-01/26 for Example Ltd" }),
		);
		await tick();
		// Not read yet: no draft's title or words in its place, only that it's being made.
		expect(screen.queryByText(/PDF of this draft|As it will print/)).toBeNull();
		expect(screen.getByRole("status", { name: "Generating PDF" })).toBeTruthy();
		read(sent);
		const pdf = await screen.findByRole("region", { name: "PDF of EX-01/26" });
		// The title and the zoom, in one bar that stays at the top as the pages scroll.
		const bar = within(pdf).getByRole("heading", { name: "PDF of EX-01/26" }).parentElement!;
		expect(bar.className).toContain("sticky");
		expect(within(bar).getByRole("button", { name: "Zoom in" })).toBeTruthy();
		expect(within(bar).getByLabelText("Zoom level").textContent?.trim()).toBe("100%");
		// Details and Export stay in the top bar.
		expect(within(pdf).queryByRole("button", { name: "Export PDF" })).toBeNull();
		expect(screen.getByRole("button", { name: "Details" })).toBeTruthy();
	});

	// scenario: PDF-14
	it("says it's generating the PDF, in front, and doesn't make the same PDF twice in a row", async () => {
		await openDraft();
		let done: (p: string[]) => void = () => {};
		api.commands.invoicePdfPages.mockReturnValueOnce(new Promise((r) => (done = r)));
		await fireEvent.click(screen.getByRole("button", { name: "PDF" }));
		const busy = await screen.findByRole("status", { name: "Generating PDF" });
		expect(busy.textContent).toContain("Generating PDF");
		expect(busy.className).toContain("absolute inset-0");
		done(["data:image/png;base64,AAAA"]);
		await screen.findByRole("img", { name: "Page 1 of 1" });
		expect(screen.queryByRole("status", { name: "Generating PDF" })).toBeNull();
		// Back to the invoice and to its PDF again, unchanged: the same pages, at once.
		await fireEvent.click(screen.getByRole("button", { name: "Back" }));
		await screen.findByRole("heading", { name: "Draft invoice", level: 2 });
		await fireEvent.click(screen.getByRole("button", { name: "PDF" }));
		expect(await screen.findByRole("img", { name: "Page 1 of 1" })).toBeTruthy();
		expect(api.commands.invoicePdfPages).toHaveBeenCalledTimes(1);
		// Changed: made again.
		await fireEvent.click(screen.getByRole("button", { name: "Back" }));
		await screen.findByRole("heading", { name: "Draft invoice", level: 2 });
		await fireEvent.input(screen.getByLabelText("Description of line 1"), {
			target: { value: "Design work" },
		});
		await fireEvent.click(screen.getByRole("button", { name: "PDF" }));
		await screen.findByRole("img", { name: "Page 1 of 1" });
		expect(api.commands.invoicePdfPages).toHaveBeenCalledTimes(2);
	});

	// scenario: PDF-17
	it("shows the spinner at once, the same one until the pages are there, with room above them", async () => {
		const sent = {
			...DRAFT,
			path: "invoices/a/2026/x.toml",
			invoice: { ...DRAFT.invoice, status: "sent", number: "EX-01/26" },
		};
		api.commands.listInvoices.mockResolvedValue([
			card({ path: sent.path, number: "EX-01/26", status: "sent" }),
		]);
		let read: (f: object) => void = () => {};
		api.commands.loadInvoice.mockReturnValueOnce(new Promise((r) => (read = r)));
		let done: (p: string[]) => void = () => {};
		api.commands.invoicePdfPages.mockReturnValueOnce(new Promise((r) => (done = r)));
		render(Harness);
		await fireEvent.click(
			await screen.findByRole("button", { name: "PDF EX-01/26 for Example Ltd" }),
		);
		await tick();
		// At once: not held back the way a screen's quick load is.
		const busy = screen.getByRole("status", { name: "Generating PDF" });
		expect(busy.className).not.toContain("appear-late");
		// The invoice read, the pages still being made: the same spinner, not a new one starting over.
		read(sent);
		await screen.findByRole("region", { name: "PDF of EX-01/26" });
		expect(screen.getByRole("status", { name: "Generating PDF" })).toBe(busy);
		done(["data:image/png;base64,AAAA"]);
		await screen.findByRole("img", { name: "Page 1 of 1" });
		expect(screen.queryByRole("status", { name: "Generating PDF" })).toBeNull();
		// Room around the pages, so their edge and shadow aren't cut off at the top.
		expect(screen.getByRole("group", { name: "PDF" }).className).toContain("pt-3");
	});

	// scenario: PDF-18
	it("shows its pages as paper, with square corners", async () => {
		await openDraft();
		await fireEvent.click(screen.getByRole("button", { name: "PDF" }));
		const page = await screen.findByRole("img", { name: "Page 1 of 1" });
		expect(page.className).not.toMatch(/\brounded/);
	});

	// scenario: PDF-15
	it("shows no button that only does what Back does", async () => {
		// From the invoice: Back is its details, so the PDF has no Details button.
		await openDraft();
		await fireEvent.click(screen.getByRole("button", { name: "PDF" }));
		await screen.findByRole("region", { name: /PDF of/ });
		expect(screen.queryByRole("button", { name: "Details" })).toBeNull();
		cleanup();
		// From a sent invoice's row: Details opens the invoice, and there Back is the PDF, so no PDF
		// button.
		api.commands.listInvoices.mockResolvedValue([
			card({ path: "invoices/a/2026/x.toml", number: "EX-01/26", status: "sent" }),
		]);
		api.commands.loadInvoice.mockResolvedValue({
			...DRAFT,
			path: "invoices/a/2026/x.toml",
			invoice: { ...DRAFT.invoice, status: "sent", number: "EX-01/26" },
		});
		render(Harness);
		await fireEvent.click(
			await screen.findByRole("button", { name: "PDF EX-01/26 for Example Ltd" }),
		);
		await screen.findByRole("region", { name: "PDF of EX-01/26" });
		await fireEvent.click(screen.getByRole("button", { name: "Details" }));
		await screen.findByRole("heading", { name: "EX-01/26", level: 2 });
		expect(screen.queryByRole("button", { name: "PDF" })).toBeNull();
		await fireEvent.click(screen.getByRole("button", { name: "Back" }));
		expect(await screen.findByRole("region", { name: "PDF of EX-01/26" })).toBeTruthy();
	});

	// scenario: PDF-06
	it("exports the PDF to a picked folder and asks before replacing a file", async () => {
		await openDraft();
		api.commands.exportFolder.mockResolvedValue("/Users/me/Invoices");
		api.pickFolder.mockResolvedValue("/Users/me/Invoices");
		api.commands.exportInvoicePdf
			.mockResolvedValueOnce({ kind: "exists", file: "/Users/me/Invoices/draft-example.pdf" })
			.mockResolvedValueOnce({ kind: "saved", file: "/Users/me/Invoices/draft-example.pdf" });
		await fireEvent.click(screen.getByRole("button", { name: "PDF" }));
		await screen.findByRole("region", { name: /PDF of/ });
		await fireEvent.click(screen.getByRole("button", { name: "Export PDF" }));
		// The last folder is offered first.
		await tick();
		expect(api.pickFolder).toHaveBeenCalledWith("Export the PDF to", "/Users/me/Invoices");
		const replace = await screen.findByRole("dialog", { name: "Replace the file?" });
		expect(api.commands.exportInvoicePdf).toHaveBeenCalledWith(
			DRAFT.path,
			"/Users/me/Invoices",
			false,
		);
		await fireEvent.click(within(replace).getByRole("button", { name: "Replace" }));
		await tick();
		expect(api.commands.exportInvoicePdf).toHaveBeenLastCalledWith(
			DRAFT.path,
			"/Users/me/Invoices",
			true,
		);
		expect(screen.getByRole("status", { name: "Done" }).textContent).toContain(
			"Exported to /Users/me/Invoices/draft-example.pdf",
		);
	});

	// scenario: PDF-05
	it("stays on a numbered invoice whose PDF couldn't be saved, so Send can try again", async () => {
		await openDraft();
		const numbered = {
			...DRAFT,
			path: "invoices/acme/2026/ex-01-26.toml",
			invoice: { ...DRAFT.invoice, status: "issued", number: "EX-01/26" },
			revision: "r2",
		};
		api.commands.sendInvoice.mockResolvedValueOnce({
			kind: "not_sent",
			file: numbered,
			message:
				"It has its number, but its PDF couldn't be saved, so it isn't marked sent: disk full",
		});
		await send("Send this invoice");
		await screen.findByRole("heading", { name: "EX-01/26", level: 2 });
		expect(screen.getByText(/its PDF couldn't be saved/)).toBeTruthy();
		api.commands.sendInvoice.mockResolvedValueOnce({ kind: "problem", message: "again" });
		await send("Send EX-01/26");
		expect(api.commands.sendInvoice).toHaveBeenLastCalledWith(numbered.path, "r2", null);
	});

	// scenario: MAIL-03
	it("fills in the email from its template, and sends what I changed", async () => {
		await openDraft({ ...DRAFT, computed: computed({ number: "EX-01/26" }) });
		const sent = {
			...DRAFT,
			path: "invoices/acme/2026/ex-01-26.toml",
			invoice: {
				...DRAFT.invoice,
				status: "sent",
				number: "EX-01/26",
				history: [{ at: "", event: "pdf_saved", detail: "output/acme/2026/ex-01-26.pdf" }],
			},
			revision: "r2",
		};
		api.commands.sendInvoiceEmail.mockResolvedValueOnce({ kind: "issued", file: sent });
		await fireEvent.click(screen.getByRole("button", { name: "Send" }));
		const dialog = await screen.findByRole("dialog", { name: "Send EX-01/26" });
		const subject = (await within(dialog).findByLabelText("Subject")) as HTMLInputElement;
		await vi.waitFor(() => expect(subject.value).toBe("Invoice EX-01/26 from Acme"));
		expect(within(dialog).getByText("accounts@example.com")).toBeTruthy();
		expect(within(dialog).getByText(/From Work, me@example.com/)).toBeTruthy();
		await fireEvent.input(subject, { target: { value: "Invoice EX-01/26, December" } });
		await fireEvent.input(within(dialog).getByLabelText("Cc"), {
			target: { value: "boss@example.com" },
		});

		await fireEvent.click(within(dialog).getByRole("tab", { name: "Email preview" }));
		expect(await within(dialog).findByTitle("Email preview")).toBeTruthy();
		expect(api.commands.invoiceEmailPreview).toHaveBeenCalledWith(
			expect.anything(),
			"Please find attached invoice EX-01/26.",
		);

		await vi.waitFor(() =>
			expect(
				within(dialog).getByRole("button", { name: "Send email" }).hasAttribute("disabled"),
			).toBe(false),
		);
		await fireEvent.click(within(dialog).getByRole("button", { name: "Send email" }));
		await screen.findByRole("heading", { name: "EX-01/26", level: 2 });
		expect(api.commands.sendInvoiceEmail).toHaveBeenCalledWith(DRAFT.path, "r1", null, "EX-01/26", {
			to: ["accounts@example.com"],
			cc: ["boss@example.com"],
			bcc: [],
			subject: "Invoice EX-01/26, December",
			body: "Please find attached invoice EX-01/26.",
		});
		expect(screen.getByRole("status", { name: "Done" }).textContent).toContain(
			"Emailed to accounts@example.com. Its PDF is saved in output/acme/2026/ex-01-26.pdf",
		);
	});

	// scenario: MAIL-06
	it("keeps the dialog open on a refused email, on the numbered invoice, to try again", async () => {
		await openDraft({ ...DRAFT, computed: computed({ number: "EX-01/26" }) });
		const numbered = {
			...DRAFT,
			path: "invoices/acme/2026/ex-01-26.toml",
			invoice: { ...DRAFT.invoice, status: "issued", number: "EX-01/26" },
			computed: computed({ number: "EX-01/26" }),
			revision: "r2",
		};
		api.commands.sendInvoiceEmail.mockResolvedValueOnce({
			kind: "not_sent",
			file: numbered,
			message: "It has its number and its PDF is saved, but the email didn't go: 550 no such user",
		});
		await fireEvent.click(screen.getByRole("button", { name: "Send" }));
		let dialog = await screen.findByRole("dialog", { name: "Send EX-01/26" });
		const press = async () => {
			const button = within(dialog).getByRole("button", { name: "Send email" });
			await vi.waitFor(() => expect(button.hasAttribute("disabled")).toBe(false));
			await fireEvent.click(button);
			await tick();
		};
		await press();
		dialog = await screen.findByRole("dialog", { name: "Send EX-01/26" });
		expect(within(dialog).getByRole("alert").textContent).toContain("550 no such user");
		await screen.findByRole("heading", { name: "EX-01/26", level: 2 });
		api.commands.sendInvoiceEmail.mockResolvedValueOnce({ kind: "problem", message: "again" });
		await press();
		expect(api.commands.sendInvoiceEmail).toHaveBeenLastCalledWith(
			numbered.path,
			"r2",
			null,
			"EX-01/26",
			expect.anything(),
		);
	});

	it("asks where a new series starts during Send email, then sends the email", async () => {
		await openDraft({ ...DRAFT, computed: computed({ number: null }) });
		api.commands.sendInvoiceEmail.mockResolvedValueOnce({
			kind: "needs",
			need: {
				kind: "first",
				prefix: "XT",
				year: 2026,
				formats: [{ pattern: "{{prefix}}-{{seq}}/{{yy}}", seq_padding: 2, example: "XT-01/26" }],
			},
		});
		await fireEvent.click(screen.getByRole("button", { name: "Send" }));
		const dialog = await screen.findByRole("dialog", { name: "Send this invoice" });
		const button = within(dialog).getByRole("button", { name: "Send email" });
		await vi.waitFor(() => expect(button.hasAttribute("disabled")).toBe(false));
		await fireEvent.click(button);
		const ask = await screen.findByRole("dialog", { name: "First XT invoice of 2026" });
		api.commands.sendInvoiceEmail.mockResolvedValueOnce({ kind: "problem", message: "stop" });
		await fireEvent.click(within(ask).getByRole("button", { name: "Send" }));
		await tick();
		expect(api.commands.sendInvoiceEmail).toHaveBeenLastCalledWith(
			DRAFT.path,
			"r1",
			{ seq: 1, pattern: "{{prefix}}-{{seq}}/{{yy}}", seq_padding: 2 },
			null,
			expect.objectContaining({ subject: "Invoice EX-01/26 from Acme" }),
		);
		expect(api.commands.sendInvoice).not.toHaveBeenCalled();
	});

	// scenario: MAIL-08
	it("without an account, prepares the email for my mail app", async () => {
		api.commands.invoiceEmail.mockResolvedValue({ ...EMAIL, account: null });
		await openDraft({ ...DRAFT, computed: computed({ number: "EX-01/26" }) });
		const numbered = {
			...DRAFT,
			path: "invoices/acme/2026/ex-01-26.toml",
			invoice: { ...DRAFT.invoice, status: "issued", number: "EX-01/26" },
			revision: "r2",
		};
		api.commands.prepareInvoiceEmail.mockResolvedValueOnce({
			kind: "prepared",
			file: numbered,
			pdf: "output/acme/2026/ex-01-26.pdf",
			mailto: "mailto:accounts@example.com",
		});
		await fireEvent.click(screen.getByRole("button", { name: "Send" }));
		const dialog = await screen.findByRole("dialog", { name: "Send EX-01/26" });
		expect(await within(dialog).findByText(/No email account yet/)).toBeTruthy();
		expect(within(dialog).queryByRole("button", { name: "Send email" })).toBeNull();
		const button = within(dialog).getByRole("button", { name: "Prepare email" });
		await vi.waitFor(() => expect(button.hasAttribute("disabled")).toBe(false));
		await fireEvent.click(button);
		await screen.findByRole("heading", { name: "EX-01/26", level: 2 });
		expect(api.commands.prepareInvoiceEmail).toHaveBeenCalledWith(
			DRAFT.path,
			"r1",
			null,
			"EX-01/26",
			expect.objectContaining({ to: ["accounts@example.com"] }),
		);
		expect(screen.getByRole("status", { name: "Done" }).textContent).toContain(
			"Its PDF is in output/acme/2026/ex-01-26.pdf",
		);
	});

	it("can't send while the PDF has a mistake", async () => {
		await openDraft();
		api.commands.invoicePdfPages.mockRejectedValueOnce("The PDF template has a mistake: line 3");
		await fireEvent.click(screen.getByRole("button", { name: "Send" }));
		const dialog = await screen.findByRole("dialog", { name: "Send this invoice" });
		await fireEvent.click(within(dialog).getByRole("tab", { name: "PDF" }));
		expect(await within(dialog).findByText(/The PDF template has a mistake/)).toBeTruthy();
		for (const name of ["I sent it myself", "Send email"])
			expect(within(dialog).getByRole("button", { name }).hasAttribute("disabled")).toBe(true);
	});

	it("says which client needs a prefix, and sends nothing", async () => {
		await openDraft({ ...DRAFT, computed: computed({ number: null }) });
		api.commands.sendInvoice.mockResolvedValueOnce({
			kind: "needs",
			need: { kind: "prefix", client: "Other Co" },
		});
		await send("Send this invoice");
		const dialog = await screen.findByRole("dialog", { name: "Other Co needs a prefix" });
		expect(within(dialog).getByText(/Clients → Other Co → Their own invoice numbers/)).toBeTruthy();
		expect(screen.getByRole("heading", { name: "Draft invoice", level: 2 })).toBeTruthy();
	});

	// scenario: INV-06
	it("shows what to check before sending", async () => {
		api.commands.previewInvoice.mockResolvedValue(
			computed({ warnings: ["Some lines charge VAT at 20 %"] }),
		);
		await openDraft({
			...DRAFT,
			computed: computed({ warnings: ["Some lines charge VAT at 20 %"] }),
		});
		const box = screen.getByRole("status", { name: "Check before sending" });
		expect(box.textContent).toContain("Some lines charge VAT at 20 %");
	});

	// scenario: INV-18
	it("locks a sent invoice", async () => {
		const sent = {
			...DRAFT,
			path: "invoices/a/2026/x.toml",
			invoice: { ...DRAFT.invoice, status: "sent", number: "EX-01/26" },
		};
		api.commands.listInvoices.mockResolvedValue([
			card({ path: sent.path, number: "EX-01/26", status: "sent" }),
		]);
		api.commands.loadInvoice.mockResolvedValue(sent);
		render(Harness);
		await fireEvent.click(
			await screen.findByRole("button", { name: "PDF EX-01/26 for Example Ltd" }),
		);
		// Its row opens the PDF; Details shows the invoice, locked.
		const pdf = await screen.findByRole("region", { name: "PDF of EX-01/26" });
		await within(pdf).findByRole("img", { name: "Page 1 of 1" });
		await fireEvent.click(screen.getByRole("button", { name: "Details" }));
		await screen.findByRole("heading", { name: "EX-01/26", level: 2 });
		await tick();
		expect(screen.getByText(/Sent, so it can't be changed/)).toBeTruthy();
		expect(screen.getByText("As they print.")).toBeTruthy();
		expect(screen.getByLabelText("Description of line 1").hasAttribute("disabled")).toBe(true);
		// All of it shows, as it prints: no More, no folded lines.
		expect(screen.getByLabelText("Quantity of line 1")).toBeTruthy();
		expect(screen.queryByRole("button", { name: /^More/ })).toBeNull();
		expect(screen.queryByRole("button", { name: "Save" })).toBeNull();
		expect(screen.queryByRole("button", { name: "Send" })).toBeNull();
	});

	// scenario: INV-18
	it("sends a draft after asking, with the number it will get", async () => {
		await openDraft({ ...DRAFT, computed: computed({ number: "EX-02/26" }) });
		const sent = {
			...DRAFT,
			path: "invoices/acme/2026/ex-02-26.toml",
			invoice: { ...DRAFT.invoice, status: "sent", number: "EX-02/26" },
			revision: "r2",
		};
		api.commands.sendInvoice.mockResolvedValueOnce({ kind: "issued", file: sent });
		const dialog = await send("Send EX-02/26");
		expect(dialog.textContent).toContain("It gets its number");
		await screen.findByRole("heading", { name: "EX-02/26", level: 2 });
		expect(api.commands.sendInvoice).toHaveBeenCalledWith(DRAFT.path, "r1", null);
	});

	// scenario: INV-20
	it("shows a numbered invoice that isn't sent as Not sent, with Send", async () => {
		const notSent = {
			...DRAFT,
			path: "invoices/a/2026/ex-01-26.toml",
			invoice: { ...DRAFT.invoice, status: "issued", number: "EX-01/26" },
			computed: computed({ number: "EX-01/26" }),
		};
		api.commands.listInvoices.mockResolvedValue([
			card({ path: notSent.path, number: "EX-01/26", status: "issued" }),
		]);
		api.commands.loadInvoice.mockResolvedValue(notSent);
		render(Harness);
		const row = await screen.findByRole("listitem", { name: "EX-01/26 for Example Ltd" });
		expect(row.textContent).toContain("Not sent");
		await fireEvent.click(
			within(row).getByRole("button", { name: "Edit EX-01/26 for Example Ltd" }),
		);
		await screen.findByRole("heading", { name: "EX-01/26", level: 2 });
		await tick();
		expect(screen.getByLabelText("Description of line 1").hasAttribute("disabled")).toBe(false);
		api.commands.sendInvoice.mockResolvedValueOnce({
			kind: "issued",
			file: { ...notSent, invoice: { ...notSent.invoice, status: "sent" } },
		});
		const dialog = await send("Send EX-01/26");
		expect(dialog.textContent).not.toContain("It gets its number");
	});

	it("deletes a draft after asking", async () => {
		await openDraft();
		api.commands.listInvoices.mockResolvedValue([]);
		await fireEvent.click(screen.getByRole("button", { name: "Delete draft" }));
		const dialog = await screen.findByRole("dialog", { name: "Delete this draft?" });
		await fireEvent.click(within(dialog).getByRole("button", { name: "Delete draft" }));
		await tick();
		expect(api.commands.deleteInvoiceDraft).toHaveBeenCalledWith(DRAFT.path);
		// Back on the list, now empty.
		expect(await screen.findByRole("button", { name: "Import past invoices" })).toBeTruthy();
	});

	// scenario: PAY-03
	it("shows what is overdue and what is still owed", async () => {
		api.commands.listInvoices.mockResolvedValue([
			card({
				path: "invoices/a/2026/ex-02-26.toml",
				number: "EX-02/26",
				status: "partially_paid",
				issue_date: "2026-12-01",
				total: 30000,
				owed: 10000,
			}),
			card({
				path: "invoices/a/2026/ex-01-26.toml",
				number: "EX-01/26",
				status: "sent",
				issue_date: "2026-11-01",
				total: 30000,
				owed: 30000,
				overdue: true,
			}),
			card({
				path: "invoices/a/2026/ex-00-26.toml",
				number: "EX-00/26",
				status: "paid",
				issue_date: "2026-10-01",
				total: 30000,
			}),
		]);
		render(Harness);
		const list = await screen.findByRole("list", { name: "Invoices" });
		const rows = within(list)
			.getAllByRole("listitem")
			.map((r) => r.textContent?.replace(/\s+/g, " ").trim());
		expect(rows).toEqual([
			"EX-02/26 Example Ltd 1 Dec 2026 300.00 EUR 100.00 EUR outstanding Partially paid PDF",
			"EX-01/26 Example Ltd 1 Nov 2026 300.00 EUR Overdue PDF",
			"EX-00/26 Example Ltd 1 Oct 2026 300.00 EUR Paid PDF",
		]);
	});

	const SENT = {
		...DRAFT,
		path: "invoices/a/2026/ex-01-26.toml",
		invoice: { ...DRAFT.invoice, status: "sent", number: "EX-01/26", currency: "EUR" },
		owed: 120000,
	};

	// scenario: PAY-02
	it("marks a sent invoice paid from its row, part of it if I say so", async () => {
		api.commands.listInvoices.mockResolvedValue([
			card({ path: SENT.path, number: "EX-01/26", status: "sent", owed: 120000 }),
		]);
		api.commands.loadInvoice.mockResolvedValue(SENT);
		api.commands.recordPayment.mockResolvedValue({
			kind: "saved",
			file: {
				...SENT,
				revision: "r2",
				owed: 70000,
				invoice: {
					...SENT.invoice,
					status: "partially_paid",
					payments: [{ date: "2026-12-09", amount: 50000 }],
				},
			},
		});
		render(Harness);
		const trigger = await screen.findByRole("button", {
			name: "More for EX-01/26 for Example Ltd",
		});
		await fireEvent.pointerDown(trigger, { button: 0, pointerType: "mouse" });
		await fireEvent.pointerUp(trigger, { button: 0, pointerType: "mouse" });
		const items = await screen.findAllByRole("menuitem");
		expect(items[0].textContent?.trim()).toBe("Mark as paid");
		await fireEvent.click(items[0]);
		const dialog = await screen.findByRole("dialog", { name: "Mark as paid" });
		const amount = within(dialog).getByLabelText("Amount") as HTMLInputElement;
		expect(amount.value).toBe("1200.00");
		await fireEvent.input(amount, { target: { value: "500" } });
		const date = within(dialog).getByLabelText("Paid on") as HTMLInputElement;
		await fireEvent.input(date, { target: { value: "2026-12-09" } });
		await fireEvent.click(within(dialog).getByRole("button", { name: "Record payment" }));
		await tick();
		expect(api.commands.recordPayment).toHaveBeenCalledWith(SENT.path, "r1", {
			date: "2026-12-09",
			amount: 50000,
			method: null,
			note: null,
		});
		expect(await screen.findByText("700.00 EUR outstanding")).toBeTruthy();
		expect(screen.getByRole("status", { name: "Status" }).textContent?.trim()).toBe(
			"Partially paid",
		);
		// The dialog closes; it may still be fading out for a moment.
		await waitFor(() => expect(screen.queryByRole("dialog", { name: "Mark as paid" })).toBeNull());
	});

	// scenario: TAX-16
	it("asks what arrived when an EUR invoice is paid into RSD, then or later", async () => {
		const eur = { ...SENT, received_in: "RSD" };
		api.commands.listInvoices.mockResolvedValue([
			card({ path: SENT.path, number: "EX-01/26", status: "sent", owed: 120000 }),
		]);
		api.commands.loadInvoice.mockResolvedValue(eur);
		const paidFile = (payment: object) => ({
			...eur,
			revision: "r2",
			owed: 0,
			invoice: { ...eur.invoice, status: "paid", payments: [payment] },
		});
		api.commands.recordPayment.mockResolvedValue({
			kind: "saved",
			file: paidFile({ date: "2026-12-09", amount: 120000 }),
		});
		render(Harness);
		await fireEvent.click(
			await screen.findByRole("button", { name: "PDF EX-01/26 for Example Ltd" }),
		);
		await screen.findByRole("region", { name: "PDF of EX-01/26" });
		await fireEvent.click(screen.getByRole("button", { name: "Details" }));
		await fireEvent.click(await screen.findByRole("button", { name: "Mark as paid" }));
		const dialog = await screen.findByRole("dialog", { name: "Mark as paid" });
		await fireEvent.input(within(dialog).getByLabelText("Arrived in RSD"), {
			target: { value: "140,400.00" },
		});
		await fireEvent.click(within(dialog).getByRole("button", { name: "Record payment" }));
		await tick();
		expect(api.commands.recordPayment).toHaveBeenCalledWith(
			SENT.path,
			"r1",
			expect.objectContaining({
				amount: 120000,
				received: 14040000,
				received_currency: "RSD",
			}),
		);

		// Left out then, it's added later from the payment's row.
		api.commands.setPaymentReceived.mockResolvedValue({
			kind: "saved",
			file: paidFile({
				date: "2026-12-09",
				amount: 120000,
				received: 14040000,
				received_currency: "RSD",
			}),
		});
		const add = await screen.findByRole("button", { name: /What arrived in RSD/ });
		await fireEvent.click(add);
		const later = await screen.findByRole("dialog", { name: "What arrived" });
		await fireEvent.input(within(later).getByLabelText("Arrived in RSD"), {
			target: { value: "140400" },
		});
		await fireEvent.click(within(later).getByRole("button", { name: "Save" }));
		await waitFor(() =>
			expect(api.commands.setPaymentReceived).toHaveBeenCalledWith(SENT.path, "r2", 0, {
				amount: 14040000,
				currency: "RSD",
			}),
		);
		expect(await screen.findByText("140,400.00 RSD arrived")).toBeTruthy();
	});

	// scenario: PAY-04
	it("says why a payment was refused and keeps the dialog open", async () => {
		api.commands.listInvoices.mockResolvedValue([
			card({ path: SENT.path, number: "EX-01/26", status: "sent", owed: 120000 }),
		]);
		api.commands.loadInvoice.mockResolvedValue(SENT);
		api.commands.recordPayment.mockRejectedValue({
			kind: "invalid",
			path: SENT.path,
			message: "That's more than the outstanding amount, 1,200.00 EUR.",
		});
		render(Harness);
		await fireEvent.click(
			await screen.findByRole("button", { name: "PDF EX-01/26 for Example Ltd" }),
		);
		await screen.findByRole("region", { name: "PDF of EX-01/26" });
		await fireEvent.click(screen.getByRole("button", { name: "Details" }));
		await fireEvent.click(await screen.findByRole("button", { name: "Mark as paid" }));
		const dialog = await screen.findByRole("dialog", { name: "Mark as paid" });
		await fireEvent.input(within(dialog).getByLabelText("Amount"), { target: { value: "5000" } });
		await fireEvent.click(within(dialog).getByRole("button", { name: "Record payment" }));
		expect(await within(dialog).findByRole("alert")).toBeTruthy();
		expect(within(dialog).getByRole("alert").textContent).toMatch(
			/more than the outstanding amount/,
		);
	});

	// scenario: PAY-05
	it("takes back a payment after asking", async () => {
		const paid = {
			...SENT,
			owed: 0,
			invoice: {
				...SENT.invoice,
				status: "paid",
				payments: [{ date: "2026-12-09", amount: 120000 }],
			},
		};
		api.commands.listInvoices.mockResolvedValue([
			card({ path: SENT.path, number: "EX-01/26", status: "paid" }),
		]);
		api.commands.loadInvoice.mockResolvedValue(paid);
		api.commands.removePayment.mockResolvedValue({
			kind: "saved",
			file: { ...SENT, revision: "r2" },
		});
		render(Harness);
		await fireEvent.click(
			await screen.findByRole("button", { name: "PDF EX-01/26 for Example Ltd" }),
		);
		await screen.findByRole("region", { name: "PDF of EX-01/26" });
		await fireEvent.click(screen.getByRole("button", { name: "Details" }));
		expect(await screen.findByText("Paid in full")).toBeTruthy();
		await fireEvent.click(screen.getByRole("button", { name: "Remove the payment of 9 Dec 2026" }));
		const ask = await screen.findByRole("dialog", { name: "Remove this payment?" });
		await fireEvent.click(within(ask).getByRole("button", { name: "Remove" }));
		await tick();
		expect(api.commands.removePayment).toHaveBeenCalledWith(SENT.path, "r1", 0);
		expect(await screen.findByText("1,200.00 EUR outstanding")).toBeTruthy();
	});

	// scenario: IMP-03
	it("shows what each row of a spreadsheet becomes, then imports after I say so", async () => {
		api.commands.listInvoices.mockResolvedValue([]);
		api.pickCsv.mockResolvedValue("/Users/me/Invoices.csv");
		const row = (over: object) => ({
			line: 2,
			client: "Example Ltd",
			number: "EX-01/26",
			description: "Services",
			amount: 30000,
			currency: "EUR",
			issue_date: "2026-01-09",
			paid: true,
			given: "EX-01/26",
			problem: null,
			...over,
		});
		const rows = [
			row({}),
			row({ line: 3, number: "", given: "EX-02/26", paid: false, issue_date: "2026-01-16" }),
			row({
				line: 4,
				client: "Nobody",
				given: null,
				problem: 'No client called "Nobody": add them first.',
			}),
		];
		api.commands.checkImport.mockResolvedValue(rows);
		api.commands.runImport.mockResolvedValue(rows);
		render(Harness);
		await fireEvent.click(await screen.findByRole("button", { name: "Import past invoices" }));
		const dialog = await screen.findByRole("dialog", { name: "Import past invoices" });
		await fireEvent.click(within(dialog).getByRole("button", { name: "Choose a CSV file" }));
		await tick();
		expect(api.commands.checkImport).toHaveBeenCalledWith("/Users/me/Invoices.csv");
		expect(api.commands.runImport).not.toHaveBeenCalled();
		expect(within(dialog).getByRole("status", { name: "Import summary" }).textContent?.trim()).toBe(
			"2 invoices come in, 1 row can't.",
		);
		const items = within(within(dialog).getByRole("list", { name: "Rows to import" }))
			.getAllByRole("listitem")
			.map((r) => r.textContent?.replace(/\s+/g, " ").trim());
		expect(items).toEqual([
			"EX-01/26 Example Ltd 9 Jan 2026 300.00 EUR Paid",
			"EX-02/26 Example Ltd 16 Jan 2026 300.00 EUR",
			'EX-01/26 Nobody 9 Jan 2026 300.00 EUR Paid Line 4: No client called "Nobody": add them first.',
		]);
		await fireEvent.click(within(dialog).getByRole("button", { name: "Import 2 invoices" }));
		await tick();
		expect(api.commands.runImport).toHaveBeenCalledWith("/Users/me/Invoices.csv");
		expect(await screen.findByText("Imported 2 invoices.")).toBeTruthy();
		expect(api.commands.listInvoices).toHaveBeenCalledTimes(2);
	});

	// scenario: PAY-07
	it("cancels a sent invoice, saying why", async () => {
		const sent = await openSent();
		api.commands.cancelInvoice.mockResolvedValue({
			kind: "saved",
			file: { ...sent, invoice: { ...sent.invoice, status: "cancelled" }, revision: "r2" },
		});
		await fireEvent.click(screen.getByRole("button", { name: "Cancel invoice" }));
		const dialog = await screen.findByRole("dialog", { name: "Cancel EX-01/26?" });
		await fireEvent.input(within(dialog).getByLabelText("Why"), {
			target: { value: "Sent to the wrong client" },
		});
		await fireEvent.click(within(dialog).getByRole("button", { name: "Cancel invoice" }));
		await tick();
		expect(api.commands.cancelInvoice).toHaveBeenCalledWith(
			sent.path,
			"r1",
			"Sent to the wrong client",
		);
		expect(screen.getByRole("status", { name: "Status" }).textContent?.trim()).toBe("Cancelled");
		expect(screen.queryByRole("button", { name: "Cancel invoice" })).toBeNull();
	});

	// scenario: PAY-08
	it("offers no cancel or unlock once something is paid", async () => {
		await openSent({ status: "partially_paid", payments: [{ date: "2026-12-01", amount: 100 }] });
		expect(screen.queryByRole("button", { name: "Cancel invoice" })).toBeNull();
		expect(screen.queryByRole("button", { name: "Unlock to fix it" })).toBeNull();
		expect(screen.getByText(/remove the payment first/)).toBeTruthy();
	});

	// scenario: PAY-09
	it("unlocks a sent invoice to fix it, only with a reason", async () => {
		const sent = await openSent();
		api.commands.unlockInvoice.mockResolvedValue({
			kind: "saved",
			file: { ...sent, invoice: { ...sent.invoice, status: "issued" }, revision: "r2" },
		});
		await fireEvent.click(screen.getByRole("button", { name: "Unlock to fix it" }));
		const dialog = await screen.findByRole("dialog", { name: "Unlock EX-01/26?" });
		const go = within(dialog).getByRole("button", { name: "Unlock" });
		expect(go.hasAttribute("disabled")).toBe(true);
		await fireEvent.input(within(dialog).getByLabelText("Why"), {
			target: { value: "Wrong hours" },
		});
		await fireEvent.click(go);
		await tick();
		expect(api.commands.unlockInvoice).toHaveBeenCalledWith(sent.path, "r1", "Wrong hours");
		expect(screen.getByLabelText("Description of line 1").hasAttribute("disabled")).toBe(false);
	});

	// scenario: PAY-10
	it("makes a credit note from a sent invoice and opens it", async () => {
		const sent = await openSent({
			status: "paid",
			payments: [{ date: "2026-12-01", amount: 120000 }],
		});
		const note = {
			...DRAFT,
			path: "drafts/2026-12-09-example.toml",
			invoice: { ...DRAFT.invoice, kind: "credit_note", credits: "EX-01/26" },
		};
		api.commands.makeCreditNote.mockResolvedValue(note);
		api.commands.loadInvoice.mockResolvedValue(note);
		await fireEvent.click(screen.getByRole("button", { name: "Make a credit note" }));
		expect(api.commands.makeCreditNote).toHaveBeenCalledWith(sent.path);
		expect(
			await screen.findByRole("heading", { name: "Draft credit note", level: 2 }),
		).toBeTruthy();
		expect(screen.getByText("Corrects EX-01/26")).toBeTruthy();
		// A credit note doesn't get one of its own.
		expect(screen.queryByRole("button", { name: "Make a credit note" })).toBeNull();
	});

	it("offers no credit note on a sent credit note", async () => {
		await openSent({ kind: "credit_note", credits: "EX-00/26" });
		expect(screen.getByText("Corrects EX-00/26")).toBeTruthy();
		expect(screen.queryByRole("button", { name: "Make a credit note" })).toBeNull();
		expect(screen.getByRole("button", { name: "Cancel credit note" })).toBeTruthy();
		// Nothing is paid on a credit note.
		expect(screen.queryByRole("heading", { name: "Payments" })).toBeNull();
	});

	// scenario: PAY-08
	it("offers neither cancel nor unlock while a credit note corrects the invoice", async () => {
		await openSent({}, { credited: 1000 });
		expect(screen.queryByRole("button", { name: "Cancel invoice" })).toBeNull();
		expect(screen.queryByRole("button", { name: "Unlock to fix it" })).toBeNull();
		expect(screen.getByText(/cancel the credit note first/)).toBeTruthy();
		expect(screen.getByRole("button", { name: "Make a credit note" })).toBeTruthy();
	});

	it("shows a credit note on the list as one, taking off its amount", async () => {
		api.commands.listInvoices.mockResolvedValue([
			card({
				path: "invoices/a/2026/ex-02-26.toml",
				number: "EX-02/26",
				status: "sent",
				kind: "credit_note",
				credits: "EX-01/26",
				issue_date: "2026-12-09",
				total: 30000,
			}),
		]);
		render(Harness);
		const list = await screen.findByRole("list", { name: "Invoices" });
		const row = within(list).getAllByRole("listitem")[0].textContent?.replace(/\s+/g, " ");
		expect(row).toContain("−300.00 EUR");
		expect(row).toContain("Credit note");
	});

	// scenario: INV-23
	it("narrows the list with a row of filters instead of a search box; they combine and Clear resets", async () => {
		api.commands.listInvoices.mockResolvedValue([
			card({
				path: "i/1.toml",
				number: "EX-01",
				status: "sent",
				issue_date: "2026-02-03",
				total: 25000,
				owed: 25000,
			}),
			card({
				path: "i/2.toml",
				number: "EX-02",
				status: "paid",
				issue_date: "2026-03-03",
				total: 10000,
			}),
			card({
				path: "i/3.toml",
				number: "SA-01",
				status: "sent",
				client: "sample",
				client_name: "Sample GmbH",
				issue_date: "2026-02-20",
				total: 50000,
				owed: 50000,
			}),
		]);
		render(Harness);
		const list = await screen.findByRole("list", { name: "Invoices" });
		const numbers = () =>
			within(list)
				.queryAllByRole("listitem")
				.map((li) => li.textContent?.match(/(EX|SA)-0\d/)?.[0]);
		expect(screen.queryByRole("searchbox")).toBeNull();
		expect(screen.queryByPlaceholderText(/Search/)).toBeNull();
		expect(numbers()).toEqual(["EX-01", "EX-02", "SA-01"]);

		const choose = async (label: string, option: string) => {
			await fireEvent.click(screen.getByLabelText(label));
			await fireEvent.pointerUp(await screen.findByRole("option", { name: option }), {
				pointerType: "mouse",
			});
		};
		await choose("Status", "Outstanding");
		await waitFor(() => expect(numbers()).toEqual(["EX-01", "SA-01"]));
		await choose("Client", "Example Ltd");
		await waitFor(() => expect(numbers()).toEqual(["EX-01"]));
		await fireEvent.click(screen.getByRole("button", { name: "Clear filters" }));
		await waitFor(() => expect(numbers()).toEqual(["EX-01", "EX-02", "SA-01"]));

		// Dates: presets, or a custom range whose fields show only then.
		expect(screen.queryByLabelText("Issued from")).toBeNull();
		await choose("Date", "Custom range");
		await fireEvent.input(await screen.findByLabelText("Issued from"), {
			target: { value: "2026-02-10" },
		});
		await fireEvent.input(screen.getByLabelText("Issued to"), { target: { value: "2026-12-31" } });
		await waitFor(() => expect(numbers()).toEqual(["EX-02", "SA-01"]));
		await fireEvent.input(screen.getByLabelText("Amount from"), { target: { value: "200" } });
		await waitFor(() => expect(numbers()).toEqual(["SA-01"]));
		await fireEvent.input(screen.getByLabelText("Amount to"), { target: { value: "300" } });
		await waitFor(() => expect(numbers()).toEqual([]));
		expect(screen.getByText("No invoices match these filters.")).toBeTruthy();
	});
});
