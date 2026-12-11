import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Status } from "$lib/api";

const api = vi.hoisted(() => ({
	commands: {
		createVault: vi.fn(),
		openVault: vi.fn(),
		repairVault: vi.fn(),
		forgetVault: vi.fn(),
		suggestedVaultPath: vi.fn(),
	},
	pickFolder: vi.fn(),
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import Welcome from "./Welcome.svelte";

const empty: Status = { vault: null, notice: null, recent: [], warning: null };
const ready = { result: "ready", name: "Invoices", problems: [] };
const refused = (state: object) => ({ result: "refused", state });

function show(status: Status = empty) {
	const onopened = vi.fn();
	const onchange = vi.fn();
	render(Welcome, { props: { status, onopened, onchange } });
	return { onopened, onchange };
}

const button = (name: string | RegExp) => screen.getByRole("button", { name });

afterEach(cleanup);

beforeEach(() => {
	vi.clearAllMocks();
	api.commands.suggestedVaultPath.mockResolvedValue("/Users/me/Documents/Duly");
});

describe("Welcome", () => {
	// scenario: SETUP-01
	it("offers create and open, with no recent vaults at first", () => {
		show();
		expect(button("Create a new vault")).toBeTruthy();
		expect(button("Open an existing vault")).toBeTruthy();
		expect(screen.queryByRole("list", { name: "Recent vaults" })).toBeNull();
	});

	// scenario: SETUP-02
	it("creates a vault with the suggested name and location", async () => {
		api.commands.createVault.mockResolvedValue(ready);
		const { onopened } = show();
		await fireEvent.click(button("Create a new vault"));
		expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("Invoices");
		await waitFor(() =>
			expect((screen.getByLabelText("Location") as HTMLInputElement).value).toBe(
				"/Users/me/Documents/Duly",
			),
		);
		await fireEvent.click(button("Create vault"));
		expect(api.commands.createVault).toHaveBeenCalledWith(
			"/Users/me/Documents/Duly",
			"Invoices",
			false,
			null,
		);
		await waitFor(() => expect(onopened).toHaveBeenCalledOnce());
	});

	// scenario: SETUP-03
	it("offers to open a vault that is already where I create one", async () => {
		api.commands.createVault.mockResolvedValue(refused({ state: "vault", name: "Old" }));
		api.commands.openVault.mockResolvedValue(ready);
		const { onopened } = show();
		await fireEvent.click(button("Create a new vault"));
		await waitFor(() =>
			expect((screen.getByLabelText("Location") as HTMLInputElement).value).not.toBe(""),
		);
		await fireEvent.click(button("Create vault"));
		await screen.findByText(/already a vault here: Old/);
		await fireEvent.click(button("Open it"));
		expect(api.commands.openVault).toHaveBeenCalledWith("/Users/me/Documents/Duly", null);
		await waitFor(() => expect(onopened).toHaveBeenCalledOnce());
	});

	// scenario: SETUP-04
	it("asks before creating a vault among other files", async () => {
		api.commands.createVault
			.mockResolvedValueOnce(refused({ state: "not_a_vault", items: 4 }))
			.mockResolvedValueOnce(ready);
		show();
		await fireEvent.click(button("Create a new vault"));
		await waitFor(() =>
			expect((screen.getByLabelText("Location") as HTMLInputElement).value).not.toBe(""),
		);
		await fireEvent.click(button("Create vault"));
		await screen.findByText("Create the vault inside this folder?");
		expect(api.commands.createVault).toHaveBeenCalledTimes(1);
		await fireEvent.click(button("Create here"));
		expect(api.commands.createVault).toHaveBeenLastCalledWith(
			"/Users/me/Documents/Duly",
			"Invoices",
			true,
			null,
		);
	});

	// scenario: SETUP-06
	it("explains a missing last vault and helps find it", async () => {
		api.commands.openVault.mockResolvedValue(ready);
		api.pickFolder.mockResolvedValue("/Volumes/USB/Invoices");
		const { onopened } = show({
			...empty,
			notice: { path: "/Volumes/USB/Old", name: "Invoices", state: { state: "missing" } },
			recent: [{ path: "/Volumes/USB/Old", name: "Invoices", last_opened: "t", missing: true }],
		});
		expect(screen.getByText("Couldn't open Invoices")).toBeTruthy();
		expect(screen.getAllByText("/Volumes/USB/Old").length).toBeGreaterThan(0);
		expect(screen.getByText("Missing")).toBeTruthy();
		expect(button("Try again")).toBeTruthy();
		expect(button("Open another")).toBeTruthy();
		await fireEvent.click(button("Locate"));
		await waitFor(() =>
			expect(api.commands.openVault).toHaveBeenCalledWith(
				"/Volumes/USB/Invoices",
				"/Volumes/USB/Old",
			),
		);
		await waitFor(() => expect(onopened).toHaveBeenCalledOnce());
	});

	// scenario: SETUP-07
	it("offers to make a plain folder a vault", async () => {
		api.pickFolder.mockResolvedValue("/Users/me/Drive/Old Invoices");
		api.commands.openVault.mockResolvedValue(refused({ state: "not_a_vault", items: 7 }));
		api.commands.createVault.mockResolvedValue(ready);
		show();
		await fireEvent.click(button("Open an existing vault"));
		await screen.findByText("This folder isn't a vault yet.");
		await fireEvent.click(button("Make it a vault"));
		expect(api.commands.createVault).toHaveBeenCalledWith(
			"/Users/me/Drive/Old Invoices",
			"Old Invoices",
			true,
			null,
		);
	});

	// scenario: SETUP-08
	it("shows what a damaged vault holds and repairs it", async () => {
		api.pickFolder.mockResolvedValue("/v");
		api.commands.openVault.mockResolvedValue(
			refused({
				state: "damaged",
				found: { identities: 1, clients: 3, invoices: 12, schedules: 0 },
				problem: "vault.toml can't be read: string values must be quoted",
				line: 2,
			}),
		);
		api.commands.repairVault.mockResolvedValue(ready);
		const { onopened } = show();
		await fireEvent.click(button("Open an existing vault"));
		await screen.findByText("12 invoices, 3 clients, 1 identity");
		expect(screen.getByText(/string values must be quoted \(line 2\)/)).toBeTruthy();
		await fireEvent.click(button("Repair"));
		expect(api.commands.repairVault).toHaveBeenCalledWith("/v", null);
		await waitFor(() => expect(onopened).toHaveBeenCalledOnce());
	});

	// scenario: SETUP-09
	it("doesn't offer to change a vault from a newer version", async () => {
		api.pickFolder.mockResolvedValue("/v");
		api.commands.openVault.mockResolvedValue(refused({ state: "too_new", found: 3, supported: 1 }));
		show();
		await fireEvent.click(button("Open an existing vault"));
		await screen.findByText(/newer version of the app/);
		expect(screen.queryByRole("button", { name: /Repair|Make it a vault|Create here/ })).toBeNull();
	});

	// scenario: SETUP-12
	it("lists recent vaults and removes one from the list only", async () => {
		const recent = [
			{ path: "/b", name: "Beta", last_opened: "t2", missing: false },
			{ path: "/a", name: "Alpha", last_opened: "t1", missing: false },
		];
		const after = { ...empty, recent: [recent[1]] };
		api.commands.forgetVault.mockResolvedValue(after);
		api.commands.openVault.mockResolvedValue(ready);
		const { onchange, onopened } = show({ ...empty, recent });
		const list = screen.getByRole("list", { name: "Recent vaults" });
		expect(
			[...list.querySelectorAll("li")].map((li) => li.querySelector("strong")?.textContent),
		).toEqual(["Beta", "Alpha"]);
		await fireEvent.click(button("Remove Beta from the list"));
		expect(api.commands.forgetVault).toHaveBeenCalledWith("/b");
		await waitFor(() => expect(onchange).toHaveBeenCalledWith(after));
		await fireEvent.click(button("Open Alpha"));
		expect(api.commands.openVault).toHaveBeenCalledWith("/a", null);
		await waitFor(() => expect(onopened).toHaveBeenCalledOnce());
	});

	// scenario: SETUP-06
	it("repairs a located vault in place of its old recent entry", async () => {
		api.pickFolder.mockResolvedValue("/new");
		api.commands.openVault.mockResolvedValue(
			refused({
				state: "damaged",
				found: { identities: 0, clients: 1, invoices: 0, schedules: 0 },
				problem: "vault.toml is missing",
				line: null,
			}),
		);
		api.commands.repairVault.mockResolvedValue(ready);
		show({ ...empty, notice: { path: "/old", name: "Invoices", state: { state: "missing" } } });
		await fireEvent.click(button("Locate"));
		await fireEvent.click(await screen.findByRole("button", { name: "Repair" }));
		expect(api.commands.repairVault).toHaveBeenCalledWith("/new", "/old");
	});

	// scenario: SETUP-08
	it("offers Repair right in the start notice for a damaged last vault", async () => {
		api.commands.repairVault.mockResolvedValue(ready);
		const { onopened } = show({
			...empty,
			notice: {
				path: "/v",
				name: "Invoices",
				state: {
					state: "damaged",
					found: { identities: 0, clients: 2, invoices: 0, schedules: 0 },
					problem: "vault.toml is missing",
					line: null,
				},
			},
		});
		await fireEvent.click(button("Repair"));
		expect(api.commands.repairVault).toHaveBeenCalledWith("/v", null);
		await waitFor(() => expect(onopened).toHaveBeenCalledOnce());
	});
});
