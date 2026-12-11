import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { createRawSnippet } from "svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import Button from "./Button.svelte";

const text = (t: string) => createRawSnippet(() => ({ render: () => `<span>${t}</span>` }));

afterEach(cleanup);

describe("Button", () => {
	it("renders its label and calls onclick", async () => {
		const onclick = vi.fn();
		render(Button, { props: { onclick, children: text("Save") } });
		await fireEvent.click(screen.getByRole("button", { name: "Save" }));
		expect(onclick).toHaveBeenCalledOnce();
	});

	it("renders a link when href is set", () => {
		render(Button, { props: { href: "/clients", children: text("Clients") } });
		expect(screen.getByRole("link", { name: "Clients" }).getAttribute("href")).toBe("/clients");
	});

	// jsdom still delivers synthetic clicks to disabled buttons; browsers don't.
	// So check that the native attribute is set.
	it("passes disabled to the native button", () => {
		render(Button, { props: { disabled: true, children: text("Send") } });
		expect(screen.getByRole("button", { name: "Send" }).hasAttribute("disabled")).toBe(true);
	});

	it("is a pill with text and a circle with an icon", () => {
		render(Button, { props: { children: text("Save") } });
		render(Button, { props: { icon: true, "aria-label": "Close", children: text("x") } });
		const pill = screen.getByRole("button", { name: "Save" }).className.split(" ");
		const circle = screen.getByRole("button", { name: "Close" }).className.split(" ");
		expect(pill).toContain("rounded-full");
		expect(pill).toContain("h-9");
		expect(circle).toContain("rounded-full");
		expect(circle).toContain("size-9");
	});
});
