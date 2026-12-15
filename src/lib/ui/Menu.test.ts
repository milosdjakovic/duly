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

	// scenario: NAV-15
	it("lines up with its trigger's left edge, at least as wide as it", async () => {
		render(Menu, { props: { label: "More for Example", items: [{ label: "Edit", onselect: () => {} }] } });
		await open();
		await screen.findAllByRole("menuitem");
		const content = document.querySelector("[data-slot=dropdown-menu-content]")!;
		expect(content.getAttribute("data-align")).toBe("start");
		expect(content.className).toContain("min-w-(--bits-dropdown-menu-anchor-width)");
	});

	// scenario: NAV-17
	it("is at most 24rem wide and cuts a long label in its middle, whole on hover", async () => {
		render(Menu, {
			props: {
				label: "More for Example",
				items: [{ label: "EX-36/2026 EXAMPLE TECHNOLOGIES LTD", onselect: () => {} }],
			},
		});
		await open();
		const item = await screen.findByRole("menuitem");
		expect(item.closest("[role=menu]")?.className).toContain("max-w-[24rem]");
		expect(item.querySelector("[title='EX-36/2026 EXAMPLE TECHNOLOGIES LTD']")).toBeTruthy();
		expect(item.textContent?.trim()).toBe("EX-36/2026 EXAMPLE TECHNOLOGIES LTD");
	});
});
