import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { HistoryView } from "$lib/api";

const api = vi.hoisted(() => ({
	commands: {
		vaultHistory: vi.fn(),
		setVaultHistory: vi.fn(),
		setHistoryRemote: vi.fn(),
		pushHistory: vi.fn(),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import HistorySettings from "./HistorySettings.svelte";

const tick = () => new Promise((r) => setTimeout(r, 0));

function view(over: Partial<HistoryView> = {}): HistoryView {
	return { on: false, entries: [], remote: null, push_after: false, git: true, pushed: null, ...over };
}

const kept = view({
	on: true,
	entries: [
		{ id: "b2", at: "2026-12-09T10:05:00+01:00", message: "Client example-tech changed", files: [] },
		{ id: "a1", at: "2026-12-09T10:00:00+01:00", message: "History started", files: [] },
	],
});

afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

describe("History", () => {
	// scenario: HIST-01
	it("is off until I keep it, then lists the changes, latest first", async () => {
		api.commands.vaultHistory.mockResolvedValue(view());
		api.commands.setVaultHistory.mockResolvedValue(kept);
		render(HistorySettings);
		await tick();
		await fireEvent.click(screen.getByRole("button", { name: "Keep history" }));
		await tick();
		expect(api.commands.setVaultHistory).toHaveBeenCalledWith(true, false);
		const items = screen.getByRole("list", { name: "Recent changes" }).querySelectorAll("li");
		expect(items[0].textContent).toContain("2026-12-09 10:05");
		expect(items[0].textContent).toContain("Client example-tech changed");
		expect(items[1].textContent).toContain("History started");
	});

	// scenario: HIST-05
	it("pushes only once a repository is named, and says how it went", async () => {
		api.commands.vaultHistory.mockResolvedValue(kept);
		render(HistorySettings);
		await tick();
		expect(screen.getByRole("button", { name: "Push now" }).hasAttribute("disabled")).toBe(true);
		expect(screen.getByLabelText("Push after each change").hasAttribute("disabled")).toBe(true);
		api.commands.setHistoryRemote.mockResolvedValue({ ...kept, remote: "git@example.com:me/inv.git" });
		await fireEvent.input(screen.getByLabelText("Push to"), { target: { value: "git@example.com:me/inv.git" } });
		await fireEvent.click(screen.getByRole("button", { name: "Save repository" }));
		await tick();
		expect(api.commands.setHistoryRemote).toHaveBeenCalledWith("git@example.com:me/inv.git", false);
		expect(screen.getByRole("button", { name: "Push now" }).hasAttribute("disabled")).toBe(false);
		api.commands.pushHistory.mockResolvedValue({
			...kept,
			remote: "git@example.com:me/inv.git",
			pushed: "The last push failed: Permission denied",
		});
		await fireEvent.click(screen.getByRole("button", { name: "Push now" }));
		await tick();
		expect(screen.getByRole("status").textContent).toContain("Permission denied");
	});

	it("can't push without git", async () => {
		api.commands.vaultHistory.mockResolvedValue({ ...kept, remote: "x", git: false });
		render(HistorySettings);
		await tick();
		expect(screen.getByText("Pushing needs git on this computer.")).toBeTruthy();
		expect(screen.getByRole("button", { name: "Push now" }).hasAttribute("disabled")).toBe(true);
	});

	// scenario: HIST-04
	it("asks whether to keep or delete what's recorded when I stop", async () => {
		api.commands.vaultHistory.mockResolvedValue(kept);
		api.commands.setVaultHistory.mockResolvedValue(view());
		render(HistorySettings);
		await tick();
		await fireEvent.click(screen.getByRole("button", { name: "Stop keeping history" }));
		await tick();
		expect(api.commands.setVaultHistory).not.toHaveBeenCalled();
		await fireEvent.click(await screen.findByRole("button", { name: "Delete it" }));
		await tick();
		expect(api.commands.setVaultHistory).toHaveBeenCalledWith(false, true);
	});
});
