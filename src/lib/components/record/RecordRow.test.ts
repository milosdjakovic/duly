import { cleanup, fireEvent, render, screen, within } from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import Rows from "./test/Rows.svelte";

afterEach(cleanup);

describe("RecordRow", () => {
	it("is a still row of cells with Edit on the right", async () => {
		const edit = vi.fn();
		render(Rows, { props: { edit, reveal: vi.fn(), invoice: vi.fn() } });
		const row = screen.getByRole("listitem", { name: "Example Ltd" });
		// The row isn't a button: clicking it does nothing.
		expect(row.closest("button")).toBeNull();
		await fireEvent.click(within(row).getByText("Germany"));
		expect(edit).not.toHaveBeenCalled();
		const buttons = within(row).getAllByRole("button");
		expect(buttons.at(-1)?.textContent?.trim()).toBe("Edit");
		await fireEvent.click(within(row).getByRole("button", { name: "Edit Example Ltd" }));
		expect(edit).toHaveBeenCalledOnce();
		// The rows share the list's columns.
		expect(row.className).toContain("grid-cols-subgrid");
	});

	it("shows one other action as a button before Edit", async () => {
		const reveal = vi.fn();
		render(Rows, { props: { edit: vi.fn(), reveal, invoice: vi.fn() } });
		const row = screen.getByRole("listitem", { name: "Example Ltd" });
		const buttons = within(row)
			.getAllByRole("button")
			.map((b) => b.textContent?.trim());
		expect(buttons).toEqual(["Show in Finder", "Edit"]);
		await fireEvent.click(within(row).getByRole("button", { name: "Show in Finder: Example Ltd" }));
		expect(reveal).toHaveBeenCalledOnce();
	});

	it("puts more than one other action in a ⋮ menu", async () => {
		const invoice = vi.fn();
		render(Rows, { props: { edit: vi.fn(), reveal: vi.fn(), invoice } });
		const row = screen.getByRole("listitem", { name: "Other Co" });
		expect(within(row).queryByRole("button", { name: /New invoice/ })).toBeNull();
		const trigger = within(row).getByRole("button", { name: "More for Other Co" });
		await fireEvent.pointerDown(trigger, { button: 0, pointerType: "mouse" });
		await fireEvent.pointerUp(trigger, { button: 0, pointerType: "mouse" });
		await fireEvent.click(await screen.findByRole("menuitem", { name: "New invoice" }));
		expect(invoice).toHaveBeenCalledOnce();
	});
});
