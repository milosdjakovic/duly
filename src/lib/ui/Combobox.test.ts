import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import Combobox from "./Combobox.svelte";

afterEach(cleanup);

const countries = [
	{ value: "RS", label: "Serbia" },
	{ value: "DE", label: "Germany" },
	{ value: "GB", label: "United Kingdom" },
];

describe("Combobox", () => {
	it("shows the chosen item's name, or the placeholder", () => {
		render(Combobox, { items: countries, value: "DE", label: "Country" });
		expect(screen.getByLabelText("Country").textContent).toContain("Germany");
		cleanup();
		render(Combobox, { items: countries, label: "Country", placeholder: "Choose a country" });
		expect(screen.getByLabelText("Country").textContent).toContain("Choose a country");
	});

	it("finds an item by typing its name and picks it", async () => {
		const onchange = vi.fn();
		render(Combobox, { items: countries, label: "Country", onchange });
		await fireEvent.click(screen.getByLabelText("Country"));
		await fireEvent.input(screen.getByPlaceholderText("Search"), { target: { value: "king" } });
		const options = screen.getAllByRole("option").map((o) => o.textContent?.trim());
		expect(options).toEqual(["United Kingdom"]);
		await fireEvent.click(screen.getByRole("option", { name: "United Kingdom" }));
		expect(onchange).toHaveBeenCalledWith("GB");
	});

	it("offers what was typed when custom values are allowed", async () => {
		const onchange = vi.fn();
		render(Combobox, {
			items: [{ value: "Tax ID", label: "Tax ID" }],
			label: "Label",
			allowCustom: true,
			onchange,
		});
		await fireEvent.click(screen.getByLabelText("Label"));
		await fireEvent.input(screen.getByPlaceholderText("Search"), {
			target: { value: "Steuernummer" },
		});
		await fireEvent.click(screen.getByRole("option", { name: "Use “Steuernummer”" }));
		expect(onchange).toHaveBeenCalledWith("Steuernummer");
	});

	it("renders a long list a page at a time and finds items past the first page", async () => {
		const many = Array.from({ length: 300 }, (_, i) => ({
			value: `C${String(i).padStart(3, "0")}`,
			label: `Currency ${i}`,
		}));
		render(Combobox, { items: many, label: "Currency" });
		await fireEvent.click(screen.getByLabelText("Currency"));
		expect(screen.getAllByRole("option").length).toBeLessThan(100);
		await fireEvent.input(screen.getByPlaceholderText("Search"), { target: { value: "C299" } });
		expect(screen.getAllByRole("option").map((o) => o.textContent?.trim())).toEqual([
			"Currency 299",
		]);
	});

	it("lists what was typed right under the search, without an empty message above it", async () => {
		render(Combobox, {
			items: [{ value: "VAT number", label: "VAT number" }],
			label: "Label",
			allowCustom: true,
			empty: "No match.",
		});
		await fireEvent.click(screen.getByLabelText("Label"));
		await fireEvent.input(screen.getByPlaceholderText("Search"), {
			target: { value: "something" },
		});
		expect(screen.queryByText("No match.")).toBeNull();
		// Not even an empty "no match" box, which left a gap between the search and the option.
		expect(document.querySelector('[data-slot="command-empty"]')).toBeNull();
		expect(screen.getAllByRole("option").map((o) => o.textContent?.trim())).toEqual([
			"Use “something”",
		]);
	});
});
