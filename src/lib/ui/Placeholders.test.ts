import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import Input from "./Input.svelte";
import Textarea from "./Textarea.svelte";
import PlaceholderDialog from "./test/PlaceholderDialog.svelte";
import { matchPlaceholders } from "./placeholders.svelte";

afterEach(cleanup);

const ITEMS = [
	{ key: "invoice.number", example: "EX-37/26" },
	{ key: "invoice.due_date", example: "02/10/2026" },
	{ key: "client.name", example: "Example Ltd" },
	{ key: "client.custom.po_number", example: "PO-88231" },
	{ key: "total", example: "300.00 EUR" },
];

/** Types `text` at the caret, a key at a time, as a person would. */
async function type(el: HTMLInputElement | HTMLTextAreaElement, text: string) {
	for (const ch of text) {
		await fireEvent.keyDown(el, { key: ch });
		const at = el.selectionStart ?? el.value.length;
		el.value = el.value.slice(0, at) + ch + el.value.slice(el.selectionEnd ?? at);
		el.setSelectionRange(at + 1, at + 1);
		await fireEvent.input(el);
	}
}

const list = () => screen.queryByRole("listbox", { name: "Placeholders" });

describe("placeholder picker", () => {
	it("matches the starts of a key's words only", () => {
		expect(matchPlaceholders(ITEMS, "num").map((i) => i.key)).toEqual([
			"invoice.number",
			"client.custom.po_number",
		]);
		expect(matchPlaceholders(ITEMS, "2026")).toEqual([]);
		expect(matchPlaceholders(ITEMS, "")).toHaveLength(5);
	});

	// scenario: PH-09
	it("puts a placeholder from the label's list where the cursor was", async () => {
		render(Input, { props: { label: "Subject", value: "Invoice  sent", placeholders: ITEMS } });
		const input = screen.getByLabelText("Subject") as HTMLInputElement;
		input.focus();
		input.setSelectionRange(8, 8);
		await fireEvent.blur(input);
		await fireEvent.click(screen.getByRole("button", { name: "Add a placeholder to Subject" }));
		await fireEvent.input(screen.getByPlaceholderText("Search placeholders"), {
			target: { value: "num" },
		});
		expect(
			screen.getAllByRole("option").map((o) => o.textContent?.replace(/\s+/g, " ").trim()),
		).toEqual(["{{invoice.number}} EX-37/26", "{{client.custom.po_number}} PO-88231"]);
		await fireEvent.click(screen.getAllByRole("option")[0]);
		expect(input.value).toBe("Invoice {{invoice.number}} sent");
		expect(input.selectionStart).toBe(26);
		expect(document.activeElement).toBe(input);
	});

	// scenario: PH-10
	it('opens on "/", narrows as I type and puts the pick in place of what was typed', async () => {
		const oninput = vi.fn();
		render(Input, { props: { label: "Subject", value: "", placeholders: ITEMS, oninput } });
		const input = screen.getByLabelText("Subject") as HTMLInputElement;
		await type(input, "Hi /");
		expect(screen.getAllByRole("option")).toHaveLength(5);
		await type(input, "cl");
		expect(screen.getAllByRole("option").map((o) => o.id.endsWith("-0"))).toEqual([true, false]);
		await fireEvent.keyDown(input, { key: "ArrowDown" });
		expect(input.getAttribute("aria-activedescendant")).toMatch(/-1$/);
		await fireEvent.keyDown(input, { key: "Enter" });
		expect(input.value).toBe("Hi {{client.custom.po_number}}");
		expect(list()).toBeNull();
		expect(oninput).toHaveBeenCalled();

		// A click picks too.
		await type(input, " /tot");
		await fireEvent.click(screen.getByRole("option"));
		expect(input.value).toBe("Hi {{client.custom.po_number}} {{total}}");
	});

	// scenario: PH-10
	it("Space, Esc or no match close it and keep the text", async () => {
		render(Textarea, { props: { label: "Message", value: "", placeholders: ITEMS } });
		const area = screen.getByLabelText("Message") as HTMLTextAreaElement;
		await type(area, "a /in");
		expect(list()).not.toBeNull();
		await type(area, " ");
		expect(list()).toBeNull();
		expect(area.value).toBe("a /in ");

		await type(area, "/");
		await fireEvent.keyDown(area, { key: "Escape" });
		expect(list()).toBeNull();
		await fireEvent.keyDown(area, { key: "Enter" });
		expect(area.value).toBe("a /in /");

		await type(area, " 07/09 invoices/2026");
		expect(list()).toBeNull();
		expect(area.value).toBe("a /in / 07/09 invoices/2026");
	});

	// scenario: PH-10
	it("Esc closes the list, not the dialog the field is in", async () => {
		const onclose = vi.fn();
		render(PlaceholderDialog, { props: { items: ITEMS, onclose } });
		const input = screen.getByLabelText("Subject") as HTMLInputElement;
		input.focus();
		await type(input, "/");
		expect(list()).not.toBeNull();
		await fireEvent.keyDown(input, { key: "Escape" });
		expect(list()).toBeNull();
		expect(onclose).not.toHaveBeenCalled();
		expect(screen.getByRole("dialog")).toBeTruthy();
		// With the list closed, Esc is the dialog's again.
		await fireEvent.keyDown(input, { key: "Escape" });
		expect(onclose).toHaveBeenCalled();
	});

	it("a field without placeholders has no button and no list", async () => {
		render(Input, { props: { label: "Name", value: "" } });
		const input = screen.getByLabelText("Name") as HTMLInputElement;
		await type(input, "a/b");
		expect(list()).toBeNull();
		expect(screen.queryByRole("button")).toBeNull();
	});
});
