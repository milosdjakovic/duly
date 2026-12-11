import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	commands: {
		appStatus: vi.fn(),
		suggestedVaultPath: vi.fn(),
		vaultProblems: vi.fn(),
		// Settings shows the tax codes too.
		setUnsaved: vi.fn(async () => null),
		listInvoices: vi.fn(async () => []),
		// The first screen.
		dashboard: vi.fn(async () => ({
			year: 2026,
			to_bill: [],
			drafts: [],
			late: [],
			due_soon: [],
			vat_limits: [],
			conflicts: [],
			duplicate_numbers: [],
			unpaid: [],
			totals: [],
		})),
		loadTax: vi.fn(async () => ({ file: {}, revision: "none" })),
		taxPresets: vi.fn(async () => ({ codes: [], threshold: null })),
		clientOptions: vi.fn(async () => ({ companies: [], default_company: null })),
		restoreBackup: vi.fn(async () => ({ result: "ready" })),
	},
	pickBackup: vi.fn(async () => "/Users/me/backup.zip"),
	pickFolder: vi.fn(async () => "/Users/me/Restored"),
	// The watcher's listeners, so a test can deliver events.
	listeners: [] as ((paths: string[]) => void)[],
	changed: (paths: string[]) => api.listeners.forEach((fn) => fn(paths)),
	reach: null as ((reachable: boolean) => void) | null,
	onVaultChanged: (fn: (paths: string[]) => void) => (api.listeners.push(fn), () => {}),
	onVaultReachable: (fn: (r: boolean) => void) => ((api.reach = fn), () => {}),
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import Page from "./+page.svelte";

const vault = { name: "Invoices", path: "/Users/me/Documents/Duly", problems: [] };

afterEach(cleanup);
beforeEach(() => {
	vi.clearAllMocks();
	api.listeners.length = 0;
});

describe("start screen", () => {
	// scenario: SETUP-01
	it("shows the welcome screen when no vault is open", async () => {
		api.commands.appStatus.mockResolvedValue({
			vault: null,
			notice: null,
			recent: [],
			warning: null,
		});
		render(Page);
		expect(await screen.findByRole("heading", { name: "Welcome" })).toBeTruthy();
	});

	// scenario: SETUP-05
	it("goes straight to the open vault, and switching shows the welcome screen with a way back", async () => {
		api.commands.appStatus.mockResolvedValue({ vault, notice: null, recent: [], warning: null });
		render(Page);
		expect(await screen.findByRole("heading", { name: "Overview", level: 1 })).toBeTruthy();
		expect(screen.queryByRole("heading", { name: "Welcome" })).toBeNull();
		await fireEvent.click(screen.getByRole("button", { name: "Settings" }));
		await fireEvent.click(screen.getByRole("button", { name: "Switch vault" }));
		expect(screen.getByRole("heading", { name: "Welcome" })).toBeTruthy();
		await fireEvent.click(screen.getByRole("button", { name: "Back" }));
		expect(screen.getByRole("region", { name: "Vault" })).toBeTruthy();
	});

	// scenario: NAV-13
	it("starts the history afresh when another vault opens in place", async () => {
		api.commands.appStatus.mockResolvedValue({ vault, notice: null, recent: [], warning: null });
		render(Page);
		await screen.findByRole("heading", { name: "Overview", level: 1 });
		await fireEvent.click(screen.getByRole("button", { name: "Settings" }));
		await fireEvent.click(await screen.findByRole("tab", { name: "Export" }));
		const back = () => screen.getByRole("button", { name: "Back" }) as HTMLButtonElement;
		expect(back().disabled).toBe(false);
		const other = { name: "Restored", path: "/Users/me/Restored", problems: [] };
		api.commands.appStatus.mockResolvedValue({ vault: other, notice: null, recent: [], warning: null });
		await fireEvent.click(screen.getByRole("button", { name: "Restore a backup" }));
		await vi.waitFor(() => expect(api.commands.appStatus).toHaveBeenCalledTimes(2));
		expect(await screen.findByRole("heading", { name: "Overview", level: 1 })).toBeTruthy();
		// Nothing to go back to: the places were in the other vault.
		await vi.waitFor(() => expect(back().disabled).toBe(true));
	});

	it("shows a warning about the app settings with a vault open too", async () => {
		api.commands.appStatus.mockResolvedValue({
			vault,
			notice: null,
			recent: [],
			warning: "Settings weren't saved.",
		});
		render(Page);
		expect(await screen.findByText("Settings weren't saved.")).toBeTruthy();
	});
});

describe("watching the vault", () => {
	const tick = () => new Promise((r) => setTimeout(r, 0));
	const ready = async () => {
		api.commands.appStatus.mockResolvedValue({ vault, notice: null, recent: [], warning: null });
		render(Page);
		await screen.findByRole("heading", { name: "Overview", level: 1 });
	};

	// scenario: VAULT-16
	it("shows a bar while the vault folder can't be reached", async () => {
		await ready();
		api.reach?.(false);
		await tick();
		expect(screen.getByRole("alert").textContent).toContain("can't be reached");
		api.reach?.(true);
		await tick();
		expect(screen.queryByRole("alert")).toBeNull();
	});

	// scenario: VAULT-18
	it("looks at broken files again when files change", async () => {
		await ready();
		api.commands.vaultProblems.mockResolvedValue([
			{ path: "clients/acme.toml", message: "expected a value" },
		]);
		api.changed(["clients/acme.toml"]);
		await tick();
		expect(await screen.findByText(/clients\/acme.toml/)).toBeTruthy();
		api.commands.vaultProblems.mockResolvedValue([]);
		// The folder holding it moved away: a folder path, not a .toml one.
		api.changed(["clients"]);
		await tick();
		expect(screen.queryByText(/clients\/acme.toml/)).toBeNull();
	});
});
