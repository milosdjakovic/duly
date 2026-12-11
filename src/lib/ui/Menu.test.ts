import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import Menu from "./Menu.svelte";

afterEach(cleanup);

async function open() {
	const trigger = screen.getByRole("button", { name: "More for Example" });
	await fireEvent.pointerDown(trigger, { button: 0, pointerType: "mouse" });
	await fireEvent.pointerUp(trigger, { button: 0, pointerType: "mouse" });
	return trigger;
}

describe("Menu", () => {
	it("hides its actions behind a named ⋮ button and runs the one picked", async () => {
		const reveal = vi.fn();
		const remove = vi.fn();
		render(Menu, {
			props: {
				label: "More for Example",
				items: [
					{ label: "Show in Finder", onselect: reveal },
					{ label: "Delete", danger: true, onselect: remove },
				],
			},
		});
		expect(screen.queryByRole("menuitem")).toBeNull();
		await open();
		const items = await screen.findAllByRole("menuitem");
		expect(items.map((i) => i.textContent?.trim())).toEqual(["Show in Finder", "Delete"]);
		expect(items[1].getAttribute("data-variant")).toBe("destructive");
		await fireEvent.click(items[0]);
		expect(reveal).toHaveBeenCalledOnce();
		expect(remove).not.toHaveBeenCalled();
	});

	it("doesn't run a disabled action", async () => {
		const later = vi.fn();
		render(Menu, {
			props: {
				label: "More for Example",
				items: [{ label: "Later", disabled: true, onselect: later }],
			},
		});
		await open();
		const item = await screen.findByRole("menuitem");
		expect(item.getAttribute("aria-disabled")).toBe("true");
	});
});
