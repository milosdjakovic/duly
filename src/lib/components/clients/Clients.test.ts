import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	pickFolder: vi.fn(),
	changed: null as ((paths: string[]) => void) | null,
	onVaultChanged: (fn: (paths: string[]) => void) => {
		api.changed = fn;
		return () => {};
	},
	onQuitRequested: () => () => {},
	commands: {
		loadTax: vi.fn(async (): Promise<unknown> => ({ file: {}, revision: "none" })),
		taxPresets: vi.fn<(country?: string | null) => Promise<unknown>>(async () => ({
			codes: [],
			threshold: null,
		})),
		clientPrices: vi.fn<(client?: string) => Promise<unknown>>(async () => []),
		blocksForClient: vi.fn<(slug: string | null, client: unknown) => Promise<unknown>>(
			async () => [],
		),
		setUnsaved: vi.fn(async () => null),
		quit: vi.fn(async () => null),
		listClients: vi.fn(),
		loadClient: vi.fn(),
		saveClient: vi.fn(),
		deleteClient: vi.fn(),
		clientOptions: vi.fn(),
		revealClient: vi.fn(),
		statementCompanies: vi.fn(),
		saveStatement: vi.fn(),
		languages: vi.fn(async (): Promise<unknown> => [
			{ code: "en", built_in: true, file: false },
			{ code: "sr", built_in: true, file: false },
		]),
		formatExample: vi.fn(
			async (language: string, dateFormat: string, numberFormat: string): Promise<unknown> => ({
				date: `${language}|${dateFormat}`,
				amount: `${numberFormat} EUR`,
				problem: numberFormat === "12,34" ? "Not a number format" : null,
			}),
		),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import { helpText } from "../record/help";
import Harness from "./test/Harness.svelte";

const card = (slug: string, name: string, more: object = {}) => ({
	slug,
	name,
	country: null,
	currency: null,
	tags: [],
	problem: null,
	...more,
});
const company = (slug: string, name: string, more: object = {}) => ({
	slug,
	name,
	country: null,
	currency: null,
	terms_days: null,
	per_client: false,
	...more,
});
const ONE = {
	companies: [company("acme", "Acme", { currency: "EUR", terms_days: 21 })],
	default_company: "acme",
};
const TWO = {
	companies: [
		company("acme", "Acme", { currency: "EUR" }),
		company("beta", "Beta", { currency: "USD" }),
	],
	default_company: "acme",
};
const tick = () => new Promise((r) => setTimeout(r, 0));
const save = () => screen.getByRole("button", { name: "Save" });
const saved = (slug = "example") => ({ result: "saved", slug, revision: "r2" });
/** Clicks Save once the form has taken the change in (it's enabled), and waits for the call:
 *  under load the change can land a tick after the input event. */
async function saveWhenReady(call: { mock: { calls: unknown[] } }) {
	await waitFor(() => expect(save().hasAttribute("disabled")).toBe(false));
	await fireEvent.click(save());
	await waitFor(() => expect(call.mock.calls.length).toBeGreaterThan(0));
}

afterEach(cleanup);
beforeEach(() => {
	vi.clearAllMocks();
	localStorage.clear();
	api.commands.clientOptions.mockResolvedValue(ONE);
});

function opened(client: object, extra: object = {}) {
	api.commands.loadClient.mockResolvedValue({ slug: "example", client, revision: "r1", ...extra });
}

async function openExample(client: object = { name: "Example" }) {
	api.commands.listClients.mockResolvedValue([card("example", "Example")]);
	opened(client);
	render(Harness);
	await fireEvent.click(await screen.findByRole("button", { name: "Edit Example" }));
	await screen.findByRole("heading", { name: "Example", level: 2 });
	await tick();
}

async function addClient() {
	api.commands.listClients.mockResolvedValue([]);
	render(Harness);
	await fireEvent.click(await screen.findByRole("button", { name: "New client" }));
	await tick();
}

describe("Clients list", () => {
	// scenario: CLIENT-01
	it("explains clients and offers to add the first one", async () => {
		api.commands.listClients.mockResolvedValue([]);
		render(Harness);
		expect(await screen.findByText("No clients yet.")).toBeTruthy();
		expect(await helpText("About clients")).toContain("A client is someone you invoice");
		expect(screen.getByRole("button", { name: "New client" })).toBeTruthy();
	});

	it("lists clients with their country and currency, and no search box of their own", async () => {
		api.commands.listClients.mockResolvedValue([
			card("example", "Example Ltd", { country: "GB", currency: "EUR", tags: ["retainer"] }),
			card("muster", "Muster GmbH", { country: "DE" }),
			card("other", "Other Co"),
		]);
		render(Harness);
		const list = await screen.findByRole("list", { name: "Clients" });
		expect(within(list).getByText("United Kingdom · EUR")).toBeTruthy();
		// Finding one is the command palette's job (⌘O; CLIENT-05, NAV-07).
		expect(screen.queryByLabelText("Search clients")).toBeNull();
		expect(screen.queryByRole("searchbox")).toBeNull();
		expect(within(list).getAllByRole("listitem")).toHaveLength(3);
	});

	// scenario: CLIENT-13
	it("shows a file that can't be read, with where to fix it", async () => {
		api.commands.listClients.mockResolvedValue([
			card("broken", "broken", {
				problem: { path: "clients/broken.toml", message: "invalid string", line: 3 },
			}),
		]);
		render(Harness);
		expect(await screen.findByText("Can't be read (line 3): invalid string")).toBeTruthy();
		expect(screen.queryByRole("button", { name: "Edit broken" })).toBeNull();
		await fireEvent.click(screen.getByRole("button", { name: /Show/ }));
		expect(api.commands.revealClient).toHaveBeenCalledWith("broken");
	});
});

describe("Adding a client", () => {
	// scenario: CLIENT-02
	it("needs only a name and saves it", async () => {
		await addClient();
		expect(screen.getByRole("heading", { name: "New client", level: 2 })).toBeTruthy();
		await fireEvent.click(save());
		expect(api.commands.saveClient).not.toHaveBeenCalled();
		api.commands.saveClient.mockResolvedValue(saved("example-ltd"));
		opened({ name: "Example Ltd" }, { slug: "example-ltd" });
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: " Example Ltd " } });
		await fireEvent.click(save());
		expect(api.commands.saveClient).toHaveBeenCalledWith(null, { name: "Example Ltd" }, null);
		await tick();
		expect(api.commands.loadClient).toHaveBeenCalledWith("example-ltd");
	});

	// scenario: CLIENT-06
	it("asks which company bills them only when there's a choice", async () => {
		await addClient();
		expect(screen.queryByLabelText("Billed from")).toBeNull();
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Solo" } });
		api.commands.saveClient.mockResolvedValue(saved());
		await fireEvent.click(save());
		expect(api.commands.saveClient).toHaveBeenLastCalledWith(null, { name: "Solo" }, null);
		cleanup();
		api.commands.saveClient.mockClear();

		api.commands.clientOptions.mockResolvedValue(TWO);
		await addClient();
		const billed = screen.getByLabelText("Billed from");
		expect(billed.textContent).toContain("Acme");
		// Preselecting the default isn't an edit of mine: leaving doesn't ask.
		expect(screen.queryByRole("status", { name: "Unsaved changes" })).toBeNull();
		await fireEvent.click(billed);
		await fireEvent.pointerUp(await screen.findByRole("option", { name: "Beta" }), {
			pointerType: "mouse",
		});
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Example" } });
		api.commands.saveClient.mockResolvedValue(saved());
		await fireEvent.click(save());
		expect(api.commands.saveClient).toHaveBeenCalledWith(
			null,
			{ name: "Example", identity: "beta" },
			null,
		);
	});

	// scenario: CLIENT-14
	it("puts the cursor in Name, for a new client and an existing one", async () => {
		await addClient();
		expect(document.activeElement).toBe(screen.getByLabelText("Name"));
		cleanup();
		await openExample();
		expect(document.activeElement).toBe(screen.getByLabelText("Name"));
	});
});

