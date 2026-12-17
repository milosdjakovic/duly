import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { createRawSnippet } from "svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import AppShell, { STORE_KEY } from "./AppShell.svelte";
import HelpShell from "./test/HelpShell.svelte";
import NavShell from "./test/NavShell.svelte";

const content = createRawSnippet(() => ({ render: () => "<p>Content</p>" }));

function shell(onnavigate = vi.fn()) {
	render(AppShell, {
		props: { section: "invoices", title: "Invoices", onnavigate, children: content },
	});
	return onnavigate;
}
const saved = () => JSON.parse(localStorage.getItem(STORE_KEY) ?? "null");

afterEach(cleanup);
beforeEach(() => localStorage.clear());

describe("AppShell", () => {
	it("collapses the sidebar to an icon rail and back, and remembers it", async () => {
		shell();
		const label = () => screen.getByRole("button", { name: "Settings" }).querySelector("span");
		expect(label()?.getAttribute("aria-hidden")).toBeNull();
		await fireEvent.click(screen.getByRole("button", { name: "Collapse sidebar" }));
		// The name stays in place (no layout jump while the width animates) but is hidden.
		expect(label()?.getAttribute("aria-hidden")).toBe("true");
		expect(saved()).toEqual({ rail: true, width: 240 });
		await fireEvent.click(screen.getByRole("button", { name: "Expand sidebar" }));
		expect(saved()).toEqual({ rail: false, width: 240 });
	});

	it("starts the way it was left", () => {
		localStorage.setItem(STORE_KEY, JSON.stringify({ rail: true, width: 300 }));
		shell();
		expect(screen.getByRole("button", { name: "Expand sidebar" })).toBeTruthy();
	});

	it("resizes the sidebar from the keyboard within 150 to 320 px", async () => {
		localStorage.setItem(STORE_KEY, JSON.stringify({ rail: false, width: 310 }));
		shell();
		const edge = screen.getByRole("separator", { name: "Sidebar width" });
		await fireEvent.keyDown(edge, { key: "ArrowRight" });
		expect(edge.getAttribute("aria-valuenow")).toBe("320");
		await fireEvent.keyDown(edge, { key: "ArrowLeft", shiftKey: true });
		expect(edge.getAttribute("aria-valuenow")).toBe("280");
		expect(saved()).toEqual({ rail: false, width: 280 });
	});

	it("narrows to 150 px at most", async () => {
		localStorage.setItem(STORE_KEY, JSON.stringify({ rail: false, width: 160 }));
		shell();
		const edge = screen.getByRole("separator", { name: "Sidebar width" });
		await fireEvent.keyDown(edge, { key: "ArrowLeft", shiftKey: true });
		expect(edge.getAttribute("aria-valuenow")).toBe("150");
	});

	it("keeps a saved width inside the limits", () => {
		localStorage.setItem(STORE_KEY, JSON.stringify({ rail: false, width: 900 }));
		shell();
		expect(screen.getByRole("separator").getAttribute("aria-valuenow")).toBe("320");
	});

	// scenario: NAV-23
	it("toggles the sidebar with ⌃⌘S and moves between sections with ⌘, ⌘1… and clicks", async () => {
		const onnavigate = shell();
		await fireEvent.keyDown(window, { key: "s", metaKey: true, ctrlKey: true });
		expect(screen.getByRole("button", { name: "Expand sidebar" })).toBeTruthy();
		await fireEvent.keyDown(window, { key: ",", metaKey: true });
		expect(onnavigate).toHaveBeenCalledWith("settings");
		await fireEvent.keyDown(window, { key: "1", metaKey: true });
		expect(onnavigate).toHaveBeenLastCalledWith("overview");
		await fireEvent.keyDown(window, { key: "3", metaKey: true });
		expect(onnavigate).toHaveBeenLastCalledWith("quotes");
		await fireEvent.keyDown(window, { key: "4", metaKey: true });
		expect(onnavigate).toHaveBeenLastCalledWith("schedules");
		await fireEvent.click(screen.getByRole("button", { name: "Companies" }));
		expect(onnavigate).toHaveBeenLastCalledWith("companies");
	});

	it("fades the title in only in the rail; sidebar, pane edge and bar move on one transition", async () => {
		shell();
		const classes = () => screen.getByRole("heading", { name: "Invoices" }).className.split(" ");
		expect(classes()).toContain("opacity-0");
		expect(classes()).toContain("transition-opacity");
		await fireEvent.click(screen.getByRole("button", { name: "Collapse sidebar" }));
		expect(classes()).not.toContain("opacity-0");
		// The sidebar's width, the pane's left edge and the bar's back and forward all move with the
		// same CSS transition (duration and curve), so they stay together frame by frame.
		const side = screen.getByRole("navigation", { name: "Sections" }).parentElement as HTMLElement;
		const pane = screen.getByRole("main").closest("[style*=margin-left]") as HTMLElement;
		const lead = screen.getByRole("group", { name: "History" }).parentElement as HTMLElement;
		expect(side.style.width).toBe("52px");
		expect(pane.style.marginLeft).toBe("52px");
		const timing = (el: HTMLElement) =>
			el.className.split(" ").filter((c) => c.startsWith("duration-") || c.startsWith("ease-"));
		expect(side.className).toContain("transition-[width]");
		expect(pane.className).toContain("transition-[margin-left]");
		expect(lead.className).toContain("transition-[left,opacity]");
		expect(timing(side)).toEqual(["duration-240", "ease-slide"]);
		expect(timing(pane)).toEqual(timing(side));
		expect(timing(lead)).toEqual(timing(side));
		// Its right edge stays; the pane keeps its own look (rim and shadow) on the frame it moves.
		expect(pane.className).toContain("mr-pane");
		expect(pane.querySelector(".surface-pane.glass-rim")).toBeTruthy();
	});

	it("pads the main pane equally on every side", () => {
		shell();
		const padding = screen
			.getByRole("main")
			.className.split(" ")
			.filter((c) => /^p[xytrbl]?-/.test(c));
		expect(padding).toEqual(["p-content"]);
	});

	// scenario: NAV-04
	it("shows a screen's help as a ? at the bar's right end, opening downward, off the pane", async () => {
		const { rerender } = render(HelpShell);
		const main = screen.getByRole("main");
		const button = screen.getByRole("button", { name: "About clients" });
		// In the top bar, after the section's actions, never over the pane's content.
		expect(main.closest(".surface-pane")?.contains(button)).toBe(false);
		const bar = button.closest("[data-tauri-drag-region].right-pane");
		expect(bar).toBeTruthy();
		expect(bar?.lastElementChild?.contains(button)).toBe(true);
		// The bar's own button look, not lifted the way something over the content is.
		expect(button.className).not.toMatch(/\bfloating\b/);
		expect(button.className).toContain("tab");
		expect(main.className.split(" ").filter((c) => /^p[xytrbl]?-/.test(c))).toEqual(["p-content"]);
		await fireEvent.focus(button);
		await screen.findByText("A client is someone you invoice.");
		const tip = document.getElementById(button.getAttribute("aria-describedby") ?? "");
		expect([tip?.dataset.side, tip?.dataset.align]).toEqual(["bottom", "end"]);
		// Leaving for a screen without help takes the ? away.
		await rerender({ help: false });
		expect(screen.queryByRole("button", { name: "About clients" })).toBeNull();
	});

	// scenario: NAV-11
	it("a click on the open section's sidebar item goes to its list, guard first", async () => {
		const guard = vi.fn().mockResolvedValue(true);
		render(NavShell, { props: { guard } });
		const current = () => document.querySelector("nav [aria-current=page]")?.textContent?.trim();
		await fireEvent.click(screen.getByRole("button", { name: "Clients" }));
		await fireEvent.click(await screen.findByRole("button", { name: "Open example" }));
		await screen.findByText("Showing example");
		expect(current()).toBe("Clients");
		// Unsaved changes, and the user stays.
		guard.mockClear();
		guard.mockResolvedValue(false);
		await fireEvent.click(screen.getByRole("button", { name: "Clients" }));
		expect(guard).toHaveBeenCalled();
		expect(screen.getByText("Showing example")).toBeTruthy();
		// A screen asking for its own section (openInvoice) keeps the record: only the click does this.
		guard.mockResolvedValue(true);
		await fireEvent.click(screen.getByRole("button", { name: "Ask for clients" }));
		await new Promise((r) => setTimeout(r, 0));
		expect(screen.getByText("Showing example")).toBeTruthy();
		// Now they leave.
		await fireEvent.click(screen.getByRole("button", { name: "Clients" }));
		expect(await screen.findByText("Showing the clients list")).toBeTruthy();
	});

	// scenario: NAV-01
	it("goes back and forward through sections and records, by button and with ⌘[ and ⌘]", async () => {
		render(NavShell);
		const back = () => screen.getByRole("button", { name: "Back" }) as HTMLButtonElement;
		const forward = () => screen.getByRole("button", { name: "Forward" }) as HTMLButtonElement;
		expect(screen.getByRole("group", { name: "History" })).toBeTruthy();
		expect([back().disabled, forward().disabled]).toEqual([true, true]);

		await fireEvent.click(screen.getByRole("button", { name: "Clients" }));
		await fireEvent.click(await screen.findByRole("button", { name: "Open example" }));
		await screen.findByText("Showing example");
		await fireEvent.click(screen.getByRole("button", { name: "Services" }));
		await screen.findByText("Showing the services list");

		// Back to the client that was open, then to the clients list, then forward again.
		await fireEvent.click(back());
		await screen.findByText("Showing example");
		await fireEvent.keyDown(window, { key: "[", metaKey: true });
		await screen.findByText("Showing the clients list");
		expect(forward().disabled).toBe(false);
		await fireEvent.keyDown(window, { key: "]", metaKey: true });
		await screen.findByText("Showing example");
		await fireEvent.keyDown(window, { key: "]", metaKey: true });
		await screen.findByText("Showing the services list");
		expect(forward().disabled).toBe(true);
	});

	// scenario: NAV-02
	it("lists the places behind when Back is held, and jumps to the one picked", async () => {
		render(NavShell);
		await fireEvent.click(screen.getByRole("button", { name: "Clients" }));
		await fireEvent.click(await screen.findByRole("button", { name: "Open example" }));
		await fireEvent.click(screen.getByRole("button", { name: "Services" }));
		await screen.findByText("Showing the services list");
		const back = screen.getByRole("button", { name: "Back" });
		await fireEvent.pointerDown(back, { button: 0 });
		await new Promise((r) => setTimeout(r, 500));
		await fireEvent.pointerUp(back, { button: 0 });
		// jsdom has no layout, so the list never gets a position and stays hidden from roles; where it
		// opens is checked in the real app (e2e "back and forward").
		const items = await screen.findAllByRole("menuitem", { hidden: true });
		expect(items.map((i) => i.textContent?.trim())).toEqual(["Record example", "clients", "overview"]);
		// The click that ends a hold doesn't also move.
		await fireEvent.click(back);
		expect(screen.getByText("Showing the services list")).toBeTruthy();
		await fireEvent.click(items[2]);
		await screen.findByText("Showing the overview list");
		expect((screen.getByRole("button", { name: "Back" }) as HTMLButtonElement).disabled).toBe(true);
	});

	it("keeps one main button in the bar and morphs its label instead of swapping the button", async () => {
		render(NavShell);
		await fireEvent.click(screen.getByRole("button", { name: "Clients" }));
		const add = await screen.findByRole("button", { name: "Add to clients" });
		await fireEvent.click(add);
		const save = await screen.findByRole("button", { name: "Save" });
		expect(save).toBe(add);
		await fireEvent.click(screen.getByRole("button", { name: "Services" }));
		expect(await screen.findByRole("button", { name: "Add to services" })).toBe(add);
	});
});
