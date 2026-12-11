import { describe, expect, it } from "vitest";
import { rank, score } from "./search";

const item = (label: string, ...keywords: string[]) => ({ label, keywords });

describe("score", () => {
	it("is 0 when the query doesn't match", () => {
		expect(score("zzz", item("Example Ltd"))).toBe(0);
	});

	it("ranks a name's start above a word's start, above anywhere, above letters in order", () => {
		const start = score("ex", item("Example Ltd"));
		const word = score("lt", item("Example Ltd"));
		const inside = score("amp", item("Example Ltd"));
		const spread = score("exl", item("Example Ltd"));
		expect(start).toBeGreaterThan(word);
		expect(word).toBeGreaterThan(inside);
		expect(inside).toBeGreaterThan(spread);
		expect(spread).toBeGreaterThan(0);
	});

	it("finds other fields (a country, a tag) below the name", () => {
		const byTag = score("retainer", item("Example Ltd", "United Kingdom", "retainer"));
		expect(byTag).toBeGreaterThan(0);
		expect(score("example", item("Example Ltd", "retainer"))).toBeGreaterThan(byTag);
	});

	it("ranks an exact tag or country above a name that only has the letters in order", () => {
		const tagged = score("retainer", item("Example Ltd", "retainer"));
		const lettersOnly = score("retainer", item("Rhetoric and Training Partners Inc", "Germany"));
		expect(lettersOnly).toBeGreaterThan(0);
		expect(tagged).toBeGreaterThan(lettersOnly);
	});

	it("counts a word the item answers by meaning (a month, a status), alongside its text", () => {
		const unpaid = { label: "EX-01/26 Example Ltd", means: (w: string) => w === "unpaid" };
		expect(score("unpaid", unpaid)).toBeGreaterThan(0);
		expect(score("example unpaid", unpaid)).toBeGreaterThan(0);
		expect(score("sample unpaid", unpaid)).toBe(0);
		expect(score("paid", unpaid)).toBe(0);
	});

	it("needs every word, in any field and any order", () => {
		expect(score("ltd kingdom", item("Example Ltd", "United Kingdom"))).toBeGreaterThan(0);
		expect(score("ltd france", item("Example Ltd", "United Kingdom"))).toBe(0);
	});

	it("ignores case and accents", () => {
		expect(score("ZURICH", item("Zürich Software"))).toBeGreaterThan(0);
		expect(score("zür", item("Zurich Software"))).toBeGreaterThan(0);
	});
});

describe("rank", () => {
	it("keeps everything, in order, for an empty query", () => {
		const all = [item("B"), item("A")];
		expect(rank("  ", all)).toEqual(all);
	});

	it("drops what doesn't match and puts the best first, ties in their given order", () => {
		const all = [item("Lots of example"), item("Example Two"), item("Other"), item("Example One")];
		expect(rank("example", all).map((i) => i.label)).toEqual([
			"Example Two",
			"Example One",
			"Lots of example",
		]);
	});
});
