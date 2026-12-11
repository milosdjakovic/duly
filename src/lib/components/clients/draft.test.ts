import { describe, expect, it } from "vitest";
import { fromDraft, hasSettings, toDraft, type Client } from "./draft";

const roundTrip = (c: Client) => fromDraft(toDraft(c));

describe("client draft", () => {
	it("gives back the client as read, unknown keys included", () => {
		const client: Client = {
			name: "Example",
			country: "GB",
			address: ["1 Example Road", "London"],
			ids: [{ label: "VAT number", value: "GB1", note: "kept" }],
			identity: "acme",
			currency: "EUR",
			notes: "Thanks.",
			tags: ["retainer"],
			contacts: { to: ["a@example.com"], cc: ["b@example.com"], reply_to: "x@example.com" },
			numbering: { scope: "client", prefix: "EX", pattern: "{{seq}}" },
			terms: { type: "net", days: 30 },
			custom: [{ key: "po", label: "PO", value: "1" }],
			tax: "rs-services-abroad",
			pdf: { template: "default" },
		};
		expect(roundTrip(client)).toEqual(client);
	});

	it("writes nothing for empty fields", () => {
		const d = toDraft({ name: "Example" });
		d.name = " Example ";
		d.to = [];
		d.days = " ";
		d.prefix = "EX"; // without own numbers: not written
		expect(fromDraft(d)).toEqual({ name: "Example" });
		expect(hasSettings(d)).toBe(false);
	});

	it("own numbers write the scope and prefix, and unticking removes both", () => {
		const d = toDraft({ name: "Example" });
		d.ownNumbers = true;
		d.prefix = "EX";
		expect(fromDraft(d).numbering).toEqual({ scope: "client", prefix: "EX" });
		const back = toDraft(fromDraft(d));
		back.ownNumbers = false;
		expect(fromDraft(back).numbering).toBeUndefined();
	});

	it("payment days become net terms; clearing them keeps a hand-written type", () => {
		const d = toDraft({ name: "Example" });
		d.days = "30";
		expect(fromDraft(d).terms).toEqual({ type: "net", days: 30 });
		const odd = toDraft({ name: "Example", terms: { type: "end_of_month", days: 10 } });
		odd.days = "";
		expect(fromDraft(odd).terms).toEqual({ type: "end_of_month" });
		const plain = toDraft({ name: "Example", terms: { type: "net", days: 10 } });
		plain.days = "";
		expect(fromDraft(plain).terms).toBeUndefined();
	});

	it("empty contacts are removed, unknown contact keys stay", () => {
		const d = toDraft({ name: "E", contacts: { to: ["a@example.com"] } });
		d.to = [];
		expect(fromDraft(d).contacts).toBeUndefined();
		const k = toDraft({ name: "E", contacts: { to: ["a@example.com"], reply_to: "r@x.com" } });
		k.to = [];
		expect(fromDraft(k).contacts).toEqual({ reply_to: "r@x.com" });
	});

	it("leaves hand-written terms alone when days weren't touched", () => {
		expect(roundTrip({ name: "E", terms: { type: "net" } })).toEqual({
			name: "E",
			terms: { type: "net" },
		});
	});
});
