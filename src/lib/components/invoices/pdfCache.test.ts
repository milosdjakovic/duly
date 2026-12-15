import { beforeEach, describe, expect, it } from "vitest";
import { cachedPdf, forgetPdfs, keepPdf, KEEP_MS } from "./pdfCache";

beforeEach(forgetPdfs);

describe("pdfCache", () => {
	// scenario: PDF-14
	it("gives back the pages made from the same invoice for a short while after their last use", () => {
		keepPdf("a", ["p1"], 0);
		expect(cachedPdf("a", KEEP_MS - 1)).toEqual(["p1"]);
		// Used just now: kept a while longer.
		expect(cachedPdf("a", 2 * KEEP_MS - 2)).toEqual(["p1"]);
		expect(cachedPdf("a", 3 * KEEP_MS)).toBeNull();
		expect(cachedPdf("b", 0)).toBeNull();
	});

	// scenario: PDF-14
	it("keeps only a few, and forgets them all when told", () => {
		for (const k of ["a", "b", "c", "d", "e"]) keepPdf(k, [k], 0);
		expect(cachedPdf("a", 1)).toBeNull();
		expect(cachedPdf("e", 1)).toEqual(["e"]);
		forgetPdfs();
		expect(cachedPdf("e", 1)).toBeNull();
	});
});
