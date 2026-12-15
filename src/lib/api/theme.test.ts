import { afterEach, describe, expect, it, vi } from "vitest";

const win = vi.hoisted(() => ({
	theme: vi.fn(async () => "dark" as const),
	onThemeChanged: vi.fn(async () => () => {}),
}));
const showWindow = vi.hoisted(() => vi.fn(async () => {}));
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => win }));
vi.mock("./bindings", () => ({ commands: { showWindow } }));

import { followSystemTheme } from "./theme";

afterEach(() => {
	document.documentElement.classList.remove("dark");
	vi.unstubAllGlobals();
});

describe("followSystemTheme", () => {
	// scenario: APP-02
	it("shows the window only once the page has painted in the window's theme", async () => {
		const order: string[] = [];
		showWindow.mockImplementation(async () => {
			order.push(document.documentElement.classList.contains("dark") ? "shown dark" : "shown light");
		});
		// A hidden window runs no animation frames: showing it mustn't wait for one.
		vi.stubGlobal("requestAnimationFrame", () => 0);
		await followSystemTheme();
		await vi.waitFor(() => expect(showWindow).toHaveBeenCalledTimes(1));
		expect(order).toEqual(["shown dark"]);
	});
});
