// Suggested labels for a company's ID fields, by the company's country. Only suggestions: any
// label can be typed, in any order, and none is required (docs/product/principles.md).
// Adding a country: one entry in BY_COUNTRY.
import { EU } from "./countries";

const BY_COUNTRY: Record<string, string[]> = {
	RS: ["Matični broj (company no.)", "PIB (tax ID)"],
};
const EU_LABELS = ["VAT number", "Company registration no."];
const ELSEWHERE = ["Tax ID", "Registration no."];

export function idLabelSuggestions(country: string | null | undefined): string[] {
	const code = (country ?? "").toUpperCase();
	return BY_COUNTRY[code] ?? (EU.includes(code) ? EU_LABELS : ELSEWHERE);
}
