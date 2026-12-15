// Rule: one space inside the main pane. Its padding (all four sides) and the space between a
// screen's blocks (filters, list, sections) are the same token, --content-space (`p-content`,
// `gap-content`), so the space above the first block is the space under it. A block adds no
// margin of its own to make up the gap; e2e ("screen spacing") measures it on every section.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const C = join(__dirname, "components");
const SCREENS = [
	"SettingsPage.svelte",
	"overview/Overview.svelte",
	"invoices/Invoices.svelte",
	"schedules/Schedules.svelte",
	"clients/Clients.svelte",
	"services/Services.svelte",
	"companies/Companies.svelte",
	"reports/Reports.svelte",
];

/** The class of the first element after the script: the screen's root. */
function rootClass(source: string): string {
	const markup = source.slice(source.lastIndexOf("</script>"));
	return /\n<(?:div|section)[^>]*class="([^"]*)"/.exec(markup)?.[1] ?? "";
}

describe("the main pane's spacing", () => {
	// scenario: NAV-18
	it("pads the pane and spaces every screen's blocks with the same token", () => {
		expect(readFileSync(join(C, "AppShell.svelte"), "utf8")).toMatch(/<main class=\{\["[^"]*\bp-content\b/);
		const off = SCREENS.filter((f) => !/\bgap-content\b/.test(rootClass(readFileSync(join(C, f), "utf8"))));
		expect(off).toEqual([]);
		const page = readFileSync(join(__dirname, "..", "routes", "+page.svelte"), "utf8");
		expect(page).toMatch(/<AppShell[^]*?<div class="flex flex-col gap-content">/);
	});
});
