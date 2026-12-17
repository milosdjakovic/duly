import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	commands: {
		backgroundSettings: vi.fn(),
		setBackground: vi.fn(),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import ComputerSettings from "./ComputerSettings.svelte";

const tick = () => new Promise((r) => setTimeout(r, 0));
const sw = (name: string) => screen.getByRole("switch", { name });

afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

describe("This computer", () => {
	// scenario: NOTIFY-04
	it("starts with all three off, and turns one on for this computer", async () => {
		api.commands.backgroundSettings.mockResolvedValue({});
		api.commands.setBackground.mockResolvedValue(null);
		render(ComputerSettings);
		await tick();
		for (const name of [
			"Show Duly in the menu bar",
			"Open at login",
			"Notify me once a day about what's due",
		]) {
			expect(sw(name).getAttribute("aria-checked")).toBe("false");
		}
		await fireEvent.click(sw("Notify me once a day about what's due"));
		await tick();
		expect(api.commands.setBackground).toHaveBeenCalledWith(false, false, true);
		expect(sw("Notify me once a day about what's due").getAttribute("aria-checked")).toBe("true");
	});

	it("shows what was saved, and puts a switch back when saving fails", async () => {
		api.commands.backgroundSettings.mockResolvedValue({ tray: true });
		api.commands.setBackground.mockRejectedValue({ kind: "io", message: "disk full" });
		render(ComputerSettings);
		await tick();
		expect(sw("Show Duly in the menu bar").getAttribute("aria-checked")).toBe("true");
		await fireEvent.click(sw("Open at login"));
		await tick();
		expect(sw("Open at login").getAttribute("aria-checked")).toBe("false");
		expect(screen.getByRole("alert").textContent).toContain("couldn't be saved");
	});
});
