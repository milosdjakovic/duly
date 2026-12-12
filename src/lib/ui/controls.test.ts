// Every control shares one set of proportions (docs/architecture/ui-layer.md, "Sizes and
// spacing"), after macOS 27: 36 px tall, 12 px side padding; buttons are filled pills (an icon
// button a circle); select triggers are filled and text fields bordered, both with the field
// radius. A primary
// button looks like the selected sidebar item.
import { cleanup, render, screen } from "@testing-library/svelte";
import { createRawSnippet, tick } from "svelte";
import { afterEach, describe, expect, it } from "vitest";
import Button from "./Button.svelte";
import Combobox from "./Combobox.svelte";
import Input from "./Input.svelte";
import Select from "./Select.svelte";
import TagInput from "./TagInput.svelte";
import Textarea from "./Textarea.svelte";

const text = (t: string) => createRawSnippet(() => ({ render: () => `<span>${t}</span>` }));
const classes = (el: Element) => (el.getAttribute("class") ?? "").split(/\s+/);
const items = [{ value: "EUR", label: "Euro" }];

afterEach(cleanup);

describe("control proportions", () => {
	it("makes buttons pills, and select triggers fields, with the control padding", () => {
		render(Button, { props: { children: text("Save") } });
		render(Select, { props: { label: "Currency", items } });
		render(Combobox, { props: { label: "Country", items } });
		const button = screen.getByRole("button", { name: "Save" });
		const triggers = [screen.getByLabelText("Currency"), screen.getByLabelText("Country")];
		expect(classes(button)).toContain("rounded-full");
		for (const el of triggers) {
			expect(classes(el), el.outerHTML).toContain("rounded-field");
			expect(classes(el), el.outerHTML).not.toContain("rounded-full");
		}
		for (const el of [button, ...triggers]) {
			expect(
				classes(el).some((k) => k === "px-control" || k === "pl-control"),
				el.outerHTML,
			).toBe(true);
		}
	});

	it("gives every button the control height, whatever its variant", () => {
		for (const variant of ["primary", "secondary", "tertiary", "danger"] as const)
			render(Button, { props: { variant, children: text(variant) } });
		render(Button, { props: { icon: true, "aria-label": "Collapse", children: text("x") } });
		for (const b of screen.getAllByRole("button")) {
			const c = classes(b);
			expect(c.includes("h-9") || c.includes("size-9"), b.outerHTML).toBe(true);
			expect(
				c.some((k) => /^(h|size)-(6|7|8|10)$/.test(k)),
				b.outerHTML,
			).toBe(false);
		}
	});

	it("puts a description under every kind of field, tied to it for screen readers", () => {
		const description = "Shown on the invoice.";
		render(Input, { props: { label: "Name", description } });
		render(Textarea, { props: { label: "Address", description } });
		render(TagInput, { props: { label: "Tags", values: [], description } });
		render(Select, { props: { label: "Currency", items, description } });
		render(Combobox, { props: { label: "Country", items, description } });
		for (const label of ["Name", "Address", "Tags", "Currency", "Country"]) {
			const el = screen.getByLabelText(label);
			const msg = document.getElementById(el.getAttribute("aria-describedby") ?? "");
			expect(msg?.textContent, label).toBe(description);
		}
	});

	it("makes text fields bordered fields with the field radius", () => {
		render(Input, { props: { label: "Name" } });
		render(Textarea, { props: { label: "Address" } });
		render(TagInput, { props: { label: "Tags", values: [] } });
		const fields = [
			screen.getByLabelText("Name"),
			screen.getByLabelText("Address"),
			screen.getByLabelText("Tags").parentElement!,
		];
		for (const el of fields) {
			const c = classes(el);
			expect(c, el.outerHTML).toContain("rounded-field");
			expect(c, el.outerHTML).toContain("border-field-border");
			expect(c, el.outerHTML).toContain("bg-field");
			// The vendor's own radius must give way, or it wins over ours.
			expect(c, el.outerHTML).not.toContain("rounded-md");
		}
	});

	it("fills secondary buttons and gives tertiary ones the sidebar toggle's look", () => {
		render(Button, { props: { variant: "secondary", children: text("Add") } });
		render(Button, { props: { variant: "tertiary", children: text("More") } });
		expect(classes(screen.getByRole("button", { name: "Add" }))).toContain("bg-control");
		const tertiary = classes(screen.getByRole("button", { name: "More" }));
		expect(tertiary).toContain("hover:bg-hover");
		expect(tertiary).toContain("text-muted-foreground");
		expect(tertiary).not.toContain("bg-control");
	});

	it("makes danger buttons red, with a see-through red fill on hover", () => {
		render(Button, { props: { variant: "danger", children: text("Delete client") } });
		render(Button, {
			props: { variant: "danger", icon: true, "aria-label": "Remove row", children: text("x") },
		});
		const text_ = classes(screen.getByRole("button", { name: "Delete client" }));
		expect(text_).toContain("text-destructive");
		expect(text_.some((k) => /^hover:bg-destructive\/\d+$/.test(k))).toBe(true);
		const icon = classes(screen.getByRole("button", { name: "Remove row" }));
		expect(icon).toContain("bg-transparent");
		expect(icon.some((k) => /^hover:bg-destructive\/\d+$/.test(k))).toBe(true);
	});

	it("shows an item standing for an empty value as chosen, not as a placeholder", () => {
		render(Select, {
			props: { label: "Tax", items: [{ value: "", label: "Automatic" }, ...items], value: "" },
		});
		render(Select, { props: { label: "Unit", items, placeholder: "Choose" } });
		const tax = screen.getByLabelText("Tax");
		expect(tax.textContent).toContain("Automatic");
		expect(classes(tax)).toContain("data-placeholder:text-foreground");
		expect(classes(screen.getByLabelText("Unit"))).not.toContain(
			"data-placeholder:text-foreground",
		);
	});

	it("shows an empty date field's placeholder instead of WebKit's grey today", async () => {
		render(Input, {
			props: { label: "Due date", type: "date", placeholder: "29 Dec 2026, from the terms" },
		});
		const input = screen.getByLabelText("Due date");
		expect(classes(input)).toContain("[&::-webkit-datetime-edit]:opacity-0");
		expect(document.querySelector('[data-slot="date-placeholder"]')?.textContent).toBe(
			"29 Dec 2026, from the terms",
		);
		input.focus();
		await tick();
		expect(classes(input)).not.toContain("[&::-webkit-datetime-edit]:opacity-0");
		expect(document.querySelector('[data-slot="date-placeholder"]')).toBeNull();
	});

	it("names a select without a visible label for screen readers", () => {
		render(Select, { props: { "aria-label": "Tax of line 1", items } });
		expect(screen.getByRole("combobox", { name: "Tax of line 1" })).toBeTruthy();
	});

	it("makes a primary button look like the selected sidebar item", () => {
		render(Button, { props: { children: text("Save") } });
		render(Button, { props: { variant: "secondary", children: text("Cancel") } });
		const primary = classes(screen.getByRole("button", { name: "Save" }));
		// `tab` is the selected sidebar item's look (app.css), shared by both.
		expect(primary).toContain("tab");
		expect(primary).not.toContain("bg-primary");
		expect(classes(screen.getByRole("button", { name: "Cancel" }))).not.toContain("tab");
	});

	it("text fields offer no browser autofill unless a screen asks for it", () => {
		render(Input, { props: { label: "Name" } });
		expect(screen.getByLabelText("Name").getAttribute("autocomplete")).toBe("off");
		render(Input, { props: { label: "Password", type: "password", autocomplete: "new-password" } });
		expect(screen.getByLabelText("Password").getAttribute("autocomplete")).toBe("new-password");
	});
});
