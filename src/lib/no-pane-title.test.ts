// Rule: the main pane has no title. The sidebar shows which section is open, and a tab bar which
// tab; when the sidebar is collapsed to icons, the section's name shows in the top bar instead
// (AppShell). So no screen repeats a section's or a Settings tab's name as a heading.
// Subsections (h3) and headings that name a record ("Client Example Tech", "New schedule") are not titles of the pane.
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const ROOT = join(__dirname, "components");
const SECTIONS = ["Overview", "Invoices", "Schedules", "Clients", "Services", "Companies", "Settings"];
const TABS = ["Vault", "Email", "Tax", "Country groups", "Invoice blocks", "Export", "Agents", "Appearance"];

function files(dir: string): string[] {
	return readdirSync(dir).flatMap((name) => {
		const path = join(dir, name);
		if (statSync(path).isDirectory()) return files(path);
		return name.endsWith(".svelte") && name !== "AppShell.svelte" ? [path] : [];
	});
}

describe("the main pane", () => {
	it("has no heading that repeats the section or tab shown as selected", () => {
		const names = [...SECTIONS, ...TABS].join("|");
		const heading = new RegExp(`<h[12][^>]*>\\s*(${names})\\s*</h[12]>`, "g");
		const found = files(ROOT).flatMap((path) =>
			[...readFileSync(path, "utf8").matchAll(heading)].map(
				(m) => `${path.slice(ROOT.length + 1)}: ${m[0]}`,
			),
		);
		expect(found).toEqual([]);
	});
});
