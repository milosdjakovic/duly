// Every dropdown (a Select, a ⋮ menu, a popover such as a Combobox or a filter, the command
// palette's list) is the same frosted glass: one `glass` utility, so changing it changes them all
// (decision 0033). None paints its own solid fill over it.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const UI = join(__dirname);
const read = (f: string) => readFileSync(join(UI, f), "utf8");

const SURFACES = [
	"vendor/select/select-content.svelte",
	"vendor/dropdown-menu/dropdown-menu-content.svelte",
	"vendor/dropdown-menu/dropdown-menu-sub-content.svelte",
	"vendor/popover/popover-content.svelte",
	"CommandPalette.svelte",
];
// Inside a dropdown: they'd cover the glass with a solid fill.
const INSIDE = [
	"vendor/command/command.svelte",
	"vendor/select/select-scroll-up-button.svelte",
	"vendor/select/select-scroll-down-button.svelte",
];

describe("dropdowns are glass", () => {
	// scenario: NAV-20
	it("uses the one glass utility on every dropdown surface, and no solid fill", () => {
		for (const f of SURFACES) {
			expect(read(f), f).toMatch(/["\s]glass[\s"]/);
			expect(read(f), f).not.toMatch(/\bbg-popover\b/);
		}
		for (const f of INSIDE) expect(read(f), f).not.toMatch(/\bbg-popover\b/);
	});

	it("is see-through and blurred, with the primary button's edge, from tokens in both themes", () => {
		const css = read("../../app.css");
		const glass = css.match(/@utility glass \{([^}]*)\}/)?.[1] ?? "";
		expect(glass).toContain("background-color: var(--glass)");
		expect(glass).toMatch(/backdrop-filter: blur\(var\(--glass-blur\)\)/);
		expect(glass).toContain("var(--item-rim-top)");
		const tokens = read("../styles/tokens.css");
		const [light, dark] = tokens.split(/^\.dark \{/m);
		// One opacity, set once, that every see-through surface reuses.
		expect(light).toMatch(/--glass-opacity: \d+%;/);
		expect(dark).not.toMatch(/--glass-opacity:/);
		for (const t of [light, dark]) {
			expect(t).toMatch(/--glass: oklch\([^)]*\/ var\(--glass-opacity\)\)/);
			expect(t).toMatch(/--glass-border:/);
		}
	});
});

// The items that light up inside a dropdown, and where each takes its fill from.
const ITEMS = [
	"vendor/select/select-item.svelte",
	"vendor/dropdown-menu/dropdown-menu-item.svelte",
	"vendor/dropdown-menu/dropdown-menu-checkbox-item.svelte",
	"vendor/dropdown-menu/dropdown-menu-radio-item.svelte",
	"vendor/dropdown-menu/dropdown-menu-sub-trigger.svelte",
	"vendor/command/command-item.svelte",
	"vendor/command/command-link-item.svelte",
	"PlaceholderList.svelte",
];
// The L of an `oklch(L ...)` token in one theme's block.
const lightness = (block: string, name: string) =>
	Number(block.match(new RegExp(`--${name}: oklch\\(([\\d.]+)`))?.[1]);

describe("the highlighted item stands out", () => {
	// scenario: NAV-22
	it("fills every highlighted dropdown item with --menu-highlight", () => {
		for (const f of ITEMS) {
			expect(read(f), f).toContain("bg-menu-highlight");
			expect(read(f), f).not.toMatch(/\bbg-(accent|muted)\b/);
		}
		expect(read("../../app.css")).toContain("--color-menu-highlight: var(--menu-highlight)");
	});

	it("is clearly apart from the glass in both themes", () => {
		const [light, dark] = read("../styles/tokens.css").split(/^\.dark \{/m);
		for (const t of [light, dark]) {
			const glass = lightness(t, "glass");
			const item = lightness(t, "menu-highlight");
			expect(Math.abs(glass - item)).toBeGreaterThanOrEqual(0.1);
		}
	});
});
