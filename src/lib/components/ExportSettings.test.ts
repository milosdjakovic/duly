import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	pickFolder: vi.fn(),
	pickBackup: vi.fn(),
	commands: {
		exportInvoicesCsv: vi.fn(),
		exportPdfs: vi.fn(),
		backupVault: vi.fn(),
		restoreBackup: vi.fn(),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import ExportSettings from "./ExportSettings.svelte";

const tick = () => new Promise((r) => setTimeout(r, 0));

afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

describe("Export", () => {
	// scenario: EXP-01
	it("exports the invoices of a range as CSV into the folder I pick", async () => {
		api.pickFolder.mockResolvedValue("/Users/me/Accountant");
		api.commands.exportInvoicesCsv.mockResolvedValue(
			"/Users/me/Accountant/invoices 2026-01-01 to 2026-03-31.csv",
		);
		render(ExportSettings, { props: { onopened: vi.fn() } });
		await fireEvent.input(screen.getByLabelText("From"), { target: { value: "2026-01-01" } });
		await fireEvent.input(screen.getByLabelText("To"), { target: { value: "2026-03-31" } });
		await fireEvent.click(screen.getByRole("button", { name: "Invoices as CSV" }));
		await tick();
		expect(api.commands.exportInvoicesCsv).toHaveBeenCalledWith(
			"2026-01-01",
			"2026-03-31",
			"/Users/me/Accountant",
		);
		expect(
			await screen.findByText(
				"Saved /Users/me/Accountant/invoices 2026-01-01 to 2026-03-31.csv",
			),
		).toBeTruthy();
	});

	// scenario: EXP-02
	it("exports the PDFs and says how many were already there", async () => {
		api.pickFolder.mockResolvedValue("/Users/me/PDFs");
		api.commands.exportPdfs.mockResolvedValue({ saved: ["a.pdf", "b.pdf"], skipped: ["c.pdf"] });
		render(ExportSettings, { props: { onopened: vi.fn() } });
		await fireEvent.click(screen.getByRole("button", { name: "PDFs of sent invoices" }));
		await tick();
		expect(
			await screen.findByText("2 PDFs saved in /Users/me/PDFs; 1 was there already and stays."),
		).toBeTruthy();
	});

	// scenario: EXP-03
	it("backs up the vault and restores a backup into an empty folder, then opens it", async () => {
		const onopened = vi.fn();
		api.pickFolder.mockResolvedValueOnce("/Users/me/Backups");
		api.commands.backupVault.mockResolvedValue("/Users/me/Backups/duly backup 2026-12-09.zip");
		render(ExportSettings, { props: { onopened } });
		await fireEvent.click(screen.getByRole("button", { name: "Back up the vault" }));
		await tick();
		expect(
			await screen.findByText("Saved /Users/me/Backups/duly backup 2026-12-09.zip"),
		).toBeTruthy();

		api.pickBackup.mockResolvedValue("/Users/me/Backups/duly backup 2026-12-09.zip");
		api.pickFolder.mockResolvedValueOnce("/Users/me/Restored");
		api.commands.restoreBackup.mockResolvedValue({ result: "ready", name: "Duly", problems: [] });
		await fireEvent.click(screen.getByRole("button", { name: "Restore a backup" }));
		await tick();
		await tick();
		expect(api.commands.restoreBackup).toHaveBeenCalledWith(
			"/Users/me/Backups/duly backup 2026-12-09.zip",
			"/Users/me/Restored",
		);
		expect(onopened).toHaveBeenCalled();
	});
});
