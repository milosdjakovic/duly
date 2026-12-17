import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	// The watcher's last listener, so a test can deliver a change.
	changed: null as ((paths: string[]) => void) | null,
	onVaultChanged: (fn: (paths: string[]) => void) => {
		api.changed = fn;
		return () => {};
	},
	quitAsked: null as (() => void) | null,
	onQuitRequested: (fn: () => void) => {
		api.quitAsked = fn;
		return () => {};
	},
	commands: {
		loadTax: vi.fn(async (): Promise<unknown> => ({ file: {}, revision: "none" })),
		saveTax: vi.fn<(...a: unknown[]) => Promise<unknown>>(async () => ({
			result: "saved",
			slug: "tax",
			revision: "t2",
		})),
		taxForCompany: vi.fn(async (): Promise<unknown> => []),
		taxPresets: vi.fn<(country?: string | null) => Promise<unknown>>(async () => ({
			codes: [],
			thresholds: [],
		})),
		clientPrices: vi.fn<(client?: string) => Promise<unknown>>(async () => []),
		setUnsaved: vi.fn(async () => null),
		quit: vi.fn(async () => null),
		listCompanies: vi.fn(),
		loadCompany: vi.fn(),
		saveCompany: vi.fn(),
		makeDefaultCompany: vi.fn(),
		deleteCompany: vi.fn(),
		companyImage: vi.fn(),
		imagePreview: vi.fn(),
		revealCompany: vi.fn(),
	},
	pickImage: vi.fn(),
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import { helpText } from "../record/help";
import Harness from "./test/Harness.svelte";

const card = (slug: string, name: string, is_default = false) => ({
	slug,
	name,
	display_name: null,
	is_default,
	problem: null,
});
const KEEP = { logo: { action: "keep" }, signature: { action: "keep" } };
const tick = () => new Promise((r) => setTimeout(r, 0));

afterEach(cleanup);
beforeEach(() => {
	vi.clearAllMocks();
	localStorage.clear();
});

function opened(identity: object, extra: object = {}) {
	api.commands.loadCompany.mockResolvedValue({
		slug: "acme",
		identity,
		revision: "r1",
		is_default: true,
		...extra,
	});
}

async function openAcme(identity: object = { name: "Acme" }) {
	api.commands.listCompanies.mockResolvedValue([card("acme", "Acme", true)]);
	opened(identity);
	render(Harness);
	await fireEvent.click(await screen.findByRole("button", { name: "Edit Acme" }));
	await screen.findByRole("heading", { name: "Acme", level: 2 });
}

const save = () => screen.getByRole("button", { name: "Save" });
/** Clicks Save once the form has taken the change in (it's enabled), and waits for the call:
 *  under load the change can land a tick after the input event. */
async function saveWhenReady(call: { mock: { calls: unknown[] } }) {
	await waitFor(() => expect(save().hasAttribute("disabled")).toBe(false));
	await fireEvent.click(save());
	await waitFor(() => expect(call.mock.calls.length).toBeGreaterThan(0));
}

describe("Companies list", () => {
	// scenario: COMP-01
	it("explains companies and offers to add the first one", async () => {
		api.commands.listCompanies.mockResolvedValue([]);
		render(Harness);
		expect(await screen.findByText("No companies yet.")).toBeTruthy();
		expect(await helpText("About companies")).toContain("A company is a business you invoice from");
		expect(screen.getByRole("button", { name: "New company" })).toBeTruthy();
	});

	// scenario: COMP-06
	it("marks the default company", async () => {
		api.commands.listCompanies.mockResolvedValue([
			card("acme", "Acme", true),
			card("beta", "Beta"),
		]);
		render(Harness);
		const items = within(await screen.findByRole("list", { name: "Companies" })).getAllByRole(
			"listitem",
		);
		expect(within(items[0]).getByText("Default")).toBeTruthy();
		expect(within(items[1]).queryByText("Default")).toBeNull();
	});

	// scenario: COMP-07
	it("makes another company the default", async () => {
		api.commands.listCompanies.mockResolvedValue([
			card("acme", "Acme", true),
			card("beta", "Beta"),
		]);
		opened({ name: "Beta" }, { slug: "beta", is_default: false });
		api.commands.makeDefaultCompany.mockResolvedValue(null);
		render(Harness);
		const list = await screen.findByRole("list", { name: "Companies" });
		expect(within(list).getByText("Default")).toBeTruthy();
		await fireEvent.click(await screen.findByRole("button", { name: "Edit Beta" }));
		await fireEvent.click(await screen.findByRole("button", { name: "Make default" }));
		expect(api.commands.makeDefaultCompany).toHaveBeenCalledWith("beta");
		await waitFor(() => expect(screen.queryByRole("button", { name: "Make default" })).toBeNull());
	});

	// scenario: COMP-19
	it("shows a file that can't be read, with where to fix it", async () => {
		api.commands.listCompanies.mockResolvedValue([
			{
				...card("broken", "broken"),
				problem: { path: "identities/broken/identity.toml", message: "invalid string", line: 3 },
			},
		]);
		render(Harness);
		expect(await screen.findByText("Can't be read (line 3): invalid string")).toBeTruthy();
		expect(screen.queryByRole("button", { name: "Edit broken" })).toBeNull();
		await fireEvent.click(screen.getByRole("button", { name: /Show/ }));
		expect(api.commands.revealCompany).toHaveBeenCalledWith("broken");
	});
});

