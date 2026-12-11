import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	commands: {
		revealVault: vi.fn(),
		restoreAgentGuide: vi.fn(),
		vaultHistory: vi.fn().mockResolvedValue({ on: false, entries: [], remote: null, push_after: false, git: true, pushed: null }),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import VaultSettings from "./VaultSettings.svelte";

const vault = { name: "Invoices", path: "/Users/me/Documents/Duly", problems: [] };

afterEach(cleanup);
beforeEach(() => vi.clearAllMocks());

describe("VaultSettings", () => {
	// scenario: SETUP-13
	it("shows the vault and switches, reveals and restores the guide", async () => {
		api.commands.revealVault.mockResolvedValue(null);
		api.commands.restoreAgentGuide.mockResolvedValue(null);
		const onswitch = vi.fn();
		render(VaultSettings, { props: { vault, onswitch } });
		expect(screen.getByText("Invoices")).toBeTruthy();
		expect(screen.getByText("/Users/me/Documents/Duly")).toBeTruthy();
		await fireEvent.click(screen.getByRole("button", { name: /^Show in / }));
		expect(api.commands.revealVault).toHaveBeenCalledOnce();
		await fireEvent.click(screen.getByRole("button", { name: "Switch vault" }));
		expect(onswitch).toHaveBeenCalledOnce();
	});

	// scenario: SETUP-11
	it("restores the agent guide on request", async () => {
		api.commands.restoreAgentGuide.mockResolvedValue(null);
		render(VaultSettings, { props: { vault, onswitch: vi.fn() } });
		await fireEvent.click(screen.getByRole("button", { name: "Restore agent guide" }));
		expect(api.commands.restoreAgentGuide).toHaveBeenCalledOnce();
		await screen.findByText("AGENTS.md and CLAUDE.md are in the vault again.");
	});
});
