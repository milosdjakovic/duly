// Rule: a row in a list is never a button as a whole. Rows are RecordRow (components/record): the
// row itself is still, and its actions are buttons on its right (Edit, PDF, ⋮), as in Invoices.
// So a list item holding a full-width <button> is refused, wherever it is.
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const ROOT = join(__dirname, "components");

function files(dir: string): string[] {
	return readdirSync(dir).flatMap((name) => {
		const path = join(dir, name);
		if (statSync(path).isDirectory()) return files(path);
		return name.endsWith(".svelte") ? [path] : [];
	});
}

describe("lists", () => {
	it("have no row that is a button as a whole", () => {
		const rowButton = /<li[^>]*>\s*<button[^>]*class="[^"]*\bw-full\b[^"]*"/g;
		const found = files(ROOT).flatMap((path) =>
			[...readFileSync(path, "utf8").matchAll(rowButton)].map(
				(m) => `${path.slice(ROOT.length + 1)}: ${m[0].replace(/\s+/g, " ").slice(0, 80)}`,
			),
		);
		expect(found).toEqual([]);
	});
});