describe("Adding a company", () => {
	// scenario: COMP-02
	it("needs only a name and saves it", async () => {
		api.commands.listCompanies.mockResolvedValue([]);
		api.commands.saveCompany.mockResolvedValue({
			result: "saved",
			slug: "acme-studio",
			revision: "r1",
		});
		opened({ name: "Acme Studio" }, { slug: "acme-studio" });
		render(Harness);
		await fireEvent.click(await screen.findByRole("button", { name: "New company" }));
		expect(screen.getByRole("heading", { name: "New company", level: 2 })).toBeTruthy();
		await fireEvent.click(save());
		expect(api.commands.saveCompany).not.toHaveBeenCalled();
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: " Acme Studio " } });
		await fireEvent.click(save());
		expect(api.commands.saveCompany).toHaveBeenCalledWith(
			null,
			{ name: "Acme Studio" },
			null,
			KEEP,
		);
		await tick();
		expect(api.commands.loadCompany).toHaveBeenCalledWith("acme-studio");
	});

	// scenario: COMP-03
	it("leaves nothing behind when cancelled", async () => {
		api.commands.listCompanies.mockResolvedValue([]);
		render(Harness);
		await fireEvent.click(await screen.findByRole("button", { name: "New company" }));
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Acme" } });
		await fireEvent.click(screen.getByRole("button", { name: "Back" }));
		await fireEvent.click(await screen.findByRole("button", { name: "Don't save" }));
		await screen.findByText("No companies yet.");
		expect(api.commands.saveCompany).not.toHaveBeenCalled();
	});
});

