import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import NavShell from "../test/NavShell.svelte";

const api = vi.hoisted(() => ({
	commands: {
		listClients: vi.fn(),
		listInvoices: vi.fn(),
		listServices: vi.fn(),
		listCompanies: vi.fn(),
		listSchedules: vi.fn(),
	},
	// The menu bar's picks: the test plays the menu by calling the listener.
	menu: { pick: (() => {}) as (action: string) => void },
	onMenuPicked: vi.fn(),
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

beforeEach(() => {
	localStorage.clear();
	api.onMenuPicked.mockImplementation((fn: (action: string) => void) => {
		api.menu.pick = fn;
		return () => {};
	});
	api.commands.listClients.mockResolvedValue([
		{
			slug: "example-ltd",
			name: "Example Ltd",
			country: "GB",
			currency: "GBP",
			tags: ["retainer"],
			problem: null,
		},
		{
			slug: "sample-gmbh",
			name: "Sample GmbH",
			country: "DE",
			currency: "EUR",
			tags: [],
			problem: null,
		},
	]);
	api.commands.listInvoices.mockResolvedValue([
		{
			path: "invoices/2026/2026-001.toml",
			number: "2026-001",
			status: "sent",
			client_name: "Example Ltd",
		},
	]);
	api.commands.listServices.mockResolvedValue({
		cards: [
			{
				slug: "development",
				name: "Software development",
				unit: "hour",
				rate: 100,
				currency: "GBP",
				client_prices: 0,
			},
		],
		revision: "r1",
	});
	api.commands.listCompanies.mockResolvedValue([]);
	api.commands.listSchedules.mockResolvedValue([]);
});
afterEach(cleanup);

const key = (k: string) => fireEvent.keyDown(window, { key: k, metaKey: true });
const field = () => screen.getByRole("combobox");
const type = (text: string) => fireEvent.input(field(), { target: { value: text } });
const options = () =>
	screen.queryAllByRole("option").map((o) => o.textContent?.replace(/\s+/g, " ").trim());
const enter = () => fireEvent.keyDown(field(), { key: "Enter" });
const gone = () => waitFor(() => expect(screen.queryByRole("combobox")).toBeNull());

describe("Command palette", () => {
	// scenario: NAV-05
	it("⌘K finds a record by part of its name with its section, opens it, and Back returns", async () => {
		render(NavShell);
		await key("k");
		expect(screen.getByRole("combobox", { name: "Go to or do" })).toBeTruthy();
		await type("exam");
		await waitFor(() => expect(options()[0]).toBe("Example Ltd"));
		expect(options()).toContain("2026-001 Example Ltd");
		await enter();
		await gone();
		expect(await screen.findByText("Showing example-ltd")).toBeTruthy();
		await key("[");
		expect(await screen.findByText("Showing the overview list")).toBeTruthy();
	});

	// scenario: NAV-05
	it("finds sections and Settings tabs, and the Search button opens it too", async () => {
		render(NavShell);
		await fireEvent.click(screen.getByRole("button", { name: /^Search/ }));
		await type("tax");
		await waitFor(() => expect(options()[0]).toBe("Tax Settings"));
		await type("servi");
		await waitFor(() => expect(options()).toContain("Services ⌘5"));
		await enter();
		await gone();
		expect(await screen.findByText("Showing the services list")).toBeTruthy();
	});

	// scenario: NAV-21
	it("drops over the content on a spring, lifted, and leaves the bar as it is", async () => {
		render(NavShell);
		const lead = () => document.querySelector('[aria-label="Collapse sidebar"]')!.parentElement!;
		const mover = () => document.querySelector("[data-palette]")!.parentElement!;
		expect(mover().className).not.toContain("translate-y-(--drop)");
		await key("k");
		// The bar stays: seen and usable.
		expect(lead().className.split(" ")).not.toContain("opacity-0");
		expect(lead().hasAttribute("inert")).toBe(false);
		// The palette moves down, on the springy curve, and casts the wider shadow.
		expect(mover().className).toContain("translate-y-(--drop)");
		expect(mover().className).toContain("ease-spring");
		// Centred by layout, never by a moving sideways shift: only the drop animates, so it goes
		// straight down and up, centred all the way (a -50% shift follows the width late).
		expect(mover().className).not.toMatch(/translate-x/);
		expect(mover().className).toContain("justify-center");
		expect(mover().className).toContain("duration-380");
		const field = screen.getByRole("combobox").closest(".tab")!;
		expect(field.className).toContain("[--lift:var(--palette-shadow)]");
		const results = screen.getByRole("listbox").closest(".glass")!;
		expect(results.className).toContain("[--glass-lift:var(--palette-shadow)]");
		await fireEvent.keyDown(screen.getByRole("combobox"), { key: "Escape" });
		// Going back up as soon as it starts closing.
		expect(mover().className).not.toContain("translate-y-(--drop)");
	});

	// scenario: NAV-14
	it("is empty again after closing, however it's opened next", async () => {
		render(NavShell);
		await key("k");
		await type("exam");
		await fireEvent.keyDown(screen.getByRole("combobox"), { key: "Escape" });
		await gone();
		await fireEvent.click(screen.getByRole("button", { name: /^Search/ }));
		expect((screen.getByRole("combobox") as HTMLInputElement).value).toBe("");
	});

	// scenario: NAV-06
	it("says how to reach the commands in parentheses", async () => {
		render(NavShell);
		await key("k");
		expect(screen.getByRole("combobox").getAttribute("placeholder")).toBe("Search (type > for commands)");
	});

	// scenario: NAV-06
	it("> lists only actions, with their shortcuts, and runs the one picked", async () => {
		render(NavShell);
		await key("k");
		await type(">");
		await waitFor(() => expect(options()).toContain("New invoice ⌘N"));
		expect(options()).toContain("Collapse sidebar ⌃⌘S");
		expect(options().some((o) => o?.includes("Example Ltd"))).toBe(false);
		expect(options()).not.toContain("Clients ⌘4");
		await type(">exam");
		await waitFor(() => expect(screen.getByText("Nothing matches “exam”.")).toBeTruthy());
		await type("> add cl");
		await waitFor(() => expect(options()[0]).toBe("New client"));
		await enter();
		await gone();
		expect(await screen.findByText("Showing +new")).toBeTruthy();
	});

	// scenario: NAV-07
	// scenario: CLIENT-05
	it("⌘O lists only records and finds a client by tag or country", async () => {
		render(NavShell);
		await key("o");
		expect(screen.getByRole("combobox", { name: "Open a record" })).toBeTruthy();
		await type("retainer");
		await waitFor(() => expect(options()).toEqual(["Example Ltd"]));
		await type("germany");
		await waitFor(() => expect(options()).toEqual(["Sample GmbH"]));
		await type("collapse");
		await waitFor(() => expect(screen.getByText("Nothing matches “collapse”.")).toBeTruthy());
	});

	// scenario: NAV-08
	it("with nothing typed, lists recent places newest first, then places, then actions", async () => {
		render(NavShell);
		await fireEvent.click(screen.getByRole("button", { name: "Clients" }));
		await fireEvent.click(await screen.findByRole("button", { name: "Open example" }));
		await fireEvent.click(screen.getByRole("button", { name: "Services" }));
		await screen.findByText("Showing the services list");
		await key("k");
		const dialog = document.querySelector<HTMLElement>("[data-palette]")!;
		const headings = [...dialog.querySelectorAll<HTMLElement>("[data-command-group-heading]")];
		expect(headings.map((h) => h.textContent)).toEqual(["Recent", "Go to", "Actions"]);
		const group = headings[0].closest<HTMLElement>("[data-command-group]")!;
		const recent = within(group)
			.getAllByRole("option")
			.map((o) => o.textContent?.replace(/\s+/g, " ").trim());
		expect(recent).toEqual(["Record example Client", "clients", "overview"]);
		// Settings tabs wait until something is typed.
		expect(within(dialog).queryByRole("option", { name: /^Tax/ })).toBeNull();
		expect(within(dialog).getByRole("option", { name: /^Settings/ })).toBeTruthy();
	});

	// scenario: NAV-09
	it("asks the leave guard first and stays when told to", async () => {
		const guard = vi.fn().mockResolvedValue(false);
		render(NavShell, { props: { guard } });
		await key("k");
		await type("sample");
		await waitFor(() => expect(options()[0]).toBe("Sample GmbH"));
		await enter();
		await gone();
		await waitFor(() => expect(guard).toHaveBeenCalled());
		expect(screen.getByText("Showing the overview list")).toBeTruthy();
	});

	it("keeps the highlighted row when a slow list arrives after I moved it", async () => {
		let release: (cards: unknown) => void = () => {};
		api.commands.listClients.mockReturnValue(new Promise((r) => (release = r)));
		api.commands.listInvoices.mockResolvedValue([
			{ path: "a.toml", number: "2026-001", status: "sent", client_name: "Example Ltd" },
			{ path: "b.toml", number: "2026-002", status: "sent", client_name: "Example Ltd" },
		]);
		render(NavShell);
		await key("k");
		await type("2026-00");
		await waitFor(() => expect(options()).toHaveLength(2));
		await fireEvent.keyDown(field(), { key: "ArrowDown" });
		const lit = () =>
			screen.getAllByRole("option").find((o) => o.getAttribute("aria-selected") === "true");
		expect(lit()?.textContent).toContain("2026-002");
		release([
			{ slug: "zeta", name: "Zeta", country: null, currency: null, tags: [], problem: null },
		]);
		await new Promise((r) => setTimeout(r, 0));
		expect(lit()?.textContent).toContain("2026-002");
		await type("2026-001");
		await waitFor(() => expect(lit()?.textContent).toContain("2026-001"));
	});

	it("forgets records it can no longer read, e.g. another vault's schedules", async () => {
		api.commands.listSchedules.mockResolvedValue([
			{ slug: "old", name: "Old retainer", client_name: "Example Ltd", cadence: "weekly" },
		]);
		render(NavShell);
		await key("k");
		await type("old ret");
		await waitFor(() => expect(options()).toEqual(["Old retainer"]));
		await key("k");
		await gone();
		api.commands.listSchedules.mockRejectedValue(new Error("not a vault"));
		await key("k");
		await type("old ret");
		await waitFor(() => expect(screen.getByText("Nothing matches “old ret”.")).toBeTruthy());
	});

	// scenario: NAV-10
	it("the menu bar's File ▸ New and Import run the palette's actions, guard first", async () => {
		const guard = vi.fn().mockResolvedValue(true);
		render(NavShell, { props: { guard } });
		await waitFor(() => expect(api.onMenuPicked).toHaveBeenCalled());
		const current = () => document.querySelector("nav [aria-current=page]")?.textContent?.trim();
		api.menu.pick("new-client");
		expect(await screen.findByText("Showing +new")).toBeTruthy();
		expect(current()).toBe("Clients");
		expect(guard).toHaveBeenCalled();
		api.menu.pick("new-company");
		await waitFor(() => expect(current()).toBe("Companies"));
		expect(await screen.findByText("Showing +new")).toBeTruthy();
		// The palette shows the menu's shortcut on New invoice.
		await key("k");
		await type(">new inv");
		await waitFor(() =>
			expect(screen.getByRole("option", { name: /New invoice/ }).textContent).toContain("⌘N"),
		);
	});

	// scenario: NAV-12
	it("finds invoices by month, status and amount, with names too", async () => {
		const inv = (number: string, issue_date: string, status: string, total: number, owed: number) => ({
			path: `invoices/${number}.toml`,
			number,
			status,
			client_name: number.startsWith("S") ? "Sample GmbH" : "Example Ltd",
			issue_date,
			total,
			owed,
			overdue: false,
		});
		api.commands.listInvoices.mockResolvedValue([
			inv("E-1", "2026-02-03", "sent", 25000, 25000),
			inv("E-2", "2026-03-03", "paid", 10000, 0),
			inv("S-1", "2026-02-20", "paid", 25000, 0),
		]);
		render(NavShell);
		await key("o");
		const found = async (q: string) => {
			await type(q);
			await new Promise((r) => setTimeout(r, 0));
			return options();
		};
		await waitFor(async () => expect(await found("2026-02")).toEqual(["E-1 Example Ltd", "S-1 Sample GmbH"]));
		expect(await found("unpaid")).toEqual(["E-1 Example Ltd"]);
		expect(await found("250")).toEqual(["E-1 Example Ltd", "S-1 Sample GmbH"]);
		expect(await found("sample feb")).toEqual(["S-1 Sample GmbH"]);
		expect(await found("example march paid")).toEqual(["E-2 Example Ltd"]);
	});

	it("finds a credit note by those words and the invoice it corrects", async () => {
		api.commands.listInvoices.mockResolvedValue([
			{ path: "i/c.toml", number: "CN-1", status: "sent", client_name: "Example Ltd", kind: "credit_note", credits: "E-1" },
			{ path: "i/e.toml", number: "E-1", status: "paid", client_name: "Example Ltd" },
		]);
		render(NavShell);
		await key("o");
		await type("credit e-1");
		await waitFor(() => expect(options()).toEqual(["CN-1 Example Ltd"]));
	});

	it("Esc or ⌘K closes it and leaves nothing focused, not the Search button", async () => {
		render(NavShell);
		const nothing = () => expect(document.activeElement).toBe(document.body);
		// Opened by a click on Search, closed with Esc.
		await fireEvent.click(screen.getByRole("button", { name: /^Search/ }));
		await waitFor(() => expect(document.activeElement).toBe(field()));
		await fireEvent.keyDown(field(), { key: "Escape" });
		await gone();
		await new Promise((r) => setTimeout(r, 0));
		nothing();
		// Opened and closed with ⌘K.
		await key("k");
		await waitFor(() => expect(document.activeElement).toBe(field()));
		await key("k");
		await gone();
		await new Promise((r) => setTimeout(r, 0));
		nothing();
	});

	it("gives the focus back to what had it before, outside the palette", async () => {
		const before = document.createElement("button");
		document.body.append(before);
		render(NavShell);
		before.focus();
		await key("k");
		await waitFor(() => expect(document.activeElement).toBe(field()));
		await fireEvent.keyDown(field(), { key: "Escape" });
		await gone();
		await waitFor(() => expect(document.activeElement).toBe(before));
		before.focus();
		await key("k");
		await waitFor(() => expect(document.activeElement).toBe(field()));
		await key("k");
		await gone();
		await waitFor(() => expect(document.activeElement).toBe(before));
		before.remove();
	});

	// scenario: NAV-09
	it("opens what I picked once the guard lets me leave", async () => {
		const guard = vi.fn().mockResolvedValue(true);
		render(NavShell, { props: { guard } });
		await key("k");
		await type("sample");
		await waitFor(() => expect(options()[0]).toBe("Sample GmbH"));
		await enter();
		expect(await screen.findByText("Showing sample-gmbh")).toBeTruthy();
		expect(guard).toHaveBeenCalled();
	});

	it("⌘K again closes it; it doesn't open over another dialog", async () => {
		render(NavShell);
		await key("k");
		await key("k");
		await gone();
		const other = document.createElement("div");
		other.setAttribute("role", "alertdialog");
		document.body.append(other);
		await key("k");
		expect(screen.queryByRole("combobox")).toBeNull();
		other.remove();
		// Nor over an open menu.
		const menu = document.createElement("div");
		menu.setAttribute("role", "menu");
		document.body.append(menu);
		await key("k");
		expect(screen.queryByRole("combobox")).toBeNull();
		menu.remove();
	});
});
