import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	onVaultChanged: () => () => {},
	onQuitRequested: () => () => {},
	commands: {
		setUnsaved: vi.fn(async () => null),
		quit: vi.fn(async () => null),
		loadTax: vi.fn(async () => ({ file: {}, revision: "none" })),
		taxPresets: vi.fn(async () => ({ codes: [], threshold: null })),
		clientOptions: vi.fn(async () => ({ companies: [], default_company: null })),
		loadCountryGroups: vi.fn(async () => ({ groups: {}, revision: "r1" })),
		countryGroupPresets: vi.fn(async () => []),
		listBlocks: vi.fn(async () => []),
		blockPresets: vi.fn(async () => []),
		appearance: vi.fn(async () => "system"),
		setAppearance: vi.fn(async () => null),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import Harness from "./test/SettingsHarness.svelte";

afterEach(cleanup);
beforeEach(() => vi.clearAllMocks());

describe("Settings", () => {
	it("shows one tab at a time, the vault first", async () => {
		render(Harness);
		expect(screen.getByRole("tab", { name: "Vault" }).getAttribute("aria-selected")).toBe("true");
		expect(screen.getByRole("region", { name: "Vault" })).toBeTruthy();
		await fireEvent.click(screen.getByRole("tab", { name: "Invoice blocks" }));
		expect(await screen.findByRole("region", { name: "Invoice blocks" })).toBeTruthy();
		expect(screen.queryByRole("region", { name: "Vault" })).toBeNull();
		await fireEvent.keyDown(screen.getByRole("tab", { name: "Invoice blocks" }), {
			key: "ArrowLeft",
		});
		expect(await screen.findByRole("region", { name: "Country groups" })).toBeTruthy();
	});

	// scenario: APP-01
	it("sets the appearance for this computer at once, with no Save", async () => {
		render(Harness);
		await fireEvent.click(screen.getByRole("tab", { name: "Appearance" }));
		const select = await screen.findByLabelText("Theme");
		await vi.waitFor(() => expect(select.textContent).toContain("System"));
		await fireEvent.click(select);
		const option = await screen.findByRole("option", { name: "Dark" });
		await fireEvent.pointerUp(option, { pointerType: "mouse" });
		expect(api.commands.setAppearance).toHaveBeenCalledWith("dark");
		expect(screen.getByLabelText("Theme").textContent).toContain("Dark");
		// Just the choice: no note on where it's kept.
		expect(screen.queryByText(/Other computers/)).toBeNull();
	});

	it("asks before leaving a tab with unsaved changes", async () => {
		render(Harness);
		await fireEvent.click(screen.getByRole("tab", { name: "Country groups" }));
		await fireEvent.click(await screen.findByRole("button", { name: "Add group" }));
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "dach" } });
		await fireEvent.click(screen.getByRole("tab", { name: "Tax" }));
		expect(await screen.findByText("Save changes to this group?")).toBeTruthy();
		await fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
		expect(screen.getByRole("tab", { name: "Country groups" }).getAttribute("aria-selected")).toBe(
			"true",
		);
	});
});
