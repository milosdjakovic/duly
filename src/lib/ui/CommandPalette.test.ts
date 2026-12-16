import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { Users } from "@lucide/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import CommandPalette from "./CommandPalette.svelte";

afterEach(cleanup);

const groups = [
	{
		heading: "Clients",
		items: [
			{ id: "c1", label: "Example Ltd", hint: "Clients", icon: Users },
			{ id: "c2", label: "Sample GmbH", hint: "Clients" },
		],
	},
	{ heading: "Actions", items: [{ id: "a1", label: "Collapse sidebar", shortcut: "⌃⌘S" }] },
];

function palette(props: Record<string, unknown> = {}) {
	const onselect = vi.fn();
	const view = render(CommandPalette, {
		props: { open: true, label: "Go to or do", placeholder: "Search", shortcut: "⌘K", groups, onselect, ...props },
	});
	return { onselect, view };
}
const field = () => screen.getByRole("combobox", { name: "Go to or do" });
const closed = () => waitFor(() => expect(screen.queryByRole("combobox")).toBeNull());

describe("CommandPalette", () => {
	it("closed, is a Search button with its shortcut that opens the field", async () => {
		palette({ open: false });
		const button = screen.getByRole("button", { name: /^Search/ });
		expect(button.textContent).toContain("⌘K");
		expect(screen.queryByRole("combobox")).toBeNull();
		await fireEvent.click(button);
		await waitFor(() => expect(document.activeElement).toBe(field()));
	});

	it("open, is a named field with the items under their headings below it", () => {
		palette();
		expect(field().getAttribute("placeholder")).toBe("Search");
		expect(screen.getByText("Clients", { selector: "[data-command-group-heading]" })).toBeTruthy();
		const option = screen.getByRole("option", { name: /Collapse sidebar/ });
		expect(option.textContent).toContain("⌃⌘S");
		// The hint ends the row: the vendor's check mark (which would share the free space) is hidden.
		const row = screen.getByRole("option", { name: /Example Ltd/ });
		expect(row.textContent).toContain("Clients");
		expect(row.className).toContain("[&>svg:last-child]:hidden");
		// The field grows; the results hang below it, as wide as it.
		const box = document.querySelector("[data-palette]")!;
		expect(box.className).toContain("transition-[width]");
		expect(row.closest(".top-full")?.className).toContain("inset-x-0");
	});

	it("starts on the first item; arrows move, Enter picks and closes", async () => {
		const { onselect } = palette();
		expect(screen.getByRole("option", { name: /Example Ltd/ }).getAttribute("aria-selected")).toBe("true");
		await fireEvent.keyDown(field(), { key: "ArrowDown" });
		await fireEvent.keyDown(field(), { key: "Enter" });
		expect(onselect).toHaveBeenCalledWith(expect.objectContaining({ id: "c2" }));
		await closed();
	});

	it("a click picks too", async () => {
		const { onselect } = palette();
		await fireEvent.click(screen.getByRole("option", { name: /Collapse sidebar/ }));
		expect(onselect).toHaveBeenCalledWith(expect.objectContaining({ id: "a1" }));
	});

	it("goes back to the first item when the items change", async () => {
		const { view } = palette();
		await fireEvent.keyDown(field(), { key: "ArrowDown" });
		await view.rerender({ groups: [groups[1]] });
		expect(screen.getByRole("option", { name: /Collapse sidebar/ }).getAttribute("aria-selected")).toBe("true");
	});

	it("says so when nothing matches", () => {
		palette({ groups: [], empty: "Nothing matches “zzz”." });
		expect(screen.getByText("Nothing matches “zzz”.")).toBeTruthy();
		expect(screen.queryByRole("option")).toBeNull();
	});

	it("starts with the query it is given, e.g. > for actions", () => {
		palette({ query: ">" });
		expect((field() as HTMLInputElement).value).toBe(">");
	});

	it("closes on Esc, on a click outside and on Tab away, without picking", async () => {
		const outside = document.createElement("button");
		document.body.append(outside);
		const { onselect, view } = palette();
		await fireEvent.keyDown(field(), { key: "Escape" });
		await closed();
		await view.rerender({ open: true });
		await fireEvent.pointerDown(outside);
		await closed();
		await view.rerender({ open: true });
		await fireEvent.focusOut(field(), { relatedTarget: outside });
		await closed();
		expect(onselect).not.toHaveBeenCalled();
		outside.remove();
	});

	// scenario: NAV-14
	it("goes back to the Search button when the results have faded out, not on a timer", async () => {
		vi.useFakeTimers();
		try {
			const { view } = palette();
			const results = field().closest("[data-palette]")!.querySelector(".top-full")!;
			await view.rerender({ open: false });
			expect(screen.queryByRole("button", { name: /Search/ })).toBeNull();
			await fireEvent.animationEnd(results);
			expect(screen.getByRole("button", { name: /Search/ })).toBeTruthy();
		} finally {
			vi.useRealTimers();
		}
	});

	// scenario: NAV-14
	it("still goes back if the fade never ends (no animation)", async () => {
		vi.useFakeTimers();
		try {
			const { view } = palette();
			await view.rerender({ open: false });
			await vi.advanceTimersByTimeAsync(500);
			expect(screen.getByRole("button", { name: /Search/ })).toBeTruthy();
		} finally {
			vi.useRealTimers();
		}
	});

	// scenario: NAV-14
	it("is black as a button, and fades to the placeholder's grey as it opens, back as it closes", async () => {
		const { view } = palette({ open: false, placeholder: "Search (type > for commands)", trigger: "Search" });
		const button = screen.getByRole("button", { name: /Search/ });
		expect(button.className).toContain("text-foreground");
		expect(button.className).not.toContain("text-muted-foreground");
		await view.rerender({ open: true });
		const word = screen.getByText("Search", { selector: "[data-morph] span" });
		const icon = field().closest("[data-palette]")!.querySelector("svg")!;
		// Starts from the button's black and eases to grey (the field's placeholder), not at once.
		for (const el of [word, icon]) {
			const c = el.getAttribute("class") ?? "";
			expect(c).toContain("from-ink");
			expect(c).toContain("text-muted-foreground");
			expect(c).toContain("transition-colors");
		}
		await view.rerender({ open: false });
		// Closing: back to black while it turns into the button again.
		for (const el of [word, icon]) expect(el.getAttribute("class")).toContain("text-foreground");
	});

	// scenario: NAV-14
	it("morphs from the button: the hint fades in and the shortcut out, and back while closing", async () => {
		const { view } = palette({ placeholder: "Search (type > for commands)", trigger: "Search" });
		const hint = screen.getByText("(type > for commands)");
		const keys = field().closest("[data-palette]")!.querySelector("kbd")!.parentElement!;
		// The word the button showed stays put; only what the field adds fades in.
		expect(screen.getByText("Search", { selector: "[data-morph] span" })).toBeTruthy();
		expect(hint.getAttribute("data-state")).toBe("open");
		expect(hint.className).toContain("fade-in-0");
		expect(keys.getAttribute("data-state")).toBe("open");
		expect(keys.className).toContain("fade-out-0");
		// The native placeholder stays for screen readers but isn't drawn twice.
		expect(field().getAttribute("placeholder")).toBe("Search (type > for commands)");
		expect(field().className).toContain("placeholder:text-transparent");
		await view.rerender({ open: false });
		expect(hint.getAttribute("data-state")).toBe("closed");
		expect(keys.getAttribute("data-state")).toBe("closed");
	});

	it("is a search, not a login: the browser offers no passwords or saved entries", () => {
		palette();
		expect(field().getAttribute("autocomplete")).toBe("off");
	});
});
