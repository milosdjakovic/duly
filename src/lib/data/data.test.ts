import { describe, expect, it } from "vitest";
import { COUNTRY_CODES, countryItems, currencyItems, EU } from "./countries";
import { idLabelSuggestions } from "./id-labels";

describe("country and currency lists", () => {
	it("has every country once, including the EU's members", () => {
		expect(COUNTRY_CODES.length).toBe(new Set(COUNTRY_CODES).size);
		expect(COUNTRY_CODES.length).toBe(250);
		for (const code of EU) expect(COUNTRY_CODES).toContain(code);
	});

	it("names countries and currencies in the given language", () => {
		const rs = countryItems("en").find((c) => c.value === "RS");
		expect(rs).toEqual({ value: "RS", label: "Serbia", hint: "RS" });
		expect(countryItems("de").find((c) => c.value === "DE")?.label).toBe("Deutschland");
		expect(currencyItems("en").find((c) => c.value === "EUR")?.label).toBe("EUR · Euro");
	});
});

// scenario: COMP-09
describe("ID label suggestions", () => {
	it("suggests labels for the company's country", () => {
		expect(idLabelSuggestions("RS")).toEqual(["Matični broj (company no.)", "PIB (tax ID)"]);
		expect(idLabelSuggestions("de")).toEqual(["VAT number", "Company registration no."]);
		expect(idLabelSuggestions("US")).toEqual(["Tax ID", "Registration no."]);
		expect(idLabelSuggestions(null)).toEqual(["Tax ID", "Registration no."]);
	});
});