describe("Editing a company", () => {
	// scenario: COMP-08
	it("shows unsaved changes, saves with ⌘S and asks before leaving", async () => {
		const onnavigate = vi.fn();
		api.commands.listCompanies.mockResolvedValue([card("acme", "Acme", true)]);
		opened({ name: "Acme" });
		render(Harness, { onnavigate });
		await fireEvent.click(await screen.findByRole("button", { name: "Edit Acme" }));
		await screen.findByLabelText("Email");
		expect(save().hasAttribute("disabled")).toBe(true);
		await fireEvent.input(screen.getByLabelText("Email"), {
			target: { value: "billing@example.com" },
		});
		expect(screen.getByRole("status", { name: "Unsaved changes" })).toBeTruthy();

		await fireEvent.click(screen.getByRole("button", { name: "Invoices" }));
		await fireEvent.click(await screen.findByRole("button", { name: "Cancel" }));
		await tick();
		expect(onnavigate).not.toHaveBeenCalled();
		expect((screen.getByLabelText("Email") as HTMLInputElement).value).toBe("billing@example.com");

		api.commands.saveCompany.mockResolvedValue({ result: "saved", slug: "acme", revision: "r2" });
		await fireEvent.keyDown(window, { key: "s", metaKey: true });
		expect(api.commands.saveCompany).toHaveBeenCalledWith(
			"acme",
			{ name: "Acme", email: "billing@example.com" },
			"r1",
			KEEP,
		);
	});

	// scenario: COMP-20
	it("asks before overwriting a file that changed elsewhere", async () => {
		await openAcme();
		await fireEvent.input(screen.getByLabelText("Email"), { target: { value: "a@example.com" } });
		api.commands.saveCompany.mockResolvedValueOnce({ result: "changed_on_disk" });
		await fireEvent.click(save());
		await fireEvent.click(await screen.findByRole("button", { name: "Overwrite with mine" }));
		expect(api.commands.saveCompany).toHaveBeenLastCalledWith(
			"acme",
			{ name: "Acme", email: "a@example.com" },
			null,
			KEEP,
		);
	});

	// scenario: COMP-09
	it("suggests ID labels for the company's country", async () => {
		await openAcme({ name: "Acme", country: "RS" });
		await fireEvent.click(screen.getByRole("button", { name: "Add ID" }));
		await fireEvent.click(screen.getByRole("button", { name: "Add ID" }));
		expect(screen.getByLabelText("ID label 1").textContent).toContain("Matični broj (company no.)");
		expect(screen.getByLabelText("ID label 2").textContent).toContain("PIB (tax ID)");
	});

	// scenario: COMP-12
	it("saves a text signature, and a picked signature image", async () => {
		await openAcme();
		api.pickImage.mockResolvedValue("/Users/me/sig.png");
		api.commands.imagePreview.mockResolvedValue("data:image/png;base64,AA==");
		api.commands.saveCompany.mockResolvedValue({ result: "saved", slug: "acme", revision: "r2" });
		await fireEvent.input(screen.getByLabelText("Email signature"), {
			target: { value: "Jane Doe\n" },
		});
		await fireEvent.click(screen.getByRole("button", { name: "Choose signature" }));
		await screen.findByRole("img", { name: "Signature" });
		await fireEvent.click(save());
		expect(api.commands.saveCompany).toHaveBeenCalledWith(
			"acme",
			{ name: "Acme", signature_text: "Jane Doe" },
			"r1",
			{ logo: { action: "keep" }, signature: { action: "replace", source: "/Users/me/sig.png" } },
		);
	});

	// scenario: COMP-10
	it("refuses a file that isn't an image, keeping the old logo", async () => {
		await openAcme();
		api.pickImage.mockResolvedValue("/Users/me/notes.pdf");
		api.commands.imagePreview.mockRejectedValue({
			kind: "invalid",
			path: "/Users/me/notes.pdf",
			message: "this isn't a PNG, JPG or SVG image.",
		});
		await fireEvent.click(screen.getByRole("button", { name: "Choose logo" }));
		expect(await screen.findByRole("alert")).toHaveProperty(
			"textContent",
			expect.stringContaining("PNG, JPG or SVG"),
		);
		expect(save().hasAttribute("disabled")).toBe(true);
	});

	// scenario: COMP-11
	it("removes the logo on save", async () => {
		api.commands.companyImage.mockResolvedValue("data:image/png;base64,AA==");
		await openAcme({ name: "Acme", logo: "logo.png" });
		await fireEvent.click(await screen.findByRole("button", { name: "Remove logo" }));
		api.commands.saveCompany.mockResolvedValue({ result: "saved", slug: "acme", revision: "r2" });
		await fireEvent.click(save());
		expect(api.commands.saveCompany).toHaveBeenCalledWith(
			"acme",
			{ name: "Acme", logo: "logo.png" },
			"r1",
			{
				logo: { action: "remove" },
				signature: { action: "keep" },
			},
		);
	});

	// scenario: COMP-13
	it("adds a bank account from a preset", async () => {
		await openAcme();
		await fireEvent.click(screen.getByRole("button", { name: "USD wire" }));
		const account = screen.getByRole("group", { name: "Account 1" });
		expect(within(account).getByText("Account 1 · USD")).toBeTruthy();
		await fireEvent.input(within(account).getByLabelText("Bank of account 1"), {
			target: { value: "Example Bank" },
		});
		api.commands.saveCompany.mockResolvedValue({ result: "saved", slug: "acme", revision: "r2" });
		await saveWhenReady(api.commands.saveCompany);
		const sent = api.commands.saveCompany.mock.calls[0][1];
		// The template's fields stay, empty ones too, so the account keeps its shape when reopened.
		expect(sent.payment_accounts).toEqual([
			{
				id: "",
				currencies: ["USD"],
				fields: [
					{ label: "Bank", value: "Example Bank" },
					{ label: "Account number", value: "" },
					{ label: "Routing number (ABA)", value: "" },
					{ label: "SWIFT", value: "" },
					{ label: "Intermediary bank", value: "" },
				],
			},
		]);
	});

	// scenario: COMP-14
	it("uses the first account for a currency, and reordering changes it", async () => {
		await openAcme({
			name: "Acme",
			payment_accounts: [
				{ id: "eur", currencies: ["EUR"], fields: [{ label: "IBAN", value: "XX01" }] },
				{ id: "eur-2", currencies: ["EUR"], fields: [{ label: "IBAN", value: "XX02" }] },
			],
		});
		const first = screen.getByRole("group", { name: "Account 1" });
		expect(within(first).getByText("Used for new EUR invoices.")).toBeTruthy();
		await fireEvent.click(screen.getByRole("button", { name: "Move account 2 up" }));
		expect(
			(
				within(screen.getByRole("group", { name: "Account 1" })).getByLabelText(
					"IBAN of account 1",
				) as HTMLInputElement
			).value,
		).toBe("XX02");
		api.commands.saveCompany.mockResolvedValue({ result: "saved", slug: "acme", revision: "r2" });
		await fireEvent.click(save());
		const sent = api.commands.saveCompany.mock.calls[0][1];
		expect(sent.payment_accounts.map((a: { id: string }) => a.id)).toEqual(["eur-2", "eur"]);
	});

	// scenario: COMP-15
	it("chooses an invoice number format", async () => {
		await openAcme({ name: "Acme", numbering: { prefix: "AS" } });
		expect(screen.getByLabelText("Format").textContent).toContain("Choose a format");
		await fireEvent.click(screen.getByLabelText("Format"));
		const option = await screen.findByRole("option", { name: "AS-1/2026" });
		await fireEvent.pointerUp(option, { pointerType: "mouse" });
		api.commands.saveCompany.mockResolvedValue({ result: "saved", slug: "acme", revision: "r2" });
		await fireEvent.click(save());
		expect(api.commands.saveCompany.mock.calls[0][1].numbering).toEqual({
			prefix: "AS",
			pattern: "{{identity.prefix}}-{{seq}}/{{year}}",
		});
	});

	// scenario: COMP-15
	it("chooses numbers per client", async () => {
		await openAcme({ name: "Acme", numbering: { prefix: "AS" } });
		await fireEvent.click(screen.getByLabelText("Format"));
		const option = await screen.findByRole("option", { name: "EX-01/26 · per client, yearly" });
		await fireEvent.pointerUp(option, { pointerType: "mouse" });
		expect(await screen.findByText(/Each client gets its own prefix/)).toBeTruthy();
		// Per client always starts again each year: no counting choice.
		expect(screen.queryByLabelText("Counting")).toBeNull();
		api.commands.saveCompany.mockResolvedValue({ result: "saved", slug: "acme", revision: "r2" });
		await fireEvent.click(save());
		expect(api.commands.saveCompany.mock.calls[0][1].numbering).toEqual({
			prefix: "AS",
			pattern: "{{prefix}}-{{seq}}/{{yy}}",
			seq_padding: 2,
			scope: "client",
			reset: "yearly",
		});
	});

	// scenario: TAX-19
	it("watches no VAT limit until I add one, and says so", async () => {
		api.commands.taxPresets.mockResolvedValue({
			codes: [],
			thresholds: [
				{ amount: 800000000, currency: "RSD", window: "rolling", months: 12, basis: "paid" },
			],
		});
		await openAcme({ name: "Acme", country: "RS" });
		// The country's limit is offered, never filled in by itself.
		await screen.findByRole("button", { name: "Use the limit for Serbia" });
		expect(screen.queryByRole("group", { name: "VAT limit 1" })).toBeNull();
		expect(screen.getByText(/No VAT limit watched/)).toBeTruthy();
		// Added, then removed: back to none, and the note says so again.
		await fireEvent.click(screen.getByRole("button", { name: "Use the limit for Serbia" }));
		expect(screen.queryByText(/No VAT limit watched/)).toBeNull();
		await fireEvent.click(screen.getByRole("button", { name: "Remove this limit" }));
		expect(screen.getByText(/No VAT limit watched/)).toBeTruthy();
	});

	// scenario: TAX-08, TAX-18
	it("sets the company's tax code and the VAT limit preset for its country", async () => {
		api.commands.loadTax.mockResolvedValue({
			file: {
				codes: [{ id: "rs-not-vat-registered", label: "Not in the VAT system", category: "O" }],
			},
			revision: "r",
		});
		api.commands.taxPresets.mockResolvedValue({
			codes: [],
			thresholds: [
				{ amount: 800000000, currency: "RSD", window: "rolling", months: 12, basis: "paid" },
			],
		});
		await openAcme({ name: "Acme", country: "RS" });
		await fireEvent.click(screen.getByLabelText("Clients in Serbia"));
		const option = await screen.findByRole("option", { name: "Not in the VAT system" });
		await fireEvent.pointerUp(option, { pointerType: "mouse" });
		await fireEvent.click(await screen.findByRole("button", { name: "Use the limit for Serbia" }));
		const limit = screen.getByRole("group", { name: "VAT limit 1" });
		expect((within(limit).getByLabelText("Amount") as HTMLInputElement).value).toBe("8000000.00");
		expect(within(limit).getByLabelText("What counts").textContent).toContain("Payments received");
		api.commands.saveCompany.mockResolvedValue({ result: "saved", slug: "acme", revision: "r2" });
		await fireEvent.click(save());
		const identity = api.commands.saveCompany.mock.calls[0][1];
		expect(identity.tax).toBe("rs-not-vat-registered");
		expect(identity.tax_thresholds).toEqual([
			{ amount: 800000000, currency: "RSD", window: "rolling", months: 12, basis: "paid" },
		]);
	});

	// scenario: TAX-17
	it("watches last year and this year as two limits", async () => {
		await openAcme({ name: "Acme" });
		await fireEvent.click(screen.getByRole("button", { name: "Add a VAT limit" }));
		await fireEvent.click(screen.getByRole("button", { name: "Add a VAT limit" }));
		const [first, second] = [
			screen.getByRole("group", { name: "VAT limit 1" }),
			screen.getByRole("group", { name: "VAT limit 2" }),
		];
		const pickIn = async (group: HTMLElement, field: string, name: string) => {
			await fireEvent.click(within(group).getByLabelText(field));
			await fireEvent.pointerUp(await screen.findByRole("option", { name }), {
				pointerType: "mouse",
			});
			await waitFor(() => expect(screen.queryByRole("listbox")).toBeNull());
		};
		await fireEvent.input(within(first).getByLabelText("Name"), { target: { value: "Last year" } });
		await fireEvent.input(within(first).getByLabelText("Amount"), { target: { value: "25000" } });
		await pickIn(first, "Counted over", "Last calendar year");
		expect(within(first).queryByLabelText("Months")).toBeNull();
		await fireEvent.input(within(second).getByLabelText("Amount"), { target: { value: "100000" } });
		await pickIn(second, "Counted over", "This calendar year");
		await pickIn(second, "What counts", "Payments received");
		api.commands.saveCompany.mockResolvedValue({ result: "saved", slug: "acme", revision: "r2" });
		await fireEvent.click(save());
		const limits = api.commands.saveCompany.mock.calls[0][1].tax_thresholds;
		expect(limits).toHaveLength(2);
		expect(limits[0]).toMatchObject({
			label: "Last year",
			amount: 2500000,
			window: "previous-year",
		});
		expect(limits[0].months).toBeUndefined();
		expect(limits[1]).toMatchObject({ amount: 10000000, window: "calendar-year", basis: "paid" });
	});

	// scenario: TAX-11
	it("sets one code for clients at home and one for clients abroad", async () => {
		api.commands.loadTax.mockResolvedValue({
			file: {
				codes: [
					{ id: "rs-not-vat-registered", label: "Not in the VAT system", category: "O" },
					{ id: "rs-services-abroad", label: "Services abroad", category: "O" },
				],
			},
			revision: "r",
		});
		await openAcme({ name: "Acme", country: "RS" });
		const pick = async (field: string, name: string) => {
			await fireEvent.click(screen.getByLabelText(field));
			const option = await screen.findByRole("option", { name });
			await fireEvent.pointerUp(option, { pointerType: "mouse" });
			await waitFor(() => expect(screen.queryByRole("listbox")).toBeNull());
		};
		// Abroad starts as the same as at home.
		expect(screen.getByLabelText("Clients abroad").textContent).toContain("Same as in Serbia");
		await pick("Clients in Serbia", "Not in the VAT system");
		await pick("Clients abroad", "Services abroad");
		await waitFor(() =>
			expect(api.commands.taxForCompany).toHaveBeenLastCalledWith(
				"rs-not-vat-registered",
				"rs-services-abroad",
				"RS",
				"acme",
			),
		);
		api.commands.saveCompany.mockResolvedValue({ result: "saved", slug: "acme", revision: "r2" });
		await fireEvent.click(save());
		const identity = api.commands.saveCompany.mock.calls[0][1];
		expect(identity.tax).toBe("rs-not-vat-registered");
		expect(identity.tax_abroad).toBe("rs-services-abroad");
	});

	describe("In the VAT system", () => {
		const OFF = { id: "rs-not-vat-registered", label: "Not in the VAT system", category: "O", note: "Not registered for VAT." };
		const HOME = { id: "rs-standard", label: "Serbian VAT 20 %", category: "S", rate_bp: 2000 };
		const ABROAD = { id: "rs-services-abroad", label: "Services abroad", category: "O", note: "VAT not charged." };
		let codes: object[] = [];
		beforeEach(() => {
			codes = [OFF];
			api.commands.loadTax.mockImplementation(async () => ({ file: { codes }, revision: "t" }));
			api.commands.saveTax.mockImplementation(async (...a: unknown[]) => {
				codes = (a[0] as { codes: object[] }).codes;
				return { result: "saved", slug: "tax", revision: "t2" };
			});
			api.commands.taxPresets.mockImplementation(async () => ({
				codes: [OFF, HOME, ABROAD].map((code) => ({ country: "RS", code })),
				thresholds: [],
				vat_switch: { off: OFF.id, home: HOME.id, abroad: ABROAD.id },
			}));
			api.commands.taxForCompany.mockImplementation(async (...a: unknown[]) => {
				const [tax, abroad] = a as [string | null, string | null];
				return abroad
					? [{ country: "RS", code: tax }, { country: null, code: abroad }]
					: [{ country: null, code: tax }];
			});
			// Saved, the form reads the company back as it was written.
			api.commands.saveCompany.mockImplementation(async (...a: unknown[]) => {
				opened(a[1] as object);
				return { result: "saved", slug: "acme", revision: "r2" };
			});
		});
		afterEach(() => {
			// Back to the file's defaults, so later tests don't see this company's tax.
			api.commands.loadTax.mockImplementation(async () => ({ file: {}, revision: "none" }));
			api.commands.saveTax.mockImplementation(async () => ({ result: "saved", slug: "tax", revision: "t2" }));
			api.commands.taxPresets.mockImplementation(async () => ({ codes: [], thresholds: [] }));
			api.commands.taxForCompany.mockImplementation(async () => []);
			api.commands.saveCompany.mockReset();
		});
		const vat = () => screen.findByRole("switch", { name: "In the VAT system" });

		// scenario: TAX-20
		it("on: VAT at home and none abroad, adding the missing codes; off: one code for all", async () => {
			await openAcme({ name: "Acme", country: "RS", tax: OFF.id });
			await waitFor(async () => expect((await vat()).getAttribute("aria-checked")).toBe("false"));
			expect((screen.getByLabelText("Note on invoices") as HTMLTextAreaElement).value).toBe(
				"Not registered for VAT.",
			);
			await fireEvent.click(await vat());
			await waitFor(() => expect(api.commands.saveTax).toHaveBeenCalled());
			expect(codes.map((c) => (c as { id: string }).id)).toEqual([OFF.id, HOME.id, ABROAD.id]);
			expect(
				((await screen.findByLabelText("Note for clients abroad")) as HTMLTextAreaElement).value,
			).toBe("VAT not charged.");
			expect((await vat()).getAttribute("aria-checked")).toBe("true");
			await saveWhenReady(api.commands.saveCompany);
			let identity = api.commands.saveCompany.mock.calls[0][1];
			expect([identity.tax, identity.tax_abroad]).toEqual([HOME.id, ABROAD.id]);

			await fireEvent.click(await vat());
			await saveWhenReady(api.commands.saveCompany);
			await waitFor(() => expect(api.commands.saveCompany).toHaveBeenCalledTimes(2));
			identity = api.commands.saveCompany.mock.calls[1][1];
			expect(identity.tax).toBe(OFF.id);
			expect("tax_abroad" in identity).toBe(false);
		});

		// scenario: TAX-20
		it("isn't offered where the country has no switch", async () => {
			api.commands.taxPresets.mockImplementation(async () => ({ codes: [], thresholds: [] }));
			await openAcme({ name: "Acme", country: "DE" });
			expect(screen.getByLabelText("Clients in Germany")).toBeTruthy();
			expect(screen.queryByRole("switch", { name: "In the VAT system" })).toBeNull();
		});

		// scenario: TAX-21
		it("saves the note into the tax code with the company, and empty prints nothing", async () => {
			await openAcme({ name: "Acme", country: "RS", tax: OFF.id });
			const note = await screen.findByLabelText("Note on invoices");
			await waitFor(() => expect((note as HTMLTextAreaElement).value).toBe("Not registered for VAT."));
			await fireEvent.input(note, { target: { value: "Paušalac, not in VAT." } });
			await saveWhenReady(api.commands.saveCompany);
			expect((codes[0] as { note?: string }).note).toBe("Paušalac, not in VAT.");

			const again = await screen.findByLabelText("Note on invoices");
			await waitFor(() => expect((again as HTMLTextAreaElement).value).toBe("Paušalac, not in VAT."));
			await fireEvent.input(again, { target: { value: "" } });
			await saveWhenReady(api.commands.saveCompany);
			await waitFor(() => expect("note" in (codes[0] as object)).toBe(false));
		});
	});

	it("asks for the company's country before a code for clients abroad", async () => {
		await openAcme({ name: "Acme" });
		expect((screen.getByLabelText("Clients abroad") as HTMLButtonElement).disabled).toBe(true);
		expect(screen.getByText("Set the company's country first.")).toBeTruthy();
	});

	it("drops the abroad code when set back to the same as at home", async () => {
		await openAcme({ name: "Acme", country: "RS", tax: "a", tax_abroad: "b" });
		await fireEvent.click(screen.getByLabelText("Clients abroad"));
		const option = await screen.findByRole("option", { name: "Same as in Serbia" });
		await fireEvent.pointerUp(option, { pointerType: "mouse" });
		api.commands.saveCompany.mockResolvedValue({ result: "saved", slug: "acme", revision: "r2" });
		await fireEvent.click(save());
		const identity = api.commands.saveCompany.mock.calls[0][1];
		expect(identity.tax).toBe("a");
		expect("tax_abroad" in identity).toBe(false);
	});

	// scenario: TAX-08
	it("refuses a limit that isn't an amount, keeps what it doesn't show, and Remove drops it", async () => {
		await openAcme({
			name: "Acme",
			tax_thresholds: [{ amount: 100, currency: "EUR", window: "calendar-year", note: "mine" }],
		});
		const limit = screen.getByRole("group", { name: "VAT limit 1" });
		await fireEvent.input(within(limit).getByLabelText("Amount"), { target: { value: "lots" } });
		await fireEvent.click(save());
		expect(screen.getByText("Enter an amount, like 8000000.")).toBeTruthy();
		expect(api.commands.saveCompany).not.toHaveBeenCalled();

		await fireEvent.input(within(limit).getByLabelText("Amount"), { target: { value: "85,000" } });
		api.commands.saveCompany.mockResolvedValue({ result: "saved", slug: "acme", revision: "r2" });
		await fireEvent.click(save());
		expect(api.commands.saveCompany.mock.calls[0][1].tax_thresholds).toEqual([
			{ amount: 8500000, currency: "EUR", window: "calendar-year", note: "mine" },
		]);

		// Saved, the form reads the company again: find the limit anew.
		const again = await screen.findByRole("group", { name: "VAT limit 1" });
		await fireEvent.click(within(again).getByRole("button", { name: "Remove this limit" }));
		expect(screen.queryByRole("group", { name: "VAT limit 1" })).toBeNull();
		api.commands.saveCompany.mockResolvedValue({ result: "saved", slug: "acme", revision: "r3" });
		await fireEvent.click(save());
		await waitFor(() => expect(api.commands.saveCompany).toHaveBeenCalledTimes(2));
		expect("tax_thresholds" in api.commands.saveCompany.mock.calls[1][1]).toBe(false);
	});

	// scenario: TAX-08
	it("needs an amount and whole months to watch a limit", async () => {
		await openAcme({
			name: "Acme",
			tax_thresholds: [{ amount: 100, currency: "EUR", window: "rolling" }],
		});
		const limit = screen.getByRole("group", { name: "VAT limit 1" });
		await fireEvent.input(within(limit).getByLabelText("Amount"), { target: { value: "" } });
		await fireEvent.click(save());
		expect(screen.getByText("Enter an amount, like 8000000.")).toBeTruthy();
		await fireEvent.input(within(limit).getByLabelText("Amount"), { target: { value: "100" } });
		await fireEvent.input(within(limit).getByLabelText("Months"), { target: { value: "12abc" } });
		await fireEvent.click(save());
		expect(screen.getByText("Enter a number of months, like 12.")).toBeTruthy();
		expect(api.commands.saveCompany).not.toHaveBeenCalled();
	});

	// scenario: COMP-16
	it("shows the placeholder of a field of my own once it's saved", async () => {
		await openAcme({
			name: "Acme",
			custom: [{ key: "vat_office", label: "VAT office", value: "3" }],
		});
		const saved = screen.getByRole("group", { name: "Field 1" });
		expect(within(saved).getByText("{{identity.custom.vat_office}}")).toBeTruthy();
		await fireEvent.input(within(saved).getByLabelText("Label"), {
			target: { value: "Tax office" },
		});
		expect(within(saved).getByText("{{identity.custom.vat_office}}")).toBeTruthy();
		await fireEvent.click(screen.getAllByRole("button", { name: "Add field" }).at(-1)!);
		const fresh = screen.getByRole("group", { name: "Field 2" });
		expect(within(fresh).getByText("Its placeholder appears after saving.")).toBeTruthy();
	});

	// scenario: COMP-17
	it("explains why a company in use can't be deleted", async () => {
		await openAcme();
		api.commands.deleteCompany.mockResolvedValue({
			result: "in_use",
			clients: ["Example Ltd"],
			invoices: 2,
		});
		await fireEvent.click(screen.getByRole("button", { name: "Delete company" }));
		await fireEvent.click(await screen.findByRole("button", { name: "Delete" }));
		expect(await screen.findByText("Acme is still in use")).toBeTruthy();
		expect(screen.getByText("Client: Example Ltd")).toBeTruthy();
		expect(screen.getByText("2 invoices")).toBeTruthy();
	});

	// scenario: COMP-18
	it("goes back to the list after deleting", async () => {
		await openAcme();
		api.commands.deleteCompany.mockResolvedValue({ result: "deleted" });
		api.commands.listCompanies.mockResolvedValue([]);
		await fireEvent.click(screen.getByRole("button", { name: "Delete company" }));
		await fireEvent.click(await screen.findByRole("button", { name: "Delete" }));
		expect(api.commands.deleteCompany).toHaveBeenCalledWith("acme");
		await screen.findByText("No companies yet.");
	});
});