describe("Editing a client", () => {
	// scenario: CLIENT-07
	it("adds To addresses, and copies behind Add copy", async () => {
		await openExample();
		expect(screen.queryByLabelText("Cc")).toBeNull();
		const to = screen.getByLabelText("To");
		await fireEvent.input(to, { target: { value: "accounts@example.com" } });
		await fireEvent.keyDown(to, { key: "Enter" });
		await fireEvent.click(screen.getByRole("button", { name: "Add copy" }));
		const cc = screen.getByLabelText("Cc");
		await fireEvent.input(cc, { target: { value: "pm@example.com" } });
		await fireEvent.keyDown(cc, { key: "Enter" });
		api.commands.saveClient.mockResolvedValue(saved());
		await fireEvent.click(save());
		expect(api.commands.saveClient).toHaveBeenCalledWith(
			"example",
			{ name: "Example", contacts: { to: ["accounts@example.com"], cc: ["pm@example.com"] } },
			"r1",
		);
	});

	it("shows Cc and Bcc when the file has them", async () => {
		await openExample({ name: "Example", contacts: { to: ["a@x.com"], bcc: ["b@x.com"] } });
		expect(screen.getByLabelText("Bcc")).toBeTruthy();
		expect(screen.getByText("b@x.com")).toBeTruthy();
	});

	// scenario: INV-19
	it("says a client needs a prefix when the company numbers per client", async () => {
		api.commands.clientOptions.mockResolvedValue({
			companies: [company("acme", "Acme", { per_client: true })],
			default_company: "acme",
		});
		await openExample();
		expect(
			screen.getByText(
				"Off: Acme numbers invoices per client, so this client needs a prefix before an invoice can be sent.",
			),
		).toBeTruthy();
	});

	// scenario: CLIENT-08
	it("shows the defaults that empty settings use, and writes only what I fill in", async () => {
		await openExample();
		const section = screen.getByText("Invoice settings for this client").closest("details")!;
		expect(section.open).toBe(false);
		expect(screen.getByText("Empty: 21 days, your default.")).toBeTruthy();
		expect(screen.getByLabelText("Currency").textContent).toContain("Company default (EUR)");
		expect(screen.getByText("Off: numbered with Acme's other invoices.")).toBeTruthy();

		await fireEvent.input(screen.getByLabelText("Payment terms (days)"), {
			target: { value: "thirty" },
		});
		await fireEvent.click(save());
		expect(api.commands.saveClient).not.toHaveBeenCalled();
		expect(screen.getByText("Enter a whole number of days, up to 3650.")).toBeTruthy();

		await fireEvent.input(screen.getByLabelText("Payment terms (days)"), {
			target: { value: "30" },
		});
		await fireEvent.click(screen.getByLabelText("Their own invoice numbers"));
		await fireEvent.input(screen.getByLabelText("Prefix"), { target: { value: "EX" } });
		api.commands.saveClient.mockResolvedValue(saved());
		await fireEvent.click(save());
		expect(api.commands.saveClient).toHaveBeenCalledWith(
			"example",
			{
				name: "Example",
				numbering: { scope: "client", prefix: "EX" },
				terms: { type: "net", days: 30 },
			},
			"r1",
		);
	});

	it("opens the settings section when the client has settings of its own", async () => {
		await openExample({ name: "Example", terms: { type: "net", days: 30 } });
		const section = screen.getByText("Invoice settings for this client").closest("details")!;
		expect(section.open).toBe(true);
		expect((screen.getByLabelText("Payment terms (days)") as HTMLInputElement).value).toBe("30");
	});

	// scenario: CLIENT-09
	it("suggests ID labels for the client's country", async () => {
		await openExample({ name: "Example", country: "DE" });
		await fireEvent.click(screen.getByRole("button", { name: "Add ID" }));
		expect(screen.getByLabelText("ID label 1").textContent).toContain("VAT number");
	});

	// scenario: CLIENT-10
	it("sends back keys the form doesn't show", async () => {
		const client = { name: "Example", tax: "rs-services-abroad", pdf: { template: "default" } };
		await openExample(client);
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Example Ltd" } });
		api.commands.saveClient.mockResolvedValue(saved());
		await saveWhenReady(api.commands.saveClient);
		expect(api.commands.saveClient).toHaveBeenCalledWith(
			"example",
			{ ...client, name: "Example Ltd" },
			"r1",
		);
	});

	// scenario: TAX-09
	it("picks the client's own tax code, or back to automatic", async () => {
		api.commands.loadTax.mockResolvedValue({
			file: { codes: [{ id: "eu-reverse-charge", label: "EU reverse charge", category: "AE" }] },
			revision: "r",
		});
		await openExample();
		await fireEvent.click(screen.getByLabelText("Tax"));
		const option = await screen.findByRole("option", { name: "EU reverse charge" });
		await fireEvent.pointerUp(option, { pointerType: "mouse" });
		api.commands.saveClient.mockResolvedValue(saved());
		await fireEvent.click(save());
		expect(api.commands.saveClient.mock.calls[0][1].tax).toBe("eu-reverse-charge");
	});

	// scenario: LANG-07
	it("sets the client's language and formats, showing how they print", async () => {
		await openExample();
		await fireEvent.click(screen.getByLabelText("Language"));
		const option = await screen.findByRole("option", { name: "Serbian (Latin)" });
		await fireEvent.pointerUp(option, { pointerType: "mouse" });
		await fireEvent.input(screen.getByLabelText("Date format"), {
			target: { value: "DD.MM.YYYY." },
		});
		await fireEvent.input(screen.getByLabelText("Number format"), {
			target: { value: "1.234,56" },
		});
		// What Rust says they print as, under the fields.
		await screen.findByText(/Prints sr\|DD\.MM\.YYYY\./);
		await screen.findByText(/Prints 1\.234,56 EUR/);
		api.commands.saveClient.mockResolvedValue(saved());
		await saveWhenReady(api.commands.saveClient);
		const client = api.commands.saveClient.mock.calls[0][1];
		expect([client.language, client.date_format, client.number_format]).toEqual([
			"sr",
			"DD.MM.YYYY.",
			"1.234,56",
		]);
	});

	// scenario: LANG-07
	it("says when a number format can't be read", async () => {
		await openExample({ name: "Example", number_format: "12,34" });
		expect(await screen.findByText("Not a number format")).toBeTruthy();
	});

	// scenario: TAX-09
	it("opens the settings when the client has its own tax code", async () => {
		await openExample({ name: "Example", tax: "gone-code" });
		expect(screen.getByLabelText("Tax").textContent).toContain("gone-code (not found)");
	});

	// scenario: SERVICE-10
	it("shows the client's own prices", async () => {
		api.commands.clientPrices.mockResolvedValue([
			{
				service: "dev",
				service_name: "Software Development",
				unit: "week",
				rate: 25000,
				currency: "EUR",
			},
		]);
		await openExample();
		const section = await screen.findByRole("region", { name: "Their prices" });
		expect(section.textContent).toContain("Software Development");
		expect(section.textContent).toContain("250.00 EUR per week");
		expect(api.commands.clientPrices).toHaveBeenCalledWith("example");
	});

	// scenario: INV-02
	it("leaves an automatic block off their invoices", async () => {
		api.commands.blocksForClient.mockResolvedValue([
			{ slug: "eu-note", title: "Note for eu", auto: true, applies: true },
		]);
		await openExample({ name: "Example", country: "DE" });
		const group = await screen.findByRole("group", { name: "Automatic for them" });
		const box = within(group).getByLabelText("Note for eu");
		expect(box.getAttribute("aria-checked")).toBe("true");
		await fireEvent.click(box);
		api.commands.saveClient.mockResolvedValue(saved());
		await fireEvent.click(save());
		expect(api.commands.saveClient.mock.calls[0][1].exclude_blocks).toEqual(["eu-note"]);
		// Rust is asked with the form as typed.
		expect(api.commands.blocksForClient).toHaveBeenCalledWith(
			"example",
			expect.objectContaining({ country: "DE" }),
		);
	});

	// scenario: INV-07
	it("adds a block to their invoices, and shows one that's gone", async () => {
		api.commands.blocksForClient.mockResolvedValue([
			{ slug: "purpose", title: "Purpose code", auto: false, applies: false },
		]);
		await openExample({ name: "Example", blocks: ["gone"] });
		const list = await screen.findByRole("list", { name: "Also on their invoices" });
		expect(within(list).getByText("gone (not found)")).toBeTruthy();
		await fireEvent.click(await screen.findByLabelText("Add a block"));
		const option = await screen.findByRole("option", { name: "Purpose code" });
		await fireEvent.pointerUp(option, { pointerType: "mouse" });
		await fireEvent.click(screen.getByRole("button", { name: "Remove gone (not found)" }));
		api.commands.saveClient.mockResolvedValue(saved());
		await fireEvent.click(save());
		expect(api.commands.saveClient.mock.calls[0][1].blocks).toEqual(["purpose"]);
	});

	it("shows blocks left out that no longer apply, and takes them back", async () => {
		api.commands.blocksForClient.mockResolvedValue([]);
		await openExample({ name: "Example", blocks: ["x", "x"], exclude_blocks: ["old"] });
		const list = await screen.findByRole("list", { name: "Left out" });
		await fireEvent.click(within(list).getByRole("button", { name: "Put back old (not found)" }));
		api.commands.saveClient.mockResolvedValue(saved());
		await fireEvent.click(save());
		expect(api.commands.saveClient.mock.calls[0][1].exclude_blocks).toBeUndefined();
	});

	// scenario: CLIENT-11
	it("deletes after confirming and goes back to the list", async () => {
		await openExample();
		api.commands.deleteClient.mockResolvedValue({ result: "deleted" });
		api.commands.listClients.mockResolvedValue([]);
		await fireEvent.click(screen.getByRole("button", { name: "Delete client" }));
		await fireEvent.click(await screen.findByRole("button", { name: "Delete" }));
		expect(api.commands.deleteClient).toHaveBeenCalledWith("example");
		expect(await screen.findByText("No clients yet.")).toBeTruthy();
	});

	// scenario: CLIENT-12
	it("explains why a client with invoices can't be deleted", async () => {
		await openExample();
		api.commands.deleteClient.mockResolvedValue({
			result: "in_use",
			invoices: 2,
			others: ["schedules/weekly.toml"],
		});
		await fireEvent.click(screen.getByRole("button", { name: "Delete client" }));
		await fireEvent.click(await screen.findByRole("button", { name: "Delete" }));
		expect(await screen.findByText("2 invoices")).toBeTruthy();
		expect(screen.getByText("schedules/weekly.toml")).toBeTruthy();
		expect(screen.getByRole("heading", { name: "Example", level: 2 })).toBeTruthy();
	});

	// scenario: CLIENT-04
	it("keeps the file name when renamed", async () => {
		await openExample();
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Example Group" } });
		api.commands.saveClient.mockResolvedValue(saved());
		await fireEvent.click(save());
		expect(api.commands.saveClient.mock.calls[0][0]).toBe("example");
	});
});

