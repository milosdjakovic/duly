import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import Tabs from "./Tabs.svelte";

afterEach(cleanup);

const items = [
	{ id: "a", label: "Alpha" },
	{ id: "b", label: "Beta" },
	{ id: "c", label: "Gamma" },
];

describe("Tabs", () => {
	it("shows which tab is selected and picks another on click", async () => {
		const onchange = vi.fn();
		render(Tabs, { label: "Things", items, value: "a", onchange, id: "t" });
		expect(screen.getByRole("tablist", { name: "Things" })).toBeTruthy();
		expect(screen.getByRole("tab", { name: "Alpha" }).getAttribute("aria-selected")).toBe("true");
		expect(screen.getByRole("tab", { name: "Alpha" }).id).toBe("t-a");
		await fireEvent.click(screen.getByRole("tab", { name: "Beta" }));
		expect(onchange).toHaveBeenCalledWith("b");
		expect(screen.getByRole("tab", { name: "Beta" }).getAttribute("aria-selected")).toBe("true");
		expect(screen.getByRole("tab", { name: "Alpha" }).getAttribute("tabindex")).toBe("-1");
	});

	it("keeps the tab when onchange refuses", async () => {
		render(Tabs, { label: "Things", items, value: "a", onchange: async () => false });
		await fireEvent.click(screen.getByRole("tab", { name: "Gamma" }));
		expect(screen.getByRole("tab", { name: "Alpha" }).getAttribute("aria-selected")).toBe("true");
	});

	it("moves with the arrow keys, wrapping at the ends", async () => {
		render(Tabs, { label: "Things", items, value: "a" });
		const list = screen.getByRole("tablist");
		await fireEvent.keyDown(list, { key: "ArrowLeft" });
		await vi.waitFor(() =>
			expect(screen.getByRole("tab", { name: "Gamma" }).getAttribute("aria-selected")).toBe("true"),
		);
		await fireEvent.keyDown(list, { key: "ArrowRight" });
		await vi.waitFor(() =>
			expect(screen.getByRole("tab", { name: "Alpha" }).getAttribute("aria-selected")).toBe("true"),
		);
	});
});
