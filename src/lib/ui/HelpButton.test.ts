import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it } from "vitest";
import HelpButton from "./HelpButton.svelte";

afterEach(cleanup);

/** The text the button is described by, as a screen reader gets it (null while hidden). */
function description(button: HTMLElement): HTMLElement | null {
	const id = button.getAttribute("aria-describedby");
	return id ? document.getElementById(id) : null;
}

describe("HelpButton", () => {
	it("is a named ? button whose text shows below it, right-aligned, while focused", async () => {
		render(HelpButton, { props: { label: "About clients", text: "A client is someone you invoice." } });
		const button = screen.getByRole("button", { name: "About clients" });
		expect(screen.queryByText("A client is someone you invoice.")).toBeNull();
		await fireEvent.focus(button);
		await screen.findByText("A client is someone you invoice.");
		const tip = description(button);
		expect(tip?.textContent?.trim()).toBe("A client is someone you invoice.");
		expect([tip?.dataset.side, tip?.dataset.align]).toEqual(["bottom", "end"]);
		await fireEvent.blur(button);
		await new Promise((r) => setTimeout(r, 50));
		expect(screen.queryByText("A client is someone you invoice.")).toBeNull();
	});

	it("in the bar: the bar's button look, not lifted", () => {
		render(HelpButton, { props: { label: "About clients", text: "Text.", bar: true } });
		const button = screen.getByRole("button", { name: "About clients" });
		expect(button.className).toContain("tab");
		expect(button.className).not.toMatch(/\bfloating\b/);
	});

	it("floating (over a pane's content): the glass button with a lifted shadow", () => {
		render(HelpButton, { props: { label: "About clients", text: "Text.", side: "top", floating: true } });
		const button = screen.getByRole("button", { name: "About clients" });
		expect(button.className).toContain("tab");
		expect(button.className).toContain("floating");
	});
});