describe("Leaving and outside changes", () => {
	const change = async (paths: string[]) => {
		api.changed?.(paths);
		await tick();
		await tick();
	};

	// scenario: CLIENT-14
	it("asks before leaving with unsaved changes, and ⌘S saves", async () => {
		const onnavigate = vi.fn();
		api.commands.listClients.mockResolvedValue([card("example", "Example")]);
		opened({ name: "Example" });
		render(Harness, { onnavigate });
		await fireEvent.click(await screen.findByRole("button", { name: "Edit Example" }));
		await screen.findByRole("heading", { name: "Example", level: 2 });
		expect(save().hasAttribute("disabled")).toBe(true);
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Example Ltd" } });
		expect(screen.getByRole("status", { name: "Unsaved changes" })).toBeTruthy();
		expect(api.commands.setUnsaved).toHaveBeenLastCalledWith(true);

		await fireEvent.click(screen.getByRole("button", { name: "Invoices" }));
		expect(await screen.findByText("Save changes to this client?")).toBeTruthy();
		await fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
		await tick();
		expect(onnavigate).not.toHaveBeenCalled();

		api.commands.saveClient.mockResolvedValue(saved());
		await fireEvent.keyDown(window, { key: "s", metaKey: true });
		expect(api.commands.saveClient).toHaveBeenCalledWith("example", { name: "Example Ltd" }, "r1");
	});

	// scenario: CLIENT-14
	it("reloads the list when a client file changes, and an untouched form takes new values", async () => {
		api.commands.listClients.mockResolvedValue([card("example", "Example")]);
		render(Harness);
		await screen.findByRole("button", { name: "Edit Example" });
		api.commands.listClients.mockResolvedValue([card("example", "Example Ltd")]);
		await change(["identities/acme/identity.toml"]);
		expect(api.commands.listClients).toHaveBeenCalledTimes(1);
		await change(["clients/example.toml"]);
		expect(await screen.findByRole("button", { name: "Edit Example Ltd" })).toBeTruthy();

		opened({ name: "Example Ltd", country: "GB" });
		await fireEvent.click(screen.getByRole("button", { name: "Edit Example Ltd" }));
		await screen.findByRole("heading", { name: "Example Ltd", level: 2 });
		opened({ name: "Example Ltd", country: "DE" }, { revision: "r2" });
		await change(["clients/example.toml"]);
		expect(screen.getByLabelText("Country").textContent).toContain("Germany");
		expect(screen.getByText("Updated from the file.")).toBeTruthy();
	});

	// scenario: CLIENT-14
	it("keeps my unsaved edits and asks when the file changes", async () => {
		await openExample();
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Mine" } });
		opened({ name: "Theirs" }, { revision: "r2" });
		await change(["clients/example.toml"]);
		const bar = screen.getByRole("alert");
		expect(bar.textContent).toContain("changed outside the app");
		expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("Mine");
		await fireEvent.click(within(bar).getByRole("button", { name: "Load the new version" }));
		await tick();
		expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("Theirs");
	});

	it("says so when the open client's file is gone", async () => {
		await openExample();
		api.commands.loadClient.mockRejectedValueOnce({ kind: "not_found", path: "x" });
		await change(["clients/example.toml"]);
		expect(screen.getByRole("alert").textContent).toContain("deleted or moved");
	});

	it("asks before overwriting a file that changed elsewhere", async () => {
		await openExample();
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Mine" } });
		api.commands.saveClient.mockResolvedValueOnce({ result: "changed_on_disk" });
		await fireEvent.click(save());
		api.commands.saveClient.mockResolvedValue(saved());
		await fireEvent.click(await screen.findByRole("button", { name: "Overwrite with mine" }));
		expect(api.commands.saveClient).toHaveBeenLastCalledWith("example", { name: "Mine" }, null);
	});

	it("counts an address typed without Enter as a change, and ⌘S adds it", async () => {
		await openExample();
		const to = screen.getByLabelText("To");
		to.focus();
		await fireEvent.input(to, { target: { value: "late@example.com" } });
		expect(screen.getByRole("status", { name: "Unsaved changes" })).toBeTruthy();
		expect(save().hasAttribute("disabled")).toBe(false);
		api.commands.saveClient.mockResolvedValue(saved());
		await fireEvent.keyDown(window, { key: "s", metaKey: true });
		expect(api.commands.saveClient).toHaveBeenCalledWith(
			"example",
			{ name: "Example", contacts: { to: ["late@example.com"] } },
			"r1",
		);
	});

	it("opens a file with the same tag twice", async () => {
		await openExample({ name: "Example", tags: ["eu", "eu"] });
		expect(screen.getAllByText("eu")).toHaveLength(2);
	});
});