describe("Opening a form", () => {
	// scenario: COMP-21
	it("puts the cursor in the first field, for a new company and an existing one", async () => {
		api.commands.listCompanies.mockResolvedValue([]);
		render(Harness);
		await fireEvent.click(await screen.findByRole("button", { name: "New company" }));
		await tick();
		expect(document.activeElement).toBe(screen.getByLabelText("Name"));
		cleanup();
		await openAcme();
		await tick();
		expect(document.activeElement).toBe(screen.getByLabelText("Name"));
	});
});

describe("Changes from outside the app", () => {
	const change = async (paths: string[]) => {
		api.changed?.(paths);
		await tick();
		await tick();
	};

	// scenario: VAULT-10
	it("reloads the list when a company file changes", async () => {
		api.commands.listCompanies.mockResolvedValue([card("acme", "Acme", true)]);
		render(Harness);
		await screen.findByRole("button", { name: "Edit Acme" });
		api.commands.listCompanies.mockResolvedValue([card("acme", "Acme Studio", true)]);
		await change(["clients/x.toml"]);
		expect(api.commands.listCompanies).toHaveBeenCalledTimes(1);
		await change(["identities/acme/identity.toml"]);
		expect(await screen.findByRole("button", { name: "Edit Acme Studio" })).toBeTruthy();
	});

	// scenario: VAULT-11
	it("takes the new values into a form I haven't touched, with a note", async () => {
		await openAcme({ name: "Acme", email: "old@example.com" });
		opened({ name: "Acme", email: "new@example.com" }, { revision: "r2" });
		await change(["identities/acme/identity.toml"]);
		expect((screen.getByLabelText("Email") as HTMLInputElement).value).toBe("new@example.com");
		expect(screen.getByText("Updated from the file.")).toBeTruthy();
	});

	// scenario: VAULT-12
	it("keeps my unsaved edits and asks, when the file changes", async () => {
		await openAcme();
		await fireEvent.input(screen.getByLabelText("Email"), {
			target: { value: "mine@example.com" },
		});
		opened({ name: "Acme", email: "theirs@example.com" }, { revision: "r2" });
		await change(["identities/acme/identity.toml"]);
		const bar = screen.getByRole("alert");
		expect(bar.textContent).toContain("changed outside the app");
		expect((screen.getByLabelText("Email") as HTMLInputElement).value).toBe("mine@example.com");
		expect(api.commands.saveCompany).not.toHaveBeenCalled();
		await fireEvent.click(within(bar).getByRole("button", { name: "Load the new version" }));
		await tick();
		expect((screen.getByLabelText("Email") as HTMLInputElement).value).toBe("theirs@example.com");
		expect(screen.queryByRole("alert")).toBeNull();
	});

	// scenario: VAULT-13
	it("says so when the open company's file is gone, and saving puts it back", async () => {
		await openAcme();
		api.commands.loadCompany.mockRejectedValueOnce({ kind: "not_found", path: "x" });
		await change(["identities/acme/identity.toml"]);
		const bar = screen.getByRole("alert");
		expect(bar.textContent).toContain("deleted or moved");
		api.commands.saveCompany.mockResolvedValue({ result: "saved", slug: "acme", revision: "r9" });
		await fireEvent.click(within(bar).getByRole("button", { name: "Save to put it back" }));
		expect(api.commands.saveCompany).toHaveBeenCalledWith("acme", { name: "Acme" }, null, KEEP);
	});

	// scenario: VAULT-13
	it("notices when the whole company folder is moved away", async () => {
		await openAcme();
		api.commands.loadCompany.mockRejectedValueOnce({ kind: "not_found", path: "x" });
		await change(["identities/acme"]);
		expect(screen.getByRole("alert").textContent).toContain("deleted or moved");
	});

	// scenario: VAULT-10
	it("reloads everything when the app couldn't follow (empty path)", async () => {
		api.commands.listCompanies.mockResolvedValue([card("acme", "Acme", true)]);
		render(Harness);
		await screen.findByRole("button", { name: "Edit Acme" });
		await change([""]);
		expect(api.commands.listCompanies).toHaveBeenCalledTimes(2);
	});

	// scenario: VAULT-17
	it("doesn't react to the app's own save coming back", async () => {
		await openAcme();
		await fireEvent.input(screen.getByLabelText("Email"), { target: { value: "a@example.com" } });
		api.commands.saveCompany.mockResolvedValue({ result: "saved", slug: "acme", revision: "r2" });
		opened({ name: "Acme", email: "a@example.com" }, { revision: "r2" });
		await fireEvent.click(save());
		await tick();
		await change(["identities/acme/identity.toml"]);
		expect(screen.queryByRole("alert")).toBeNull();
		expect(screen.queryByText("Updated from the file.")).toBeNull();
	});

	// scenario: VAULT-14
	it("tells Rust about unsaved edits, so quitting asks first", async () => {
		await openAcme();
		expect(api.commands.setUnsaved).toHaveBeenLastCalledWith(false);
		await fireEvent.input(screen.getByLabelText("Email"), { target: { value: "a@example.com" } });
		await tick();
		expect(api.commands.setUnsaved).toHaveBeenLastCalledWith(true);
	});
});

