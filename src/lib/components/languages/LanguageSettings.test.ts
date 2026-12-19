import { cleanup, fireEvent, render, screen, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	onVaultChanged: () => () => {},
	onQuitRequested: () => () => {},
	commands: {
		setUnsaved: vi.fn(async () => null),
		quit: vi.fn(async () => null),
		languages: vi.fn(),
		loadLanguageDefaults: vi.fn(),
		saveLanguageDefaults: vi.fn(),
		defaultsExample: vi.fn(),
		loadLanguageWords: vi.fn(),
		saveLanguageWords: vi.fn(),
		deleteLanguageWords: vi.fn(),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import LanguageSettings from "./LanguageSettings.svelte";
import Harness from "../blocks/test/Harness.svelte";

const save = () => screen.getByRole("button", { name: "Save" });
const show = () => render(Harness, { props: { screen: LanguageSettings } });
const word = (key: string, label: string, standard: string, value: string | null = null) => ({
	key,
	label,
	group: key.startsWith("statement.") ? "statement" : "invoice",
	standard,
	value,
	capitals: key === "to",
});

afterEach(cleanup);
beforeEach(() => {
	vi.clearAllMocks();
	api.commands.languages.mockResolvedValue([
		{ code: "en", built_in: true, file: false },
		{ code: "sr", built_in: true, file: false },
	]);
	api.commands.loadLanguageDefaults.mockResolvedValue({
		language: "en",
		date_format: "DD/MM/YYYY",
		number_format: "1,234.56",
		revision: "r1",
	});
	api.commands.defaultsExample.mockImplementation(async (_l, d: string, n: string) => ({
		date: d === "MM/DD/YYYY" ? "12/08/2026" : "08/12/2026",
		amount: n === "1.234,56" ? "1.450,00 EUR" : "1,450.00 EUR",
		problem: n === "lots" ? "Not a number format Duly can read." : null,
	}));
	api.commands.saveLanguageDefaults.mockResolvedValue({ result: "done", revision: "r2" });
	api.commands.saveLanguageWords.mockResolvedValue({ result: "done", revision: "w2" });
	api.commands.deleteLanguageWords.mockResolvedValue({ result: "done", revision: "none" });
	api.commands.loadLanguageWords.mockImplementation(async (code: string) => {
		if (code === "Deutsch!")
			throw { kind: "invalid", path: "templates/pdf/labels", message: "\"Deutsch!\" isn't a language code." };
		return {
			code,
			built_in: code === "en" || code === "sr",
			file: false,
			revision: "none",
			words: [
				word("invoice", "Invoice title", "INVOICE"),
				word("to", "To (the client)", "TO"),
				word("statement.title", "Statement title", "STATEMENT"),
			],
		};
	});
});

describe("Settings → Languages", () => {
	// scenario: LANG-08
	it("sets the vault's defaults, showing how they print", async () => {
		show();
		const date = await screen.findByLabelText("Date format");
		expect((date as HTMLInputElement).value).toBe("DD/MM/YYYY");
		await fireEvent.input(date, { target: { value: "MM/DD/YYYY" } });
		await fireEvent.input(screen.getByLabelText("Number format"), {
			target: { value: "1.234,56" },
		});
		expect(await screen.findByText(/Prints 12\/08\/2026/)).toBeTruthy();
		expect(await screen.findByText(/Prints 1\.450,00 EUR/)).toBeTruthy();
		await fireEvent.click(save());
		expect(api.commands.saveLanguageDefaults).toHaveBeenCalledWith(
			"en",
			"MM/DD/YYYY",
			"1.234,56",
			"r1",
		);
	});

	it("says when a number format can't be read", async () => {
		show();
		await fireEvent.input(await screen.findByLabelText("Number format"), {
			target: { value: "lots" },
		});
		expect(await screen.findByText("Not a number format Duly can read.")).toBeTruthy();
	});

	// scenario: LANG-09
	it("changes a built-in language's words, a blank one keeping the built-in", async () => {
		show();
		const list = await screen.findByRole("list", { name: "Languages" });
		expect(within(list).getByText("Serbian (Latin)")).toBeTruthy();
		await fireEvent.click(within(list).getByRole("button", { name: "Edit words English" }));
		const to = await screen.findByLabelText("To (the client)");
		expect((to as HTMLInputElement).placeholder).toBe("TO");
		expect(screen.getByText("Prints in capitals.")).toBeTruthy();
		await fireEvent.input(to, { target: { value: "Bill to" } });
		await fireEvent.click(save());
		expect(api.commands.saveLanguageWords).toHaveBeenCalledWith(
			"en",
			{ invoice: "", to: "Bill to", "statement.title": "" },
			"none",
		);
	});

	it("puts a language's built-in words back", async () => {
		api.commands.loadLanguageWords.mockResolvedValueOnce({
			code: "en",
			built_in: true,
			file: true,
			revision: "w1",
			words: [word("to", "To (the client)", "TO", "Bill to")],
		});
		show();
		const list = await screen.findByRole("list", { name: "Languages" });
		await fireEvent.click(within(list).getByRole("button", { name: "Edit words English" }));
		await fireEvent.click(await screen.findByRole("button", { name: "Use built-in words" }));
		const dialog = await screen.findByRole("dialog");
		await fireEvent.click(within(dialog).getByRole("button", { name: "Use built-in words" }));
		expect(api.commands.deleteLanguageWords).toHaveBeenCalledWith("en", "w1");
	});

	// scenario: LANG-10
	it("adds a language, refusing a code that isn't one", async () => {
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Add language" }));
		const code = screen.getByLabelText("Language code");
		await fireEvent.input(code, { target: { value: "Deutsch!" } });
		await fireEvent.click(screen.getByRole("button", { name: "Add" }));
		expect(await screen.findByText(/isn't a language code/)).toBeTruthy();
		await fireEvent.input(code, { target: { value: "de" } });
		await fireEvent.click(screen.getByRole("button", { name: "Add" }));
		const invoice = await screen.findByLabelText("Invoice title");
		expect((invoice as HTMLInputElement).placeholder).toBe("INVOICE");
		await fireEvent.input(invoice, { target: { value: "RECHNUNG" } });
		await fireEvent.click(save());
		expect(api.commands.saveLanguageWords).toHaveBeenCalledWith(
			"de",
			{ invoice: "RECHNUNG", to: "", "statement.title": "" },
			"none",
		);
	});
});
