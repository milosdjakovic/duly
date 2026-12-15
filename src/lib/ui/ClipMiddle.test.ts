import { cleanup, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it } from "vitest";
import ClipMiddle, { splitEnd } from "./ClipMiddle.svelte";

afterEach(cleanup);

describe("ClipMiddle", () => {
	// scenario: NAV-17
	it("keeps the last words whole, so the end shows when the middle is cut", () => {
		expect(splitEnd("EX-36/2026 EXAMPLE TECHNOLOGIES LTD")).toEqual([
			"EX-36/2026 EXAMPLE ",
			"TECHNOLOGIES LTD",
		]);
		expect(splitEnd("Invoices")).toEqual(["", "Invoices"]);
		// One long word: its last characters.
		expect(splitEnd("a".repeat(10) + "b".repeat(16))).toEqual(["a".repeat(10), "b".repeat(16)]);
	});

	// scenario: NAV-17
	it("has the whole text in the page and on hover, with no ellipsis", () => {
		render(ClipMiddle, { text: "EX-36/2026 EXAMPLE TECHNOLOGIES LTD" });
		const el = screen.getByTitle("EX-36/2026 EXAMPLE TECHNOLOGIES LTD");
		// Read out as one, with its space; shown as its start and its end.
		expect(el.textContent).toBe("EX-36/2026 EXAMPLE TECHNOLOGIES LTD");
		expect([...el.children].map((s) => s.textContent)).toEqual([
			"EX-36/2026 EXAMPLE",
			"TECHNOLOGIES LTD",
		]);
		expect(el.textContent).not.toMatch(/…|\.\.\./);
	});
});
