import { describe, expect, it } from "vitest";
import { ShellSlot } from "./shell.svelte";

describe("ShellSlot.showInvoices", () => {
	const filters = { client: "example", company: null, status: "outstanding" as const };

	it("hands Invoices its filters when it opens", async () => {
		const shell = new ShellSlot();
		shell.go = async () => true;
		await shell.showInvoices(filters);
		expect(shell.invoiceFilters).toEqual(filters);
	});

	it("keeps no filters for later when the user stays where they are", async () => {
		const shell = new ShellSlot();
		shell.go = async () => false; // the guard: unsaved changes, and the user stayed
		await shell.showInvoices(filters);
		expect(shell.invoiceFilters).toBeNull();
	});
});