describe("A client's statement", () => {
	async function statement(name: string) {
		render(Harness);
		const trigger = await screen.findByRole("button", { name: `More for ${name}` });
		await fireEvent.pointerDown(trigger, { button: 0, pointerType: "mouse" });
		await fireEvent.pointerUp(trigger, { button: 0, pointerType: "mouse" });
		await fireEvent.click(await screen.findByRole("menuitem", { name: "Statement PDF" }));
	}

	// scenario: PAY-16
	it("saves the statement into the folder I pick and says where", async () => {
		api.commands.listClients.mockResolvedValue([card("example", "Example Ltd")]);
		api.commands.statementCompanies.mockResolvedValue([{ identity: "acme", name: "ACME DOO" }]);
		api.pickFolder.mockResolvedValue("/Users/me/Statements");
		api.commands.saveStatement.mockResolvedValue(
			"/Users/me/Statements/statement example 2026-12-08.pdf",
		);
		await statement("Example Ltd");
		await waitFor(() =>
			expect(api.commands.saveStatement).toHaveBeenCalledWith(
				"example",
				"acme",
				"/Users/me/Statements",
			),
		);
		expect(
			await screen.findByText("Saved /Users/me/Statements/statement example 2026-12-08.pdf"),
		).toBeTruthy();
	});

	it("asks which company when the client owes to two", async () => {
		api.commands.listClients.mockResolvedValue([card("example", "Example Ltd")]);
		api.commands.statementCompanies.mockResolvedValue([
			{ identity: "acme", name: "ACME DOO" },
			{ identity: "beta", name: "BETA LLC" },
		]);
		api.pickFolder.mockResolvedValue("/tmp/out");
		api.commands.saveStatement.mockResolvedValue("/tmp/out/s.pdf");
		await statement("Example Ltd");
		const dialog = await screen.findByRole("dialog", { name: "Statement for Example Ltd" });
		await fireEvent.click(within(dialog).getByRole("button", { name: "From BETA LLC" }));
		await waitFor(() =>
			expect(api.commands.saveStatement).toHaveBeenCalledWith("example", "beta", "/tmp/out"),
		);
	});

	it("says when the client owes nothing, with no PDF", async () => {
		api.commands.listClients.mockResolvedValue([card("example", "Example Ltd")]);
		api.commands.statementCompanies.mockResolvedValue([]);
		await statement("Example Ltd");
		expect(
			await screen.findByText("Example Ltd owes nothing: there's no statement to make."),
		).toBeTruthy();
		expect(api.pickFolder).not.toHaveBeenCalled();
		expect(api.commands.saveStatement).not.toHaveBeenCalled();
	});
});
