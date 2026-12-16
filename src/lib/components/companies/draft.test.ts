import { describe, expect, it } from "vitest";
import {
	ACCOUNT_PRESETS,
	detectFormat,
	fromDraft,
	numberFormats,
	paperItems,
	toDraft,
	usedFor,
} from "./draft";

describe("company draft", () => {
	it("round-trips a company untouched, unknown keys included", () => {
		const identity = {
			name: "Acme",
			country: "RS",
			address: ["Street 1", "City"],
			ids: [{ label: "PIB", value: "1", note: "mine" }],
			payment_accounts: [
				{ id: "eur", currencies: ["EUR"], fields: [{ label: "IBAN", value: "XX00" }], bank: "x" },
			],
			custom: [{ key: "k", label: "K", value: "v", show_on_pdf: "from" }],
			numbering: { pattern: "{{year}}-{{seq}}", seq_padding: 3, scope: "client" },
			sending: { account: "default" },
		};
		expect(fromDraft(toDraft(identity))).toEqual(identity);
	});

	// scenario: COMP-22
	it("writes the paper only when it isn't A4, and leaves a hand-written one as it is", () => {
		const draft = toDraft({ name: "Acme" });
		expect(draft.paper).toBe("a4");
		expect(fromDraft(draft)).toEqual({ name: "Acme" });
		draft.paper = "us-letter";
		expect(fromDraft(draft)).toEqual({ name: "Acme", paper: "us-letter" });

		const letter = toDraft({ name: "Acme", paper: "us-letter" });
		expect(letter.paper).toBe("us-letter");
		letter.paper = "a4";
		expect(fromDraft(letter)).toEqual({ name: "Acme" });

		// Unchanged, a file's own value stays, even "a4" or a size the form doesn't offer.
		for (const paper of ["a4", "us-legal"]) {
			expect(fromDraft(toDraft({ name: "Acme", paper }))).toEqual({ name: "Acme", paper });
		}
	});

	it("offers A4 and US Letter, and a paper typed by hand as it is", () => {
		expect(paperItems("a4").map((i) => i.label)).toEqual(["A4", "US Letter"]);
		expect(paperItems("us-legal").map((i) => i.label)).toEqual(["A4", "US Letter", "us-legal"]);
	});

	it("drops what was cleared and trims, so the file loses those keys", () => {
		const draft = toDraft({ name: "Acme", email: "a@example.com", display_name: "A" });
		draft.name = "  Acme Studio ";
		draft.email = "";
		draft.display_name = "   ";
		draft.address = "Street 1\n\n  City  \n";
		expect(fromDraft(draft)).toEqual({ name: "Acme Studio", address: ["Street 1", "City"] });
	});

	it("leaves out empty rows the user added and didn't fill", () => {
		const draft = toDraft({ name: "A" });
		draft.ids.push({ label: "", value: "" });
		draft.custom.push({ label: "", value: "" });
		draft.payment_accounts.push({
			id: "eur",
			currencies: [],
			fields: [{ label: "IBAN", value: "" }],
		});
		expect(fromDraft(draft)).toEqual({
			name: "A",
			payment_accounts: [{ id: "eur", fields: [{ label: "IBAN", value: "" }] }],
		});
	});
});

// scenario: COMP-15
describe("invoice number formats", () => {
	it("offers three formats with the company's prefix and writes their pattern", () => {
		const formats = numberFormats("AS", 2026);
		expect(formats.map((f) => f.label)).toEqual([
			"AS-1/2026",
			"2026-001",
			"AS-2026-0001",
			"EX-01/26 · per client, yearly",
			"Custom",
		]);
		const draft = toDraft({ name: "A" });
		draft.prefix = "AS";
		draft.format = "slash";
		draft.reset = "yearly";
		expect(fromDraft(draft).numbering).toEqual({
			pattern: "{{identity.prefix}}-{{seq}}/{{year}}",
			prefix: "AS",
			reset: "yearly",
		});
		draft.format = "year";
		expect(fromDraft(draft).numbering?.pattern).toBe("{{year}}-{{seq}}");
		expect(fromDraft(draft).numbering?.seq_padding).toBe(3);
		draft.base.numbering = { pattern: "{{year}}-{{seq}}", seq_padding: 3 };
		draft.format = "custom";
		draft.pattern = "INV-{{seq}}";
		expect(fromDraft(draft).numbering).toEqual({
			pattern: "INV-{{seq}}",
			prefix: "AS",
			reset: "yearly",
		});
	});

	it("counts per client with each client's prefix, and back to one series", () => {
		const draft = toDraft({
			name: "A",
			numbering: { prefix: "AS", reset: "never", extra_key: 1 } as never,
		});
		draft.format = "client";
		expect(fromDraft(draft).numbering).toEqual({
			pattern: "{{prefix}}-{{seq}}/{{yy}}",
			seq_padding: 2,
			scope: "client",
			prefix: "AS",
			reset: "yearly",
			extra_key: 1,
		});
		// Read back from the file, it is the same choice.
		expect(toDraft(fromDraft(draft)).format).toBe("client");
		// The same pattern counted for the company is a custom one, not this choice.
		expect(
			toDraft({ name: "A", numbering: { pattern: "{{prefix}}-{{seq}}/{{yy}}", seq_padding: 2 } })
				.format,
		).toBe("custom");

		const back = toDraft(fromDraft(draft));
		back.format = "slash";
		const n = fromDraft(back).numbering;
		expect(n?.scope).toBeUndefined();
		expect(n?.pattern).toBe("{{identity.prefix}}-{{seq}}/{{year}}");
	});

	it("recognises a format from the file", () => {
		expect(detectFormat({ pattern: "{{identity.prefix}}-{{seq}}/{{year}}" })).toBe("slash");
		expect(detectFormat({ pattern: "{{year}}-{{seq}}", seq_padding: 3 })).toBe("year");
		expect(detectFormat({ pattern: "{{year}}-{{seq}}", seq_padding: 5 })).toBe("custom");
		expect(detectFormat(undefined)).toBe("");
		expect(detectFormat({ pattern: "{{identity.prefix}}-{{seq}}/{{year}}", seq_padding: 0 })).toBe(
			"slash",
		);
	});
});

// scenario: COMP-16
describe("custom fields", () => {
	it("keep their key when the label changes; new ones get theirs on save", () => {
		const draft = toDraft({
			name: "A",
			custom: [{ key: "vat_office", label: "VAT office", value: "3" }],
		});
		draft.custom[0].label = "Tax office";
		draft.custom.push({ label: "New", value: "x" });
		expect(fromDraft(draft).custom).toEqual([
			{ key: "vat_office", label: "Tax office", value: "3" },
			{ label: "New", value: "x" },
		]);
	});
});

// scenario: COMP-13
describe("bank accounts", () => {
	it("starts accounts from presets", () => {
		expect(ACCOUNT_PRESETS.map((p) => p.label)).toEqual(["IBAN / SWIFT", "USD wire", "Custom"]);
		expect(ACCOUNT_PRESETS[0].fields).toEqual(["Bank", "IBAN", "SWIFT"]);
		expect(ACCOUNT_PRESETS[1].currencies).toEqual(["USD"]);
	});

	// scenario: COMP-14
	it("says which currencies an account is the default for", () => {
		const accounts = [
			{ id: "a", currencies: ["EUR", "USD"] },
			{ id: "b", currencies: ["EUR", "GBP"] },
		];
		expect(usedFor(accounts, 0)).toEqual(["EUR", "USD"]);
		expect(usedFor(accounts, 1)).toEqual(["GBP"]);
	});
});