describe("Leaving with unsaved edits", () => {
	// scenario: VAULT-14
	it("asks on quit: Cancel stays, Don't save quits", async () => {
		await openAcme();
		await fireEvent.input(screen.getByLabelText("Email"), { target: { value: "a@example.com" } });
		api.quitAsked?.();
		await fireEvent.click(await screen.findByRole("button", { name: "Cancel" }));
		await tick();
		expect(api.commands.quit).not.toHaveBeenCalled();
		expect((screen.getByLabelText("Email") as HTMLInputElement).value).toBe("a@example.com");
		api.quitAsked?.();
		await fireEvent.click(await screen.findByRole("button", { name: "Don't save" }));
		await tick();
		expect(api.commands.quit).toHaveBeenCalledTimes(1);
	});

	// scenario: VAULT-14
	it("doesn't quit when saving from the quit prompt fails", async () => {
		await openAcme();
		await fireEvent.input(screen.getByLabelText("Email"), { target: { value: "a@example.com" } });
		api.commands.saveCompany.mockResolvedValue({ result: "changed_on_disk" });
		api.quitAsked?.();
		const dialog = await screen.findByRole("dialog");
		await fireEvent.click(within(dialog).getByRole("button", { name: "Save" }));
		await tick();
		await tick();
		expect(api.commands.quit).not.toHaveBeenCalled();
	});

	// scenario: COMP-08
	it("can save from the prompt, then leaves", async () => {
		const onnavigate = vi.fn();
		api.commands.listCompanies.mockResolvedValue([card("acme", "Acme", true)]);
		opened({ name: "Acme" });
		render(Harness, { onnavigate });
		await fireEvent.click(await screen.findByRole("button", { name: "Edit Acme" }));
		await fireEvent.input(await screen.findByLabelText("Email"), {
			target: { value: "a@example.com" },
		});
		api.commands.saveCompany.mockResolvedValue({ result: "saved", slug: "acme", revision: "r2" });
		await fireEvent.click(screen.getByRole("button", { name: "Invoices" }));
		const dialog = await screen.findByRole("dialog");
		await fireEvent.click(within(dialog).getByRole("button", { name: "Save" }));
		await tick();
		await tick();
		expect(api.commands.saveCompany).toHaveBeenCalled();
		expect(onnavigate).toHaveBeenCalledWith("invoices");
	});

	// scenario: TAX-10
	it("offers the country's tax codes on the company, and shows who gets which", async () => {
		const NOT_REG = { id: "rs-not-vat-registered", label: "Not in the VAT system", category: "O" };
		api.commands.taxPresets.mockResolvedValue({
			codes: [{ country: "RS", code: NOT_REG }],
			thresholds: [],
		});
		api.commands.loadTax.mockResolvedValue({ file: {}, revision: "none" });
		api.commands.taxForCompany.mockResolvedValue([]);
		await openAcme({ name: "Acme", country: "RS" });
		const section = screen.getByRole("region", { name: "Tax" });
		await fireEvent.click(
			await within(section).findByRole("button", { name: "Add Not in the VAT system" }),
		);
		expect(api.commands.saveTax).toHaveBeenCalledWith({ codes: [NOT_REG] }, "none");

		api.commands.taxForCompany.mockResolvedValue([
			{ country: "RS", code: "rs-not-vat-registered" },
			{ country: null, code: null },
		]);
		api.commands.loadTax.mockResolvedValue({ file: { codes: [NOT_REG] }, revision: "t2" });
		api.changed?.(["tax.toml"]);
		const rows = await within(section).findByRole("list", { name: "Who gets which code" });
		await vi.waitFor(() => expect(rows.textContent).toContain("Clients in Serbia"));
		expect(rows.textContent).toContain("Not in the VAT system");
		expect(rows.textContent).toContain("Clients elsewhere");
		expect(rows.textContent).toContain("No tax code");
		expect(api.commands.taxForCompany).toHaveBeenCalledWith(null, null, "RS", "acme");
	});

	// scenario: TAX-10
	it("goes to all tax codes from the company", async () => {
		const onnavigate = vi.fn();
		api.commands.listCompanies.mockResolvedValue([card("acme", "Acme", true)]);
		opened({ name: "Acme" });
		render(Harness, { props: { onnavigate } });
		await fireEvent.click(await screen.findByRole("button", { name: "Edit Acme" }));
		await fireEvent.click(await screen.findByRole("button", { name: "Manage tax codes" }));
		expect(onnavigate).toHaveBeenCalledWith("settings");
	});
});
