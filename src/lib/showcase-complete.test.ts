// Rule: the UI showcase (src/routes/showcase, `pnpm showcase`) shows every component $lib/ui
// exports, each as an entry under its atomic design level (atoms, molecules, organisms), so all
// of them can be looked at and polished in one place. A new one goes there too.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

describe("the UI showcase", () => {
	it("shows every component $lib/ui exports", () => {
		const index = readFileSync(join(__dirname, "ui", "index.ts"), "utf8");
		const page = readFileSync(join(__dirname, "..", "routes", "showcase", "+page.svelte"), "utf8");
		const components = [...index.matchAll(/default as (\w+)/g)].map((m) => m[1]);
		expect(components.length).toBeGreaterThan(10);
		expect(components.filter((c) => !page.includes(`<${c}`))).toEqual([]);
		// Key is drawn by Keys, its entry.
		const entries = [...page.matchAll(/entries: \[([^\]]*)\]/g)].flatMap(
			(m) => m[1].match(/"\w+"/g) ?? [],
		);
		expect(components.filter((c) => c !== "Key" && !entries.includes(`"${c}"`))).toEqual([]);
	});
});
