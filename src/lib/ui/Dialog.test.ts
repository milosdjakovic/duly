import { cleanup, fireEvent, render, screen, within } from "@testing-library/svelte";
import { createRawSnippet } from "svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import Dialog from "./Dialog.svelte";

const action = createRawSnippet(() => ({ render: () => `<button>Delete</button>` }));

afterEach(cleanup);

describe("Dialog", () => {
	it("has no × and leaves through Cancel, at the bottom before the actions", async () => {
		const onclose = vi.fn();
		render(Dialog, { open: true, title: "Delete Example?", footer: action, onclose });
		const dialog = await screen.findByRole("dialog");
		const names = within(dialog)
			.getAllByRole("button")
			.map((b) => b.getAttribute("aria-label") ?? b.textContent?.trim());
		expect(names).toEqual(["Cancel", "Delete"]);
		await fireEvent.click(within(dialog).getByRole("button", { name: "Cancel" }));
		expect(onclose).toHaveBeenCalled();
	});

	it("offers Close when it only explains something", async () => {
		render(Dialog, { open: true, title: "Still in use" });
		const dialog = await screen.findByRole("dialog");
		const names = within(dialog)
			.getAllByRole("button")
			.map((b) => b.getAttribute("aria-label") ?? b.textContent?.trim());
		expect(names).toEqual(["Close"]);
		const close = within(dialog).getByRole("button", { name: "Close" });
		expect(close.closest('[data-slot="dialog-footer"]')).not.toBeNull();
	});

	it("is never taller than the window: the middle scrolls, title and buttons stay", async () => {
		const body = createRawSnippet(() => ({ render: () => `<p>Long text</p>` }));
		render(Dialog, { open: true, title: "Send several invoices", children: body, footer: action });
		const dialog = await screen.findByRole("dialog");
		expect(dialog.className).toContain("max-h-[calc(100dvh-2rem)]");
		const middle = within(dialog).getByText("Long text").parentElement!;
		expect(middle.className).toContain("overflow-y-auto");
		expect(middle.className).toContain("min-h-0");
	});
});
