import { cleanup, fireEvent, render, screen, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	onVaultChanged: () => () => {},
	onQuitRequested: () => () => {},
	commands: {
		setUnsaved: vi.fn(async () => null),
		quit: vi.fn(async () => null),
		loadTax: vi.fn(),
		saveTax: vi.fn(),
		checkTaxCode: vi.fn(),
		taxCodeUses: vi.fn(),
		deleteTaxCode: vi.fn(),
		taxPresets: vi.fn(),
		clientOptions: vi.fn(),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import Harness from "./test/Harness.svelte";

const NOT_REGISTERED = {
	id: "rs-not-vat-registered",
	label: "Not in the VAT system",
	category: "O",
	rate_bp: 0,
	note: "Obveznik nije u sistemu PDV-a.",
	source: "preset; confirm with accountant",
};
const STANDARD = { id: "rs-standard", label: "Serbian VAT 20 %", category: "S", rate_bp: 2000 };
const tick = () => new Promise((r) => setTimeout(r, 0));
const save = () => screen.getByRole("button", { name: "Save" });

afterEach(cleanup);
beforeEach(() => {
	vi.clearAllMocks();
	localStorage.clear();
	api.commands.clientOptions.mockResolvedValue({
		companies: [{ slug: "acme", name: "Acme", country: "RS", currency: "EUR", terms_days: null }],
		default_company: "acme",
	});
	api.commands.taxPresets.mockResolvedValue({
		codes: [
			{ country: "RS", code: NOT_REGISTERED },
			{ country: "RS", code: STANDARD },
		],
		threshold: null,
	});
	api.commands.checkTaxCode.mockResolvedValue({ warnings: [], unconfirmed: false });
	api.commands.saveTax.mockResolvedValue({ result: "saved", slug: "tax", revision: "r2" });
});

describe("Tax settings", () => {
	// scenario: TAX-01
	it("offers the presets for the default company's country, writing nothing", async () => {
		api.commands.loadTax.mockResolvedValue({ file: {}, revision: "none" });
		render(Harness);
		const presets = await screen.findByRole("list", { name: "Presets" });
		expect(await within(presets).findByText("Not in the VAT system")).toBeTruthy();
		expect(screen.getByText(/Start from a preset for Serbia/)).toBeTruthy();
		expect(api.commands.taxPresets).toHaveBeenCalledWith("RS");
		expect(api.commands.saveTax).not.toHaveBeenCalled();
	});

	// scenario: TAX-02
	it("adds a copy of a preset when saved", async () => {
		api.commands.loadTax.mockResolvedValue({ file: {}, revision: "none" });
		render(Harness);
		await fireEvent.click(await screen.findByRole("button", { name: "Add Not in the VAT system" }));
		expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("Not in the VAT system");
		await fireEvent.click(save());
		expect(api.commands.saveTax).toHaveBeenCalledWith({ codes: [NOT_REGISTERED] }, "none");
	});

	// scenario: TAX-03
	it("edits a code, keeping keys it doesn't show", async () => {
		const code = { ...STANDARD, when: { countries: ["RS"], identities: ["acme"] }, memo: "x" };
		api.commands.loadTax.mockResolvedValue({
			file: { default: "rs-standard", codes: [code] },
			revision: "r1",
		});
		render(Harness);
		await fireEvent.click(await screen.findByRole("button", { name: "Edit Serbian VAT 20 %" }));
		await fireEvent.input(screen.getByLabelText("Rate (%)"), { target: { value: "10" } });
		await fireEvent.click(screen.getByLabelText("Counts toward the VAT registration threshold"));
		await fireEvent.click(save());
		expect(api.commands.saveTax).toHaveBeenCalledWith(
			{
				default: "rs-standard",
				codes: [{ ...code, rate_bp: 1000, counts_toward_threshold: false }],
			},
			"r1",
		);
	});

	// scenario: TAX-04
	it("shows what doesn't fit while typing, and still saves", async () => {
		api.commands.loadTax.mockResolvedValue({ file: { codes: [STANDARD] }, revision: "r1" });
		render(Harness);
		await fireEvent.click(await screen.findByRole("button", { name: "Edit Serbian VAT 20 %" }));
		api.commands.checkTaxCode.mockResolvedValue({
			warnings: ["Standard rate (S) needs a rate above 0 %."],
			unconfirmed: true,
		});
		await fireEvent.input(screen.getByLabelText("Rate (%)"), { target: { value: "0" } });
		await tick();
		expect(await screen.findByText("Standard rate (S) needs a rate above 0 %.")).toBeTruthy();
		expect(screen.getByText(/Confirm the wording with your accountant/)).toBeTruthy();
		await fireEvent.click(save());
		expect(api.commands.saveTax).toHaveBeenCalled();
	});

	// scenario: TAX-06
	it("lists who uses a code instead of deleting it", async () => {
		api.commands.loadTax.mockResolvedValue({ file: { codes: [STANDARD] }, revision: "r1" });
		api.commands.taxCodeUses.mockResolvedValue(["clients/acme.toml"]);
		render(Harness);
		await fireEvent.click(await screen.findByRole("button", { name: "Edit Serbian VAT 20 %" }));
		await fireEvent.click(screen.getByRole("button", { name: "Delete tax code" }));
		expect(await screen.findByText("clients/acme.toml")).toBeTruthy();
		expect(api.commands.deleteTaxCode).not.toHaveBeenCalled();
	});

	// scenario: TAX-06
	it("deletes through Rust, which checks again when it deletes", async () => {
		api.commands.loadTax.mockResolvedValue({
			file: { codes: [NOT_REGISTERED, STANDARD] },
			revision: "r1",
		});
		api.commands.taxCodeUses.mockResolvedValue([]);
		// Something started naming it between the check and the delete.
		api.commands.deleteTaxCode.mockResolvedValue({
			result: "in_use",
			paths: ["services.toml"],
		});
		render(Harness);
		await fireEvent.click(await screen.findByRole("button", { name: "Edit Serbian VAT 20 %" }));
		await fireEvent.click(screen.getByRole("button", { name: "Delete tax code" }));
		await fireEvent.click(await screen.findByRole("button", { name: "Delete" }));
		expect(api.commands.deleteTaxCode).toHaveBeenCalledWith("rs-standard", "r1");
		expect(await screen.findByText("services.toml")).toBeTruthy();
		expect(api.commands.saveTax).not.toHaveBeenCalled();
	});

	// scenario: TAX-03
	it("asks before saving over a code that changed outside the app", async () => {
		api.commands.loadTax.mockResolvedValue({ file: { codes: [STANDARD] }, revision: "r1" });
		render(Harness);
		await fireEvent.click(await screen.findByRole("button", { name: "Edit Serbian VAT 20 %" }));
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Domestic" } });
		api.commands.saveTax.mockResolvedValueOnce({ result: "changed_on_disk" });
		api.commands.loadTax.mockResolvedValue({
			file: { codes: [{ ...STANDARD, note: "Edited elsewhere" }] },
			revision: "r2",
		});
		await fireEvent.click(save());
		expect(await screen.findByText("tax.toml changed elsewhere")).toBeTruthy();
		expect(api.commands.saveTax).toHaveBeenCalledTimes(1);
		await fireEvent.click(screen.getByRole("button", { name: "Overwrite with mine" }));
		expect(api.commands.saveTax).toHaveBeenLastCalledWith(
			{ codes: [{ ...STANDARD, label: "Domestic" }] },
			"r2",
		);
	});

	// scenario: TAX-03
	it("saves quietly when only another code changed outside", async () => {
		api.commands.loadTax.mockResolvedValue({ file: { codes: [STANDARD] }, revision: "r1" });
		render(Harness);
		await fireEvent.click(await screen.findByRole("button", { name: "Edit Serbian VAT 20 %" }));
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Domestic" } });
		api.commands.saveTax.mockResolvedValueOnce({ result: "changed_on_disk" });
		api.commands.loadTax.mockResolvedValue({
			file: { codes: [STANDARD, NOT_REGISTERED] },
			revision: "r2",
		});
		await fireEvent.click(save());
		await tick();
		expect(api.commands.saveTax).toHaveBeenLastCalledWith(
			{ codes: [{ ...STANDARD, label: "Domestic" }, NOT_REGISTERED] },
			"r2",
		);
	});

	// scenario: TAX-04
	it("shows the warnings for what's typed now, not an older reply", async () => {
		api.commands.loadTax.mockResolvedValue({ file: { codes: [STANDARD] }, revision: "r1" });
		render(Harness);
		await fireEvent.click(await screen.findByRole("button", { name: "Edit Serbian VAT 20 %" }));
		let slow: (c: unknown) => void = () => {};
		api.commands.checkTaxCode
			.mockImplementationOnce(() => new Promise((r) => (slow = r)))
			.mockResolvedValueOnce({ warnings: [], unconfirmed: false });
		await fireEvent.input(screen.getByLabelText("Rate (%)"), { target: { value: "0" } });
		await fireEvent.input(screen.getByLabelText("Rate (%)"), { target: { value: "20" } });
		await tick();
		slow({ warnings: ["Old warning."], unconfirmed: false });
		await tick();
		expect(screen.queryByText("Old warning.")).toBeNull();
	});

	it("asks before leaving a code with unsaved changes", async () => {
		api.commands.loadTax.mockResolvedValue({ file: { codes: [STANDARD] }, revision: "r1" });
		render(Harness);
		await fireEvent.click(await screen.findByRole("button", { name: "Edit Serbian VAT 20 %" }));
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Domestic" } });
		await fireEvent.click(screen.getByRole("button", { name: "Back to tax codes" }));
		expect(await screen.findByText("Save changes to this tax code?")).toBeTruthy();
		await fireEvent.click(screen.getByRole("button", { name: "Don't save" }));
		expect(await screen.findByRole("button", { name: "Edit Serbian VAT 20 %" })).toBeTruthy();
	});
});
